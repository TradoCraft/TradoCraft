import 'dart:async';
import 'dart:convert';

import 'package:dio/dio.dart';
import 'package:flutter/foundation.dart' show kIsWeb;
import 'package:flutter/services.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:url_launcher/url_launcher.dart';

import '../../app/api.dart';
import '../../l10n/l10n.dart' show languageCodes, languageName;

final _writingSettings = FutureProvider.autoDispose<WritingSettings>(
  (ref) => ref.watch(apiProvider).helpdesk.settings(),
);

/// Keeps the composer controller, selection, and IME behavior while decorating
/// the ranges returned for the current text.
class ProofreadingController extends TextEditingController {
  List<ProofreadingMatch> matches = const [];

  @override
  TextSpan buildTextSpan({
    required BuildContext context,
    TextStyle? style,
    required bool withComposing,
  }) {
    if (matches.isEmpty || (withComposing && value.isComposingRangeValid)) {
      return super.buildTextSpan(
        context: context,
        style: style,
        withComposing: withComposing,
      );
    }
    final spans = <TextSpan>[];
    final underline = TextStyle(
      decoration: TextDecoration.underline,
      decorationStyle: TextDecorationStyle.wavy,
      decorationColor: Theme.of(context).colorScheme.error,
    );
    final sorted = [...matches]..sort((a, b) => a.offset.compareTo(b.offset));
    var cursor = 0;
    for (final issue in sorted) {
      final end = issue.offset + issue.length;
      if (!_validRange(text, issue) || issue.length == 0 || end <= cursor) {
        continue;
      }
      if (issue.offset > cursor) {
        spans.add(TextSpan(text: text.substring(cursor, issue.offset)));
        cursor = issue.offset;
      }
      spans.add(TextSpan(text: text.substring(cursor, end), style: underline));
      cursor = end;
    }
    spans.add(TextSpan(text: text.substring(cursor)));
    return TextSpan(style: style, children: spans);
  }
}

bool _validRange(String text, ProofreadingMatch issue) {
  final end = issue.offset + issue.length;
  bool boundary(int index) =>
      index == text.length || (text.codeUnitAt(index) & 0xFC00) != 0xDC00;
  return issue.offset >= 0 &&
      issue.length >= 0 &&
      end <= text.length &&
      boundary(issue.offset) &&
      boundary(end);
}

class ProofreadingEditor extends ConsumerStatefulWidget {
  const ProofreadingEditor({
    required this.controller,
    required this.language,
    required this.decoration,
    super.key,
  });

  final ProofreadingController controller;
  final String language;
  final InputDecoration decoration;

  @override
  ConsumerState<ProofreadingEditor> createState() => _ProofreadingEditorState();
}

class _ProofreadingEditorState extends ConsumerState<ProofreadingEditor> {
  bool _busy = false;
  bool _live = true;
  Timer? _timer;
  int _revision = 0;
  late String _text;
  bool _composing = false;
  String? _checkedText;
  String? _checkedLanguage;

  String get _effectiveLanguage => _language ?? widget.language;
  String? _language;
  final _focus = FocusNode();
  static Future<void> _browserMenuRequest = Future.value();
  bool _requestedFlutterMenu = false;

  void _requestBrowserMenu(bool useFlutterMenu) {
    if (_requestedFlutterMenu == useFlutterMenu) return;
    _requestedFlutterMenu = useFlutterMenu;
    _browserMenuRequest = _browserMenuRequest
        .then(
          (_) => useFlutterMenu
              ? BrowserContextMenu.disableContextMenu()
              : BrowserContextMenu.enableContextMenu(),
        )
        .catchError((Object error) {
          debugPrint('Could not update the browser context menu: $error');
        });
    unawaited(_browserMenuRequest);
  }

  @override
  void initState() {
    super.initState();
    _text = widget.controller.text;
    widget.controller.addListener(_draftChanged);
    _focus.addListener(_focusChanged);
  }

  @override
  void didUpdateWidget(covariant ProofreadingEditor oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (oldWidget.controller != widget.controller) {
      oldWidget.controller.removeListener(_draftChanged);
      oldWidget.controller.matches = const [];
      widget.controller.addListener(_draftChanged);
      _text = widget.controller.text;
    }
    if (oldWidget.controller != widget.controller ||
        (_language == null && oldWidget.language != widget.language)) {
      _invalidate();
      _schedule();
    }
  }

  void _focusChanged() {
    _updateBrowserMenu();
    _schedule();
  }

  void _draftChanged() {
    final value = widget.controller.value;
    final composing =
        value.isComposingRangeValid && !value.composing.isCollapsed;
    if (value.text == _text && composing == _composing) return;
    _text = value.text;
    _composing = composing;
    setState(_invalidate);
    _schedule();
  }

  void _invalidate() {
    _timer?.cancel();
    _revision++;
    _busy = false;
    _checkedText = null;
    _checkedLanguage = null;
    widget.controller.matches = const [];
  }

  bool _supportsProofreading(WritingSettings? settings) {
    if (settings?.proofreading != true) return false;
    final languages = settings!.proofreadingLanguages.isNotEmpty
        ? settings.proofreadingLanguages
        : [?settings.proofreadingLanguage];
    if (languages.isEmpty) return true;
    final language = _effectiveLanguage.split('-').first.toLowerCase();
    return languages.any((supported) => supported.toLowerCase() == language);
  }

  bool _canCheck() =>
      !_composing &&
      _text.trim().isNotEmpty &&
      utf8.encode(_text).length <= 32000 &&
      _supportsProofreading(ref.read(_writingSettings).asData?.value);

  void _schedule() {
    _timer?.cancel();
    if (!_live || !_focus.hasFocus || !_canCheck()) return;
    if (_checkedText == _text && _checkedLanguage == _effectiveLanguage) return;
    _timer = Timer(const Duration(milliseconds: 750), () => _check());
  }

  void _updateBrowserMenu() {
    if (!kIsWeb) return;
    final configuredTools = ref.read(_writingSettings).asData?.value.tools;
    _requestBrowserMenu(
      _focus.hasFocus && (configuredTools?.isNotEmpty ?? false),
    );
  }

  @override
  void dispose() {
    _timer?.cancel();
    widget.controller.removeListener(_draftChanged);
    widget.controller.matches = const [];
    _focus.dispose();
    if (kIsWeb) _requestBrowserMenu(false);
    super.dispose();
  }

  void _notice(String message) =>
      ScaffoldMessenger.of(context)
          .showSnackBar(SnackBar(content: Text(message)));

  Future<void> _check({bool manual = false}) async {
    if (_busy || !_canCheck()) return;
    _timer?.cancel();
    final original = _text;
    final language = _effectiveLanguage;
    final revision = ++_revision;
    setState(() => _busy = true);
    try {
      final response = await ref
          .read(apiProvider)
          .helpdesk
          .check(
            body: ProofreadingInput(text: original, language: language),
          );
      if (!mounted ||
          revision != _revision ||
          _effectiveLanguage != language ||
          widget.controller.text != original) {
        return;
      }
      setState(() {
        _checkedText = original;
        _checkedLanguage = language;
        widget.controller.matches = response.matches
            .where((issue) => _validRange(original, issue))
            .toList();
      });
      if (manual && widget.controller.matches.isEmpty) {
        _notice('No spelling or grammar suggestions.');
      }
    } on DioException {
      if (manual && mounted && revision == _revision) {
        _notice('Could not check spelling and grammar.');
      }
    } finally {
      if (mounted && revision == _revision) setState(() => _busy = false);
    }
  }

  void _apply(ProofreadingMatch issue, String replacement) {
    final current = widget.controller.text;
    if (_checkedText != current ||
        _checkedLanguage != _effectiveLanguage ||
        !_validRange(current, issue)) {
      return;
    }
    widget.controller.value = TextEditingValue(
      text: current.replaceRange(
        issue.offset,
        issue.offset + issue.length,
        replacement,
      ),
      selection: TextSelection.collapsed(
        offset: issue.offset + replacement.length,
      ),
    );
  }

  Future<void> _openTools(List<WritingTool> tools) async {
    final value = widget.controller.value;
    final selection = value.selection;
    if (!selection.isValid ||
        selection.isCollapsed ||
        selection.end > value.text.length) {
      _notice('Select text to open it in a writing tool.');
      return;
    }
    final text = selection.textInside(value.text);
    await showDialog<void>(
      context: context,
      builder: (context) => SimpleDialog(
        title: const Text('Writing tools'),
        children: [
          const Padding(
            padding: EdgeInsets.symmetric(horizontal: 24, vertical: 8),
            child: Text(
              'Copies the selected text. Paste it yourself if you want to share it with the external site.',
            ),
          ),
          for (final tool in tools)
            SimpleDialogOption(
              onPressed: () async {
                final url = Uri.tryParse(tool.url);
                if (url == null || url.scheme != 'https' || url.host.isEmpty) {
                  return;
                }
                Navigator.pop(context);
                // Start the web launch in the click handler to retain the user gesture.
                try {
                  final results = await Future.wait([
                    Clipboard.setData(ClipboardData(text: text))
                        .then((_) => true),
                    launchUrl(
                      url,
                      mode: LaunchMode.externalApplication,
                      webOnlyWindowName: '_blank',
                    ),
                  ]);
                  if (!results.last && mounted) {
                    _notice('Could not open the writing tool.');
                  }
                } catch (_) {
                  if (mounted) {
                    _notice('Could not open the tool or copy the selection.');
                  }
                }
              },
              child: Text(tool.label),
            ),
        ],
      ),
    );
  }

  @override
  Widget build(BuildContext context) {
    ref.listen(_writingSettings, (previous, next) {
      _updateBrowserMenu();
      if (_supportsProofreading(previous?.asData?.value) !=
          _supportsProofreading(next.asData?.value)) {
        setState(_invalidate);
        _schedule();
      }
    });
    final settings = ref.watch(_writingSettings).asData?.value;
    final canProofread = _supportsProofreading(settings);
    final tools = settings?.tools ?? const [];
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        CallbackShortcuts(
          bindings: {
            if (tools.isNotEmpty) ...{
              const SingleActivator(
                LogicalKeyboardKey.keyY,
                control: true,
                shift: true,
              ): () =>
                  _openTools(tools),
              const SingleActivator(
                LogicalKeyboardKey.keyY,
                meta: true,
                shift: true,
              ): () =>
                  _openTools(tools),
            },
          },
          child: TextField(
            controller: widget.controller,
            focusNode: _focus,
            minLines: 4,
            maxLines: 12,
            decoration: widget.decoration,
            contextMenuBuilder: (context, state) =>
                AdaptiveTextSelectionToolbar.buttonItems(
                  anchors: state.contextMenuAnchors,
                  buttonItems: [
                    ...state.contextMenuButtonItems,
                    if (tools.isNotEmpty &&
                        !widget.controller.selection.isCollapsed)
                      ContextMenuButtonItem(
                        label: 'Writing tools',
                        onPressed: () {
                          ContextMenuController.removeAny();
                          _openTools(tools);
                        },
                      ),
                  ],
                ),
          ),
        ),
        Wrap(
          spacing: 8,
          children: [
            if (settings?.proofreading == true) ...[
              DropdownButton<String>(
                value: _language ?? '',
                items: [
                  DropdownMenuItem(
                    value: '',
                    child: Text(
                      'Editor language (${languageName(widget.language)})',
                    ),
                  ),
                  for (final code in {...languageCodes, ?_language})
                    DropdownMenuItem(
                      value: code,
                      child: Text(languageName(code)),
                    ),
                ],
                onChanged: (language) {
                  setState(() {
                    _language = language == '' ? null : language;
                    _invalidate();
                  });
                  _schedule();
                },
              ),
              TextButton(
                onPressed: _busy || !canProofread
                    ? null
                    : () => _check(manual: true),
                child: const Text('Check spelling and grammar'),
              ),
              FilterChip(
                label: const Text('Live suggestions'),
                selected: _live,
                onSelected: !canProofread
                    ? null
                    : (enabled) {
                        setState(() {
                          _live = enabled;
                          _invalidate();
                        });
                        _schedule();
                      },
              ),
            ],
            if (tools.isNotEmpty)
              Tooltip(
                message: 'Ctrl/Cmd+Shift+Y',
                child: TextButton(
                  onPressed: () => _openTools(tools),
                  child: const Text('Writing tools'),
                ),
              ),
          ],
        ),
        if (canProofread && widget.controller.matches.isNotEmpty)
          ConstrainedBox(
            constraints: const BoxConstraints(maxHeight: 180),
            child: ListView(
              primary: false,
              shrinkWrap: true,
              children: [
                for (final issue in widget.controller.matches)
                  ListTile(
                    dense: true,
                    title: Text(issue.message),
                    subtitle: Wrap(
                      spacing: 8,
                      children: [
                        for (final replacement in issue.replacements)
                          TextButton(
                            onPressed: () => _apply(issue, replacement.value),
                            child: Text(
                              replacement.value.isEmpty
                                  ? 'Remove'
                                  : replacement.value,
                            ),
                          ),
                      ],
                    ),
                  ),
              ],
            ),
          ),
      ],
    );
  }
}
