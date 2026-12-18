import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../app/api.dart';
import '../l10n/l10n.dart';
import 'app_icons.dart';
import 'custom_fields_logic.dart';
import 'live_record_watcher.dart' show isRecordChangedError;

/// The definitions of the company for one entity, retired ones included (ADR 0118).
final customFieldDefinitionsProvider = FutureProvider.autoDispose
    .family<List<CustomFieldDefinition>, CustomFieldEntity>(
      (ref, entity) =>
          ref.watch(apiProvider).customFields.listDefinitions(entity: entity),
    );

/// The name of a kind for a person.
String customFieldKindLabel(AppLocalizations l, CustomFieldKind kind) =>
    switch (kind) {
      CustomFieldKind.number => l.cfKindNumber,
      CustomFieldKind.boolean => l.cfKindBoolean,
      CustomFieldKind.date => l.cfKindDate,
      CustomFieldKind.choice => l.cfKindChoice,
      _ => l.cfKindText,
    };

/// The message of a problem with a draft.
String _problemText(AppLocalizations l, DraftProblem p) => switch (p) {
  DraftProblem.number => l.cfErrNumber,
  DraftProblem.tooLong => l.cfErrText,
  DraftProblem.date => l.cfErrDate,
  DraftProblem.boolean => l.cfUnset,
};

/// The "Additional fields" of an existing record (ADR 0118): one input per active definition of
/// the company for [entity], saved through its own request with the version that was read. Shows
/// nothing while the company has no definition for the entity (and not for a record that does not
/// exist yet). The values of a retired definition are shown as text, and so is everything for a
/// person without the write permission of the entity.
class CustomFieldsSection extends ConsumerStatefulWidget {
  const CustomFieldsSection({
    super.key,
    required this.entity,
    required this.recordId,
    this.subject,
    this.dirty,
  });

  final CustomFieldEntity entity;
  final String recordId;

  /// Names the record in the heading when a screen shows several (a contact of a customer).
  final String? subject;

  /// Tells the screen around the section whether its draft holds changes that are not saved, so
  /// the screen can ask before it closes or replaces itself and the draft would be lost.
  final ValueNotifier<bool>? dirty;

  @override
  ConsumerState<CustomFieldsSection> createState() =>
      _CustomFieldsSectionState();
}

class _CustomFieldsSectionState extends ConsumerState<CustomFieldsSection> {
  // Loaded values: the text of each key as stored, and the version to send back.
  Map<String, String>? _baseline;
  int _version = 0;
  final Map<String, String> _drafts = {};
  final Map<String, DraftProblem> _problems = {};
  final Map<String, TextEditingController> _controllers = {};
  // Moves on whenever the drafts are replaced, so inputs that keep their own state are rebuilt.
  int _generation = 0;
  bool _saving = false;
  String? _error;
  String? _notice;
  bool _started = false;
  // The recovery reload after a version conflict failed: the draft stays, Save waits for a reload.
  bool _reloadNeeded = false;
  // Moves on with every load and every adopted answer: an older load that answers late (a double
  // tap on Reload) must not replace newer values or an edit made since.
  int _loadSeq = 0;

  @override
  void dispose() {
    for (final c in _controllers.values) {
      c.dispose();
    }
    super.dispose();
  }

  @override
  void didUpdateWidget(CustomFieldsSection old) {
    super.didUpdateWidget(old);
    if (old.recordId != widget.recordId || old.entity != widget.entity) {
      _baseline = null;
      _loadSeq++;
      _reloadNeeded = false;
      _started = false;
      _error = _notice = null;
    }
  }

  /// Reads the values; true when they were adopted as the new baseline, false when they could not
  /// be read, null when a newer load or save made the answer out of date.
  Future<bool?> _load({bool keepMessage = false}) async {
    final id = widget.recordId;
    final entity = widget.entity;
    final seq = ++_loadSeq;
    try {
      final v = await ref
          .read(apiProvider)
          .customFields
          .getValues(entity: entity, recordId: id);
      if (!mounted || id != widget.recordId || seq != _loadSeq) return null;
      _adopt(v, keepMessage: keepMessage);
      return true;
    } catch (e) {
      if (!mounted || seq != _loadSeq) return null;
      setState(() {
        _error = context.l10n.cfLoadFailed(errorMessage(e));
      });
      return false;
    }
  }

  void _adopt(CustomFieldValues v, {bool keepMessage = false}) {
    final base = draftsOf(v.values);
    _loadSeq++;
    setState(() {
      _baseline = base;
      _version = v.version;
      _drafts
        ..clear()
        ..addAll(base);
      _problems.clear();
      for (final e in base.entries) {
        _controllers[e.key]?.text = e.value;
      }
      for (final k in _controllers.keys.where((k) => !base.containsKey(k))) {
        _controllers[k]!.text = '';
      }
      _generation++;
      _reloadNeeded = false;
      if (!keepMessage) _error = null;
    });
  }

  void _set(String key, String value) {
    setState(() {
      _drafts[key] = value;
      _problems.remove(key);
      _notice = null;
    });
  }

  bool _dirty(List<CustomFieldDefinition> defs) {
    final r = changedValues(defs, _baseline ?? const {}, _drafts);
    return r.changes.isNotEmpty || r.problems.isNotEmpty;
  }

  Future<void> _save(List<CustomFieldDefinition> defs) async {
    final l = context.l10n;
    final result = changedValues(defs, _baseline ?? const {}, _drafts);
    if (result.problems.isNotEmpty) {
      setState(() {
        _problems
          ..clear()
          ..addAll(result.problems);
        _error = l.cfFix;
        _notice = null;
      });
      return;
    }
    if (result.changes.isEmpty) return;
    setState(() {
      _saving = true;
      _error = null;
      _notice = null;
    });
    try {
      final v = await ref
          .read(apiProvider)
          .customFields
          .putValues(
            entity: widget.entity,
            recordId: widget.recordId,
            body: CustomFieldValuesInput(
              values: result.changes,
              expectedVersion: _version,
            ),
          );
      if (!mounted) return;
      _adopt(v);
      setState(() => _notice = l.cfSaved);
    } catch (e) {
      if (!mounted) return;
      if (isRecordChangedError(e)) {
        // Someone else saved first: show their values and let the person redo the change.
        final adopted = await _load(keepMessage: true);
        if (!mounted) return;
        // Without the fresh values the draft stays and the load error stays: Reload retries.
        setState(() {
          if (adopted == true) {
            _error = l.cfChanged;
          } else if (adopted == false) {
            _reloadNeeded = true;
          }
        });
      } else {
        setState(() => _error = errorMessage(e));
      }
    } finally {
      if (mounted) setState(() => _saving = false);
    }
  }

  void _reportDirty(bool value) {
    final n = widget.dirty;
    if (n == null || n.value == value) return;
    WidgetsBinding.instance.addPostFrameCallback((_) {
      if (n.value != value) n.value = value;
    });
  }

  TextEditingController _controller(String key) => _controllers.putIfAbsent(
    key,
    () => TextEditingController(text: _drafts[key] ?? ''),
  );

  @override
  Widget build(BuildContext context) {
    final defs = ref.watch(customFieldDefinitionsProvider(widget.entity));
    final list = defs.value;
    // Nothing to show: no definitions, or they cannot be read (the record screen goes on).
    if (list == null || list.isEmpty) return const SizedBox.shrink();
    if (!_started && list.isNotEmpty) {
      _started = true;
      WidgetsBinding.instance.addPostFrameCallback((_) {
        if (mounted) _load();
      });
    }
    final base = _baseline;
    _reportDirty(base != null && _dirty(list));
    final l = context.l10n;
    final theme = Theme.of(context);
    final lang = Localizations.localeOf(context).languageCode;
    final canWrite = can(ref, writePermission(widget.entity));
    final heading = widget.subject == null
        ? l.cfSection
        : l.cfSectionFor(widget.subject!);
    if (base != null && !showsAnything(list, base)) {
      return const SizedBox.shrink();
    }
    if (base == null && !list.any((d) => d.active)) {
      // Only retired definitions: wait for the values to know whether anything is worth showing.
      if (_error == null) return const SizedBox.shrink();
    }
    final shown = visibleDefinitions(list, base ?? const {});
    return Padding(
      key: ValueKey('custom-fields-${widget.entity.json}'),
      padding: const EdgeInsets.only(top: 16),
      child: Semantics(
        container: true,
        label: heading,
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Semantics(
              header: true,
              child: Text(heading, style: theme.textTheme.titleMedium),
            ),
            const SizedBox(height: 8),
            if (_error != null)
              Semantics(
                liveRegion: true,
                child: Padding(
                  key: const ValueKey('custom-fields-error'),
                  padding: const EdgeInsets.only(bottom: 8),
                  child: Text(
                    _error!,
                    style: TextStyle(color: theme.colorScheme.error),
                  ),
                ),
              ),
            if (_notice != null)
              Semantics(
                liveRegion: true,
                child: Padding(
                  key: const ValueKey('custom-fields-notice'),
                  padding: const EdgeInsets.only(bottom: 8),
                  child: Text(
                    _notice!,
                    style: TextStyle(color: theme.colorScheme.primary),
                  ),
                ),
              ),
            if (base == null)
              if (_error == null)
                Text(l.cfLoading, key: const ValueKey('custom-fields-loading'))
              else
                TextButton(
                  key: const ValueKey('custom-fields-retry'),
                  onPressed: () {
                    setState(() => _error = null);
                    _load();
                  },
                  child: Text(l.retry),
                )
            else ...[
              Wrap(
                spacing: 12,
                runSpacing: 12,
                children: [
                  for (final d in shown)
                    _field(context, d, lang, canWrite && d.active),
                ],
              ),
              if (_reloadNeeded) ...[
                const SizedBox(height: 8),
                TextButton(
                  key: const ValueKey('custom-fields-reload'),
                  onPressed: _saving
                      ? null
                      : () {
                          setState(() => _error = null);
                          _load();
                        },
                  child: Text(l.cfReload),
                ),
              ],
              if (canWrite && list.any((d) => d.active)) ...[
                const SizedBox(height: 12),
                FilledButton.icon(
                  key: const ValueKey('custom-fields-save'),
                  onPressed: _saving || _reloadNeeded || !_dirty(list)
                      ? null
                      : () => _save(list),
                  icon: const Icon(AppIcons.save),
                  label: Text(l.cfSave),
                ),
              ],
            ],
          ],
        ),
      ),
    );
  }

  /// A stored value as a person reads it: a choice by the label of its option, a Yes/No as words.
  String _display(AppLocalizations l, CustomFieldDefinition d, String lang) {
    final v = (_baseline?[d.key] ?? '').trim();
    if (v.isEmpty) return '—';
    return switch (d.kind) {
      CustomFieldKind.boolean => v == 'true' ? l.cfYes : l.cfNo,
      CustomFieldKind.choice =>
        d.options
                .where((o) => o.value == v)
                .map((o) => pickLabel(o.labels, lang, o.value))
                .firstOrNull ??
            v,
      _ => v,
    };
  }

  Widget _field(
    BuildContext context,
    CustomFieldDefinition d,
    String lang,
    bool editable,
  ) {
    final l = context.l10n;
    var label = fieldLabel(d, lang);
    if (!d.active) label = l.cfInactiveLabel(label);
    final width = d.kind == CustomFieldKind.text ? 520.0 : 250.0;
    final key = d.key;
    final problem = _problems[key];
    if (!editable) {
      final theme = Theme.of(context);
      return SizedBox(
        width: width,
        child: MergeSemantics(
          child: Column(
            key: ValueKey('cf-view-$key'),
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Text(
                label,
                style: theme.textTheme.labelSmall?.copyWith(
                  color: theme.colorScheme.outline,
                ),
              ),
              Text(_display(l, d, lang)),
            ],
          ),
        ),
      );
    }
    final decoration = InputDecoration(
      labelText: label,
      errorText: problem == null ? null : _problemText(l, problem),
    );
    final Widget input = switch (d.kind) {
      CustomFieldKind.boolean => DropdownButtonFormField<String>(
        key: ValueKey('cf-input-$key-$_generation'),
        isExpanded: true,
        initialValue: _drafts[key] ?? '',
        decoration: decoration,
        items: [
          DropdownMenuItem(value: '', child: Text(l.cfUnset)),
          DropdownMenuItem(value: 'true', child: Text(l.cfYes)),
          DropdownMenuItem(value: 'false', child: Text(l.cfNo)),
        ],
        onChanged: _saving ? null : (v) => _set(key, v ?? ''),
      ),
      CustomFieldKind.choice => _choice(d, lang, decoration),
      CustomFieldKind.date => _date(d, decoration),
      CustomFieldKind.number => TextField(
        key: ValueKey('cf-input-$key'),
        controller: _controller(key),
        enabled: !_saving,
        keyboardType: const TextInputType.numberWithOptions(
          decimal: true,
          signed: true,
        ),
        decoration: decoration,
        onChanged: (v) => _set(key, v),
      ),
      _ => TextField(
        key: ValueKey('cf-input-$key'),
        controller: _controller(key),
        enabled: !_saving,
        decoration: decoration,
        onChanged: (v) => _set(key, v),
      ),
    };
    return SizedBox(width: width, child: input);
  }

  Widget _choice(
    CustomFieldDefinition d,
    String lang,
    InputDecoration decoration,
  ) {
    final current = _drafts[d.key] ?? '';
    final options = [
      for (final o in d.options) (o.value, pickLabel(o.labels, lang, o.value)),
      // A stored value that is no longer an option stays visible instead of vanishing.
      if (current.isNotEmpty && !d.options.any((o) => o.value == current))
        (current, current),
    ];
    return DropdownButtonFormField<String>(
      key: ValueKey('cf-input-${d.key}-$_generation'),
      isExpanded: true,
      initialValue: current,
      decoration: decoration,
      items: [
        DropdownMenuItem(value: '', child: Text(context.l10n.cfUnset)),
        for (final (value, label) in options)
          DropdownMenuItem(value: value, child: Text(label)),
      ],
      onChanged: _saving ? null : (v) => _set(d.key, v ?? ''),
    );
  }

  Widget _date(CustomFieldDefinition d, InputDecoration decoration) {
    final l = context.l10n;
    final key = d.key;
    final controller = _controller(key);
    Future<void> pick() async {
      final now = DateTime.now();
      final current = isIsoDate(controller.text)
          ? DateTime.parse(controller.text.trim())
          : null;
      final picked = await showDatePicker(
        context: context,
        initialDate: clampPickerDate(
          current ?? DateTime(now.year, now.month, now.day),
        ),
        firstDate: pickerFirstDate,
        lastDate: pickerLastDate,
      );
      if (picked == null || !mounted) return;
      final text = _iso(picked);
      controller.text = text;
      _set(key, text);
    }

    return TextField(
      key: ValueKey('cf-input-$key'),
      controller: controller,
      readOnly: true,
      enabled: !_saving,
      onTap: pick,
      decoration: decoration.copyWith(
        hintText: 'YYYY-MM-DD',
        suffixIcon: Row(
          mainAxisSize: MainAxisSize.min,
          children: [
            if (controller.text.isNotEmpty)
              IconButton(
                key: ValueKey('cf-clear-$key'),
                tooltip: l.cfClear,
                icon: const Icon(AppIcons.close),
                onPressed: () {
                  controller.clear();
                  _set(key, '');
                },
              ),
            IconButton(
              key: ValueKey('cf-pick-$key'),
              tooltip: l.cfPickDate,
              icon: const Icon(AppIcons.event),
              onPressed: pick,
            ),
          ],
        ),
      ),
    );
  }

  static String _iso(DateTime d) =>
      '${d.year.toString().padLeft(4, '0')}-${d.month.toString().padLeft(2, '0')}-${d.day.toString().padLeft(2, '0')}';
}

/// The dates the values endpoint accepts (years 0000 to 9999): the picker covers all of them.
final DateTime pickerFirstDate = DateTime(0);
final DateTime pickerLastDate = DateTime(9999, 12, 31);

/// [d] kept inside the picker range, which `showDatePicker` requires of its initial date.
DateTime clampPickerDate(DateTime d) => d.isBefore(pickerFirstDate)
    ? pickerFirstDate
    : d.isAfter(pickerLastDate)
    ? pickerLastDate
    : d;

/// Asks before a screen closes or replaces itself while [dirty] says the additional fields hold
/// unsaved changes. True when the screen may go on (nothing unsaved, or the person chose to
/// discard); false to stay and save them with "Save additional fields".
Future<bool> confirmCustomFieldsLeave(
  BuildContext context,
  ValueNotifier<bool> dirty,
) async {
  if (!dirty.value) return true;
  final l = context.l10n;
  final discard = await showDialog<bool>(
    context: context,
    builder: (ctx) => AlertDialog(
      title: Text(l.cfUnsavedTitle),
      content: Text(l.cfUnsavedBody),
      actions: [
        TextButton(
          key: const ValueKey('cf-leave-back'),
          autofocus: true,
          onPressed: () => Navigator.pop(ctx, false),
          child: Text(l.cfGoBack),
        ),
        TextButton(
          key: const ValueKey('cf-leave-discard'),
          onPressed: () => Navigator.pop(ctx, true),
          child: Text(l.cfDiscard),
        ),
      ],
    ),
  );
  if (discard == true) dirty.value = false;
  return discard ?? false;
}
