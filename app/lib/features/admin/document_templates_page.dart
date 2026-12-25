import 'dart:convert';
import 'dart:typed_data';

import 'package:dio/dio.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../app/api.dart';
import '../../app/session.dart';
import '../../l10n/l10n.dart';
import '../../shared/app_icons.dart';
import '../../shared/csv_transfer.dart';
import '../../shared/format.dart';
import 'packs_page.dart' show exportErrorMessage;

/// The largest source the server takes.
const maxTemplateBytes = 256 * 1024;

final documentTemplatesProvider =
    FutureProvider.autoDispose<List<DocumentTemplateInfo>>(
      (ref) => ref.watch(apiProvider).documents.listDocumentTemplates(),
    );

/// Text of a template that was changed in the editor and not stored, kept while the user is in
/// another admin section or page so it is there again when they come back. It belongs to the
/// signed-in user and company it was typed for: another sign-in starts without it.
typedef TemplateDraft = ({String name, String source});

class TemplateDraftNotifier extends Notifier<TemplateDraft?> {
  @override
  TemplateDraft? build() {
    ref.watch(
      sessionProvider.select(
        (s) => (s.serverUrl, s.devUser, s.companyId, s.subject),
      ),
    );
    return null;
  }

  void keep(TemplateDraft? draft) => state = draft;
}

final templateDraftProvider =
    NotifierProvider<TemplateDraftNotifier, TemplateDraft?>(
      TemplateDraftNotifier.new,
    );

/// What the document of a template is called. A name this app does not know yet is shown as
/// it is.
String templateTitle(AppLocalizations l, String name) => switch (name) {
  'customer_invoice' => l.tplDocCustomerInvoice,
  'customer_statement' => l.tplDocCustomerStatement,
  'financial_report' => l.tplDocFinancialReport,
  'delivery_note' => l.tplDocDeliveryNote,
  'packing_slip' => l.tplDocPackingSlip,
  'package_labels' => l.tplDocPackageLabels,
  'order_confirmation' => l.tplDocOrderConfirmation,
  'price_list' => l.tplDocPriceList,
  'production_order' => l.tplDocProductionOrder,
  'quotation' => l.tplDocQuotation,
  'report' => l.tplDocReport,
  'service_report' => l.tplDocServiceReport,
  'labels' => l.tplDocLabels,
  _ => name,
};

/// Why a source cannot be stored, or null when it can. The server checks the same.
String? templateSourceProblem(AppLocalizations l, String source) {
  if (source.trim().isEmpty) return l.tplEmpty;
  if (utf8.encode(source).length > maxTemplateBytes) return l.tplTooLarge;
  return null;
}

/// A PDF of a sample document made with [source] as the template [name]: nothing is stored.
Future<Uint8List> previewTemplate(
  Dio dio, {
  required String name,
  required String source,
  required String language,
}) async {
  final res = await dio.post<List<int>>(
    '/api/v1/document-templates/$name/preview',
    data: {'source': source},
    queryParameters: {'language': language},
    options: Options(responseType: ResponseType.bytes),
  );
  return Uint8List.fromList(res.data ?? const []);
}

/// Administration, tab "Document templates" (ADR 0116, `imports.admin`): see which templates the
/// company has of its own, edit the Typst source of one, store it, or return to the shipped
/// template.
class DocumentTemplatesPage extends ConsumerStatefulWidget {
  const DocumentTemplatesPage({super.key});

  @override
  ConsumerState<DocumentTemplatesPage> createState() =>
      _DocumentTemplatesPageState();
}

class _DocumentTemplatesPageState extends ConsumerState<DocumentTemplatesPage> {
  /// The template in the editor as the server has it; the text field holds it as the user has it.
  DocumentTemplate? _open;
  final _source = TextEditingController();
  String? _error;
  bool _busy = false;

  bool get _dirty => _open != null && _source.text != _open!.source;

  late final TemplateDraftNotifier _drafts;

  @override
  void initState() {
    super.initState();
    _drafts = ref.read(templateDraftProvider.notifier);
    _source.addListener(() {
      setState(() {});
      // Whatever is not stored stays with the session, so leaving this section keeps it.
      _drafts.keep(_dirty ? (name: _open!.name, source: _source.text) : null);
    });
    final draft = ref.read(templateDraftProvider);
    if (draft != null) {
      WidgetsBinding.instance.addPostFrameCallback((_) {
        if (mounted) _load(draft.name, restore: draft.source);
      });
    }
  }

  @override
  void dispose() {
    _source.dispose();
    super.dispose();
  }

  void _show(DocumentTemplate t) {
    _open = t;
    _source.text = t.source;
  }

  /// Runs a call to the server with the editor locked, and shows what went wrong.
  Future<void> _work(Future<void> Function() call) async {
    setState(() {
      _busy = true;
      _error = null;
    });
    try {
      await call();
    } catch (e) {
      if (mounted) setState(() => _error = errorMessage(e));
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  Future<void> _select(String name) async {
    final l = context.l10n;
    // Changes in the editor, or kept from an earlier visit for another template, are not given
    // up without asking.
    final kept = ref.read(templateDraftProvider);
    final changed = _dirty
        ? _open!.name
        : kept != null && kept.name != name
        ? kept.name
        : null;
    if (changed != null) {
      final discard = await showDialog<bool>(
        context: context,
        builder: (context) => AlertDialog(
          title: Text(l.tplDiscardTitle),
          content: Text(l.tplDiscardBody(templateTitle(l, changed))),
          actions: [
            TextButton(
              onPressed: () => Navigator.pop(context, false),
              child: Text(l.tplKeep),
            ),
            FilledButton(
              key: const ValueKey('template-discard'),
              onPressed: () => Navigator.pop(context, true),
              child: Text(l.tplDiscard),
            ),
          ],
        ),
      );
      if (discard != true || !mounted) return;
      _drafts.keep(null);
    }
    await _load(name);
  }

  /// Opens the template [name]; with [restore], that text is put in the editor in place of the
  /// stored one.
  Future<void> _load(String name, {String? restore}) => _work(() async {
    // A draft kept for this template is what the user left it with.
    final kept = ref.read(templateDraftProvider);
    final text = restore ?? (kept?.name == name ? kept!.source : null);
    final t = await ref
        .read(apiProvider)
        .documents
        .getDocumentTemplate(name: name);
    if (!mounted) return;
    setState(() {
      _show(t);
      if (text != null) _source.text = text;
    });
  });

  Future<void> _save() async {
    final l = context.l10n;
    final messenger = ScaffoldMessenger.of(context);
    final problem = templateSourceProblem(l, _source.text);
    if (problem != null) {
      setState(() => _error = problem);
      return;
    }
    await _work(() async {
      final t = await ref
          .read(apiProvider)
          .documents
          .putDocumentTemplate(
            name: _open!.name,
            body: DocumentTemplateInput(source: _source.text),
          );
      if (!mounted) return;
      setState(() => _show(t));
      ref.invalidate(documentTemplatesProvider);
      messenger.showSnackBar(SnackBar(content: Text(l.tplSaved)));
    });
  }

  Future<void> _reset() async {
    final l = context.l10n;
    final messenger = ScaffoldMessenger.of(context);
    final sure = await showDialog<bool>(
      context: context,
      builder: (context) => AlertDialog(
        title: Text(l.tplReset),
        content: Text(l.tplResetBody),
        actions: [
          TextButton(
            onPressed: () => Navigator.pop(context, false),
            child: Text(l.cancel),
          ),
          FilledButton(
            key: const ValueKey('template-reset-confirm'),
            onPressed: () => Navigator.pop(context, true),
            child: Text(l.tplResetConfirm),
          ),
        ],
      ),
    );
    if (sure != true || !mounted) return;
    final name = _open!.name;
    await _work(() async {
      await ref.read(apiProvider).documents.deleteDocumentTemplate(name: name);
      ref.invalidate(documentTemplatesProvider);
      final t = await ref
          .read(apiProvider)
          .documents
          .getDocumentTemplate(name: name);
      if (!mounted) return;
      setState(() => _show(t));
      messenger.showSnackBar(SnackBar(content: Text(l.tplResetDone)));
    });
  }

  /// A PDF of the sample document with the text as it stands; nothing is stored.
  Future<void> _preview() async {
    final l = context.l10n;
    final messenger = ScaffoldMessenger.of(context);
    final language = Localizations.localeOf(context).languageCode;
    final problem = templateSourceProblem(l, _source.text);
    if (problem != null) {
      setState(() => _error = problem);
      return;
    }
    final name = _open!.name;
    setState(() {
      _busy = true;
      _error = null;
    });
    try {
      final bytes = await previewTemplate(
        ref.read(dioProvider),
        name: name,
        source: _source.text,
        language: language,
      );
      final file = '$name-preview.pdf';
      if (await ref.read(csvSaverProvider)(file, bytes)) {
        messenger.showSnackBar(SnackBar(content: Text(l.tplPreviewSaved)));
      }
    } catch (e) {
      // The file is asked for as bytes, so the server's sentence arrives as bytes too.
      if (mounted) setState(() => _error = exportErrorMessage(e));
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  Future<void> _chooseFile() async {
    final l = context.l10n;
    setState(() {
      _busy = true;
      _error = null;
    });
    try {
      final picked = await ref.read(typstPickerProvider)();
      if (picked == null || !mounted) return;
      if (picked.bytes.length > maxTemplateBytes) {
        setState(() => _error = l.tplTooLarge);
        return;
      }
      try {
        final text = utf8.decode(picked.bytes);
        setState(() => _source.text = text);
      } on FormatException {
        setState(() => _error = l.tplNotText);
      }
    } catch (e) {
      if (mounted) setState(() => _error = errorMessage(e));
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  Future<void> _download() async {
    final l = context.l10n;
    final messenger = ScaffoldMessenger.of(context);
    final file = '${_open!.name}.typ';
    final bytes = Uint8List.fromList(utf8.encode(_source.text));
    await _work(() async {
      if (await ref.read(csvSaverProvider)(file, bytes)) {
        messenger.showSnackBar(
          SnackBar(content: Text(l.packExportSaved(file))),
        );
      }
    });
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final theme = Theme.of(context);
    final list = ref.watch(documentTemplatesProvider);
    final open = _open;
    return Align(
      alignment: Alignment.topCenter,
      child: ConstrainedBox(
        constraints: const BoxConstraints(maxWidth: 960),
        child: ListView(
          padding: const EdgeInsets.all(16),
          children: [
            Text(l.tplHelp),
            const SizedBox(height: 12),
            list.when(
              loading: () => const LinearProgressIndicator(),
              error: (e, _) => Text(errorMessage(e)),
              data: (templates) => Column(
                children: [
                  for (final t in templates)
                    Card(
                      key: ValueKey('template-${t.name}'),
                      margin: const EdgeInsets.only(bottom: 8),
                      child: ListTile(
                        selected: open?.name == t.name,
                        title: Text(templateTitle(l, t.name)),
                        subtitle: Text(
                          !t.custom
                              ? l.tplShipped
                              : t.updatedAt == null
                              ? l.tplOwn
                              : l.tplOwnChanged(date(t.updatedAt!.toLocal())),
                        ),
                        trailing: OutlinedButton(
                          key: ValueKey('template-open-${t.name}'),
                          onPressed: _busy ? null : () => _select(t.name),
                          child: Text(l.tplEdit),
                        ),
                      ),
                    ),
                ],
              ),
            ),
            if (_busy) ...[
              const SizedBox(height: 12),
              const LinearProgressIndicator(),
            ],
            if (_error case final error?) ...[
              const SizedBox(height: 12),
              Semantics(
                liveRegion: true,
                child: Text(
                  error,
                  key: const ValueKey('template-error'),
                  style: TextStyle(color: theme.colorScheme.error),
                ),
              ),
            ],
            if (open != null) ...[
              const SizedBox(height: 24),
              Semantics(
                header: true,
                child: Text(
                  templateTitle(l, open.name),
                  key: const ValueKey('template-title'),
                  style: theme.textTheme.titleMedium,
                ),
              ),
              const SizedBox(height: 4),
              Text(switch ((open.custom, _dirty)) {
                (true, false) => l.tplIsOwn,
                (true, true) => l.tplIsOwnDirty,
                (false, false) => l.tplIsShipped,
                (false, true) => l.tplIsShippedDirty,
              }, key: const ValueKey('template-origin')),
              const SizedBox(height: 12),
              TextField(
                key: const ValueKey('template-source'),
                controller: _source,
                enabled: !_busy,
                minLines: 12,
                maxLines: 28,
                autocorrect: false,
                enableSuggestions: false,
                keyboardType: TextInputType.multiline,
                style: const TextStyle(fontFamily: 'monospace', fontSize: 13),
                decoration: InputDecoration(
                  labelText: l.tplSource,
                  alignLabelWithHint: true,
                  border: const OutlineInputBorder(),
                ),
              ),
              const SizedBox(height: 12),
              Wrap(
                spacing: 12,
                runSpacing: 8,
                children: [
                  FilledButton(
                    key: const ValueKey('template-save'),
                    onPressed: _busy || !_dirty ? null : _save,
                    child: Text(l.tplSave),
                  ),
                  OutlinedButton(
                    key: const ValueKey('template-preview'),
                    onPressed: _busy ? null : _preview,
                    child: Text(l.preview),
                  ),
                  OutlinedButton.icon(
                    key: const ValueKey('template-file'),
                    onPressed: _busy ? null : _chooseFile,
                    icon: const Icon(AppIcons.fileUpload),
                    label: Text(l.tplChooseFile),
                  ),
                  OutlinedButton(
                    key: const ValueKey('template-download'),
                    onPressed: _busy ? null : _download,
                    child: Text(l.tplDownload),
                  ),
                  if (_dirty)
                    OutlinedButton(
                      key: const ValueKey('template-undo'),
                      onPressed: _busy
                          ? null
                          : () => setState(() {
                              _error = null;
                              _source.text = open.source;
                            }),
                      child: Text(l.tplUndo),
                    ),
                  if (open.custom)
                    OutlinedButton(
                      key: const ValueKey('template-reset'),
                      onPressed: _busy ? null : _reset,
                      child: Text(l.tplReset),
                    ),
                ],
              ),
            ],
          ],
        ),
      ),
    );
  }
}
