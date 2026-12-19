import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../../app/api.dart';
import '../../../l10n/l10n.dart';
import '../../../shared/actions.dart';
import '../../../shared/app_icons.dart';
import '../../../shared/custom_fields_logic.dart' show fieldLabel;
import 'change_dialog.dart';
import 'import_wizard.dart';
import 'mapping_logic.dart';
import 'new_field_logic.dart' show unpairedColumns;
import 'missing_zones.dart' show importColumnValuesProvider;
import 'new_field_dialogs.dart';
import 'profile_dialogs.dart';

/// How a field is named for a person: an additional field as `Label (cf_key)` in the language
/// of the screen, any other field by its name.
String importFieldTitle(
  String field,
  List<CustomFieldDefinition> custom,
  String lang,
) {
  for (final d in custom) {
    if (customFieldName(d.key) == field) {
      return '${fieldLabel(d, lang)} ($field)';
    }
  }
  return field;
}

/// Step 3: one row per file column with the field it fills, saved mappings and the rules that
/// block continuing (the key column must be mapped, a field only once).
class MappingEditor extends ConsumerWidget {
  const MappingEditor({super.key});

  // Value of the "Ignore" entry: a dropdown cannot select a null value.
  static const ignore = '';

  Future<void> _openSaved(BuildContext context) => showDialog<void>(
    context: context,
    builder: (_) => const _SavedMappingsDialog(),
  );

  Future<void> _save(BuildContext context, WidgetRef ref) async {
    final l = context.l10n;
    final s = ref.read(importWizardProvider);
    final name = await showDialog<String>(
      context: context,
      builder: (_) => _NameDialog(initial: s.proposedFrom ?? ''),
    );
    if (name == null || name.isEmpty || !context.mounted) return;
    final exists = s.saved.any((m) => m.name == name);
    if (exists) {
      final sure = await showDialog<bool>(
        context: context,
        builder: (ctx) => AlertDialog(
          title: Text(l.impOverwriteTitle),
          content: Text(l.impOverwriteBody(name)),
          actions: [
            TextButton(
              onPressed: () => Navigator.pop(ctx, false),
              child: Text(l.cancel),
            ),
            FilledButton(
              key: const ValueKey('imp-overwrite-confirm'),
              onPressed: () => Navigator.pop(ctx, true),
              child: Text(l.impOverwriteAction),
            ),
          ],
        ),
      );
      if (sure != true || !context.mounted) return;
    }
    await runAction(
      context,
      () => ref.read(importWizardProvider.notifier).saveMapping(name),
      success: l.impMappingSaved(name),
    );
  }

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final l = context.l10n;
    final s = ref.watch(importWizardProvider);
    final wizard = ref.read(importWizardProvider.notifier);
    final entity = s.entity!;
    final preview = s.preview!;
    final check = s.check!;
    final scheme = Theme.of(context).colorScheme;
    final keys = keyColumns(entity);
    final byReference =
        keyOptionalWithExternalId(entity) && s.sentMatchOn == matchOnExternalId;
    final required = {
      for (final c in entity.columns)
        if (c.requiredValue && !(byReference && keys.contains(c.name))) c.name,
    };
    // The plain columns, of a per-language family the members this file column names and the
    // member of every company language, and first the fields its name suggests. The field
    // already chosen for the column (e.g. `name_fr` from a saved mapping for a file column
    // named otherwise) is always offered, so the list shows what will be applied.
    final hints = keyedMembers(entity);
    final lang = Localizations.localeOf(context).languageCode;
    final suggestions = [
      for (final h in preview.columns)
        fieldSuggestions(entity, h, custom: s.custom),
    ];
    List<String> fieldOptions(int i) {
      final suggested = suggestions[i];
      final options = columnFieldOptions(
        entity,
        preview.columns[i],
        custom: s.custom,
        languages: languageCodes,
      );
      final chosen = s.fields[i];
      return [
        ...suggested,
        for (final o in options)
          if (!suggested.contains(o)) o,
        if (chosen != null &&
            !options.contains(chosen) &&
            !suggested.contains(chosen))
          chosen,
      ];
    }

    // Creating an additional field from a column without a field (ADR 0118).
    final canCreateFields =
        entity.customFields != null &&
        s.customReady &&
        s.customError == null &&
        can(ref, 'custom_fields.admin');

    bool paired(NewFieldResult r) => wizard.addCustomField(
      r.definition,
      entity: entity.key,
      index: r.index,
      column: r.column,
      dateFormat: r.dateFormat,
    );

    Future<void> newField(int i) async {
      final done = await showDialog<({NewFieldResult result, bool paired})>(
        context: context,
        builder: (_) => NewFieldDialog(
          index: i,
          column: preview.columns[i],
          fileId: s.file!.id,
          sheet: s.sheet,
          entity: entity.customFields!,
          taken: s.customKeys,
          lang: lang,
          onCreated: paired,
        ),
      );
      if (done == null || !context.mounted) return;
      final r = done.result;
      final key = r.definition.key;
      ScaffoldMessenger.maybeOf(context)?.showSnackBar(
        SnackBar(
          content: Text(switch ((done.paired, r.existed)) {
            (false, _) => l.impNewFieldNotPaired(key, r.column),
            (true, true) => l.impNewFieldExisted(key, r.column),
            (true, false) => l.impNewFieldCreated(key, r.column),
          }),
        ),
      );
    }

    Future<void> newFields() async {
      final now = ref.read(importWizardProvider);
      await showDialog<void>(
        context: context,
        builder: (_) => NewFieldsDialog(
          columns: [
            for (final i in unpairedColumns(now.fields))
              (i, preview.columns[i]),
          ],
          fileId: s.file!.id,
          sheet: s.sheet,
          entity: entity.customFields!,
          taken: now.customKeys,
          lang: lang,
          onCreated: paired,
          onRemoved: (r) =>
              wizard.removeCustomField(r.definition, entity: entity.key),
        ),
      );
    }

    Widget newFieldButton(int i) {
      if (!canCreateFields || s.fields[i] != null) {
        return const SizedBox.shrink();
      }
      return Align(
        alignment: AlignmentDirectional.centerStart,
        child: FocusReturningButton(
          key: ValueKey('imp-new-field-$i'),
          onPressed: () => newField(i),
          icon: const Icon(AppIcons.add, size: 18),
          label: Semantics(
            label: l.impNewFieldFor(preview.columns[i]),
            excludeSemantics: true,
            child: Text(l.impNewField, overflow: TextOverflow.ellipsis),
          ),
        ),
      );
    }

    Widget dropdown(int i) {
      final field = s.fields[i];
      final dup = field != null && check.duplicates.contains(field);
      return DropdownButtonFormField<String>(
        key: ValueKey('imp-field-$i-$field'),
        isExpanded: true,
        initialValue: field ?? ignore,
        decoration: InputDecoration(
          labelText: l.impColField,
          isDense: true,
          errorText: dup ? l.impDuplicateField(field) : null,
          errorMaxLines: 3,
        ),
        items: [
          DropdownMenuItem(
            value: ignore,
            child: Text(
              l.impIgnore,
              style: TextStyle(
                color: scheme.onSurfaceVariant,
                fontWeight: FontWeight.bold,
              ),
            ),
          ),
          for (final name in fieldOptions(i))
            DropdownMenuItem(
              key: ValueKey('imp-field-$i-option-$name'),
              value: name,
              child: Row(
                children: [
                  Flexible(
                    child: Text(
                      [
                        importFieldTitle(name, s.custom, lang),
                        if (hints[name] case final hint?) '· $hint',
                        if (keys.contains(name)) '(${l.impKeyBadge})',
                        if (required.contains(name)) '*',
                      ].join(' '),
                      overflow: TextOverflow.ellipsis,
                    ),
                  ),
                  // A field the header's name suggests is listed first, and marked.
                  if (suggestions[i].contains(name))
                    Padding(
                      padding: const EdgeInsetsDirectional.only(start: 8),
                      child: Text(
                        l.impSuggested,
                        style: Theme.of(context).textTheme.labelSmall
                            ?.copyWith(color: scheme.primary),
                      ),
                    ),
                ],
              ),
            ),
        ],
        onChanged: (v) =>
            wizard.setField(i, (v == null || v == ignore) ? null : v),
      );
    }

    // A per-language field can be given in any ISO 639-1 language, also one the company has
    // not set up.
    Widget languagePicker(int i) {
      final field = s.fields[i];
      final member = field == null ? null : languageMember(entity, field);
      if (member == null) return const SizedBox.shrink();
      final (family, code) = member;
      return Padding(
        padding: const EdgeInsets.only(top: 8),
        child: DropdownButtonFormField<String>(
          key: ValueKey('imp-lang-$i-$field'),
          isExpanded: true,
          initialValue: code,
          decoration: InputDecoration(
            labelText: l.impColLanguage,
            isDense: true,
          ),
          items: [
            for (final c in languageNames.keys)
              DropdownMenuItem(
                value: c,
                child: Text(
                  '$c · ${languageName(c)}',
                  overflow: TextOverflow.ellipsis,
                ),
              ),
          ],
          onChanged: (v) {
            if (v != null) wizard.setField(i, '${family}_$v');
          },
        ),
      );
    }

    Future<void> openChange(int i) async {
      final field = s.fields[i];
      if (field == null) return;
      // An additional field has its kind in its definition (a date field suggests a date format).
      final kind =
          entity.columns.where((c) => c.name == field).firstOrNull?.kind ??
          s.custom
              .where((d) => customFieldName(d.key) == field)
              .map(
                (d) => d.kind == CustomFieldKind.date
                    ? ColumnKind.date
                    : ColumnKind.text,
              )
              .firstOrNull;
      final r = await showDialog<ChangeResult>(
        context: context,
        builder: (_) => ChangeDialog(
          column: preview.columns[i],
          fileId: s.file!.id,
          sheet: s.sheet,
          initial: s.changeAt(i),
          spreadsheetSamples:
              preview.dateCells == null || preview.format == 'csv'
              ? null
              : [
                  for (var row = 0; row < preview.rows.length; row++)
                    if (i < preview.rows[row].length)
                      (
                        preview.rows[row][i],
                        preview.dateCells!.contains('$row:$i'),
                      ),
                ],
          fieldKind: kind,
        ),
      );
      if (r == null || !context.mounted) return;
      final now = ref.read(importWizardProvider);
      if (now.preview != preview ||
          now.entity != entity ||
          now.file?.id != s.file?.id ||
          i >= now.fields.length ||
          now.fields[i] != field ||
          now.changeAt(i) != s.changeAt(i)) {
        return;
      }
      wizard.setChange(i, r.change);
    }

    // The change of values of a mapped column: what it does now, and a way to edit it.
    Widget changeButton(int i) {
      if (s.fields[i] == null) return const SizedBox.shrink();
      final summary = changeSummary(l, s.changeAt(i));
      return Align(
        alignment: AlignmentDirectional.centerStart,
        child: TextButton.icon(
          key: ValueKey('imp-change-$i'),
          onPressed: () => openChange(i),
          icon: const Icon(AppIcons.edit, size: 18),
          label: Text(
            summary == null
                ? l.impChangeValues
                : '${l.impChangeValues}: $summary',
            overflow: TextOverflow.ellipsis,
          ),
        ),
      );
    }

    String sample(int i) {
      for (final r in preview.rows) {
        if (i < r.length && r[i].trim().isNotEmpty) return r[i];
      }
      return '';
    }

    Widget fileColumn(int i) => Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Text(
          preview.columns[i],
          style: Theme.of(context).textTheme.titleSmall,
          overflow: TextOverflow.ellipsis,
        ),
        Text(
          sample(i).isEmpty ? '—' : '${l.impColSample}: ${sample(i)}',
          style: Theme.of(context).textTheme.bodySmall
              ?.copyWith(color: scheme.onSurfaceVariant),
          maxLines: 1,
          overflow: TextOverflow.ellipsis,
        ),
      ],
    );

    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Wrap(
          spacing: 8,
          runSpacing: 8,
          children: [
            OutlinedButton.icon(
              key: const ValueKey('imp-saved-mappings'),
              onPressed: () => _openSaved(context),
              icon: const Icon(AppIcons.bookmark),
              label: Text(l.impMappingsMenu),
            ),
            OutlinedButton.icon(
              key: const ValueKey('imp-save-mapping'),
              onPressed: () => _save(context, ref),
              icon: const Icon(AppIcons.save),
              label: Text(l.impSaveMapping),
            ),
            OutlinedButton(
              key: const ValueKey('imp-profile-export-open'),
              onPressed: () => showExportProfileDialog(context),
              child: Text(l.impProfExport),
            ),
            OutlinedButton(
              key: const ValueKey('imp-profile-import-open'),
              onPressed: () => showImportProfileDialog(context),
              child: Text(l.impProfImport),
            ),
            if (canCreateFields)
              FocusReturningButton(
                key: const ValueKey('imp-new-fields'),
                outlined: true,
                onPressed: newFields,
                icon: const Icon(AppIcons.add),
                label: Text(l.impNewFields),
              ),
          ],
        ),
        if (s.savedError != null)
          Padding(
            padding: const EdgeInsets.only(top: 8),
            child: Text(
              errorMessage(s.savedError!),
              style: TextStyle(color: scheme.error),
            ),
          ),
        const SizedBox(height: 8),
        Text(
          s.proposedFrom != null
              ? l.impProposalSaved(s.proposedFrom!)
              : l.impProposalByName,
          style: Theme.of(context).textTheme.bodySmall,
        ),
        const SizedBox(height: 12),
        LayoutBuilder(
          builder: (context, c) {
            final wide = c.maxWidth >= 640;
            return Column(
              children: [
                for (var i = 0; i < preview.columns.length; i++)
                  Padding(
                    key: ValueKey('imp-row-$i'),
                    padding: const EdgeInsets.symmetric(vertical: 6),
                    child: wide
                        ? Row(
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: [
                              Expanded(flex: 3, child: fileColumn(i)),
                              const SizedBox(width: 12),
                              Expanded(
                                flex: 3,
                                child: Column(
                                  crossAxisAlignment: CrossAxisAlignment.start,
                                  children: [
                                    dropdown(i),
                                    languagePicker(i),
                                    changeButton(i),
                                    newFieldButton(i),
                                  ],
                                ),
                              ),
                            ],
                          )
                        : Column(
                            crossAxisAlignment: CrossAxisAlignment.stretch,
                            children: [
                              fileColumn(i),
                              const SizedBox(height: 6),
                              dropdown(i),
                              languagePicker(i),
                              changeButton(i),
                              newFieldButton(i),
                            ],
                          ),
                  ),
              ],
            );
          },
        ),
        const SizedBox(height: 8),
        Text(
          '* ${l.impRequiredNew}',
          style: Theme.of(context).textTheme.bodySmall,
        ),
        const SizedBox(height: 8),
        if (keepsExternalRefs(entity))
          _Note(
            key: const ValueKey('imp-ext-refs-hint'),
            icon: AppIcons.info,
            color: scheme.onSurfaceVariant,
            text: l.impExtRefsHint,
          ),
        const SizedBox(height: 8),
        _FixedValues(entity: entity, fixed: s.fixed, custom: s.custom),
        const SizedBox(height: 16),
        _SkipRows(header: preview.columns, filters: s.filters),
        const SizedBox(height: 16),
        _DuplicateRule(rule: s.onDuplicate),
        const SizedBox(height: 8),
        if (s.fields.contains(externalIdField) ||
            s.fixed.containsKey(externalIdField))
          _MatchOnChoice(value: s.matchOn),
        if (s.customError != null)
          _Note(
            key: const ValueKey('imp-custom-load-failed'),
            icon: AppIcons.warningAmber,
            color: scheme.tertiary,
            text: l.impCustomLoadFailed(errorMessage(s.customError!)),
          ),
        if (s.customError != null)
          Align(
            alignment: AlignmentDirectional.centerStart,
            child: TextButton(
              key: const ValueKey('imp-custom-retry'),
              onPressed: wizard.loadCustomFields,
              child: Text(l.retry),
            ),
          ),
        if (s.droppedCustom.isNotEmpty)
          _Note(
            key: const ValueKey('imp-custom-dropped'),
            icon: AppIcons.warningAmber,
            color: scheme.tertiary,
            text: l.impCustomMissing(s.droppedCustom.join(', ')),
          ),
        if (check.unknownCustom.isNotEmpty)
          _Note(
            key: const ValueKey('imp-custom-unknown'),
            icon: AppIcons.error,
            color: scheme.error,
            text: l.impCustomUnknown(check.unknownCustom.join(', ')),
          ),
        if (check.externalSourceMissing)
          _Note(
            icon: AppIcons.error,
            color: scheme.error,
            text: l.impExtSourceMissing,
          ),
        if (check.keyMissing)
          _Note(
            icon: AppIcons.error,
            color: scheme.error,
            text: l.impKeyMissing(check.missingKeys.join(', ')),
          ),
        for (final f in check.duplicates)
          _Note(
            icon: AppIcons.error,
            color: scheme.error,
            text: l.impDuplicateField(f),
          ),
        for (final g in check.unmetGroups)
          _Note(
            icon: AppIcons.warningAmber,
            color: scheme.tertiary,
            text: l.impNeedOneOf(g.join(', ')),
          ),
        if (check.unmappedRequired.isNotEmpty)
          _Note(
            icon: AppIcons.warningAmber,
            color: scheme.tertiary,
            text: l.impUnmappedRequired(check.unmappedRequired.join(', ')),
          ),
        if (check.unmapped.isEmpty)
          _Note(
            icon: AppIcons.checkCircle,
            color: scheme.primary,
            text: l.impAllMapped,
          )
        else
          _Note(
            icon: AppIcons.info,
            color: scheme.onSurfaceVariant,
            text: l.impUnmapped(check.unmapped.join(', ')),
          ),
      ],
    );
  }
}

/// Fields that get one value in every row instead of a file column (ADR 0100).
class _FixedValues extends ConsumerWidget {
  const _FixedValues({
    required this.entity,
    required this.fixed,
    required this.custom,
  });
  final ImportDescription entity;
  final Map<String, String> fixed;
  final List<CustomFieldDefinition> custom;

  Future<void> _add(BuildContext context, WidgetRef ref) async {
    final result = await showDialog<(String, String)>(
      context: context,
      builder: (_) => _FixedValueDialog(
        custom: custom,
        fields: [
          for (final c in fixableColumns(entity, custom: custom))
            if (!fixed.containsKey(c.name)) c,
        ],
      ),
    );
    if (result == null) return;
    ref.read(importWizardProvider.notifier).setFixed(result.$1, result.$2);
  }

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final l = context.l10n;
    final theme = Theme.of(context);
    final lang = Localizations.localeOf(context).languageCode;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Text(l.impFixedValues, style: theme.textTheme.titleSmall),
        Text(
          l.impFixedHelp,
          style: theme.textTheme.bodySmall?.copyWith(
            color: theme.colorScheme.onSurfaceVariant,
          ),
        ),
        for (final e in fixed.entries)
          ListTile(
            key: ValueKey('imp-fixed-${e.key}'),
            contentPadding: EdgeInsets.zero,
            dense: true,
            title: Text(importFieldTitle(e.key, custom, lang)),
            subtitle: Text(e.value, overflow: TextOverflow.ellipsis),
            trailing: IconButton(
              key: ValueKey('imp-fixed-remove-${e.key}'),
              tooltip: l.impRemoveFixed(e.key),
              icon: const Icon(AppIcons.delete),
              onPressed: () =>
                  ref.read(importWizardProvider.notifier).removeFixed(e.key),
            ),
          ),
        const SizedBox(height: 4),
        OutlinedButton.icon(
          key: const ValueKey('imp-add-fixed'),
          onPressed: () => _add(context, ref),
          icon: const Icon(AppIcons.add),
          label: Text(l.impAddFixed),
        ),
      ],
    );
  }
}

/// Asks for a field and the value it gets in every row. A date field takes a typed `YYYY-MM-DD`
/// date or one from a date picker, and only a date the server reads.
class _FixedValueDialog extends StatefulWidget {
  const _FixedValueDialog({required this.fields, this.custom = const []});
  final List<ImportColumn> fields;
  final List<CustomFieldDefinition> custom;

  @override
  State<_FixedValueDialog> createState() => _FixedValueDialogState();
}

class _FixedValueDialogState extends State<_FixedValueDialog> {
  late ImportColumn? _field = widget.fields.firstOrNull;
  final _value = TextEditingController();

  @override
  void dispose() {
    _value.dispose();
    super.dispose();
  }

  bool get _isDate => _field?.kind == ColumnKind.date;

  /// A typed date that the importer would not read.
  bool get _badDate =>
      _isDate &&
      _value.text.trim().isNotEmpty &&
      parseIsoDate(_value.text) == null;

  bool get _ok => _field != null && _value.text.trim().isNotEmpty && !_badDate;

  // The picker offers every year a `YYYY-MM-DD` date can have.
  static final _firstDate = DateTime(1);
  static final _lastDate = DateTime(9999, 12, 31);

  Future<void> _pickDate() async {
    final current = parseIsoDate(_value.text);
    final now = DateTime.now();
    final d = await showDatePicker(
      context: context,
      initialDate: current ?? DateTime(now.year, now.month, now.day),
      firstDate: _firstDate,
      lastDate: _lastDate,
    );
    if (d == null) return;
    setState(() => _value.text = isoDate(d));
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    return AlertDialog(
      title: Text(l.impAddFixed),
      content: Column(
        mainAxisSize: MainAxisSize.min,
        children: [
          DropdownButtonFormField<String>(
            key: const ValueKey('imp-fixed-field'),
            isExpanded: true,
            initialValue: _field?.name,
            decoration: InputDecoration(labelText: l.impColField),
            items: [
              for (final f in widget.fields)
                DropdownMenuItem(
                  value: f.name,
                  child: Text(
                    importFieldTitle(
                      f.name,
                      widget.custom,
                      Localizations.localeOf(context).languageCode,
                    ),
                  ),
                ),
            ],
            onChanged: (v) => setState(() {
              final next = widget.fields.firstWhere((f) => f.name == v);
              // A typed value does not carry over between a date and another kind of field.
              if ((next.kind == ColumnKind.date) != _isDate) _value.clear();
              _field = next;
            }),
          ),
          const SizedBox(height: 12),
          TextField(
            key: const ValueKey('imp-fixed-value'),
            controller: _value,
            // A date can be typed (any year) or picked.
            keyboardType: _isDate ? TextInputType.datetime : null,
            decoration: InputDecoration(
              labelText: l.impFixedValue,
              hintText: _isDate ? l.impFixedDateHint : null,
              errorText: _badDate ? l.impFixedDateInvalid : null,
              suffixIcon: _isDate
                  ? IconButton(
                      key: const ValueKey('imp-fixed-pick-date'),
                      tooltip: l.impPickDate,
                      icon: const Icon(AppIcons.event),
                      onPressed: _pickDate,
                    )
                  : null,
            ),
            onChanged: (_) => setState(() {}),
          ),
        ],
      ),
      actions: [
        TextButton(
          onPressed: () => Navigator.pop(context),
          child: Text(l.cancel),
        ),
        FilledButton(
          key: const ValueKey('imp-fixed-ok'),
          onPressed: _ok
              ? () => Navigator.pop(context, (_field!.name, _value.text.trim()))
              : null,
          child: Text(l.save),
        ),
      ],
    );
  }
}

/// The words of a condition.
String filterOpLabel(AppLocalizations l, FilterOp op) => switch (op) {
  FilterOp.equals => l.impOpEquals,
  FilterOp.notEquals => l.impOpNotEquals,
  FilterOp.empty => l.impOpEmpty,
  FilterOp.notEmpty => l.impOpNotEmpty,
  FilterOp.$unknown => op.name,
};

/// A condition as a person reads it: `status is archived`.
String filterLabel(AppLocalizations l, RowFilter f) => [
  f.column,
  filterOpLabel(l, f.op),
  if (filterTakesValue(f.op) && f.value != null) f.value!,
].join(' ');

/// Conditions on file columns: rows for which any holds are not checked and not imported.
class _SkipRows extends ConsumerWidget {
  const _SkipRows({required this.header, required this.filters});
  final List<String> header;
  final List<RowFilter> filters;

  Future<void> _add(BuildContext context, WidgetRef ref) async {
    final s = ref.read(importWizardProvider);
    final file = s.file;
    if (file == null) return;
    final f = await showDialog<RowFilter>(
      context: context,
      builder: (_) =>
          _FilterDialog(header: header, fileId: file.id, sheet: s.sheet),
    );
    if (f == null) return;
    ref.read(importWizardProvider.notifier).addFilter(f);
  }

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final l = context.l10n;
    final theme = Theme.of(context);
    // Conditions on a column this header does not have (kept from another sheet).
    final present = {for (final h in header) normalizeName(h)};
    final stale = {
      for (var i = 0; i < filters.length; i++)
        if (!present.contains(normalizeName(filters[i].column))) i,
    };
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Text(l.impSkipRows, style: theme.textTheme.titleSmall),
        Text(
          l.impSkipHelp,
          style: theme.textTheme.bodySmall?.copyWith(
            color: theme.colorScheme.onSurfaceVariant,
          ),
        ),
        Text(
          l.impSkipRaw,
          key: const ValueKey('imp-skip-raw'),
          style: theme.textTheme.bodySmall?.copyWith(
            color: theme.colorScheme.onSurfaceVariant,
          ),
        ),
        for (var i = 0; i < filters.length; i++)
          ListTile(
            key: ValueKey('imp-filter-$i'),
            contentPadding: EdgeInsets.zero,
            dense: true,
            leading: stale.contains(i)
                ? Icon(AppIcons.error, color: theme.colorScheme.error)
                : null,
            title: Text(
              filterLabel(l, filters[i]),
              overflow: TextOverflow.ellipsis,
            ),
            subtitle: stale.contains(i)
                ? Text(
                    l.impConditionColumnMissing(filters[i].column),
                    key: ValueKey('imp-filter-stale-$i'),
                    style: TextStyle(color: theme.colorScheme.error),
                  )
                : null,
            trailing: IconButton(
              key: ValueKey('imp-filter-remove-$i'),
              tooltip: l.impRemoveCondition(filters[i].column),
              icon: const Icon(AppIcons.delete),
              onPressed: () =>
                  ref.read(importWizardProvider.notifier).removeFilter(i),
            ),
          ),
        const SizedBox(height: 4),
        OutlinedButton.icon(
          key: const ValueKey('imp-add-filter'),
          onPressed: header.isEmpty ? null : () => _add(context, ref),
          icon: const Icon(AppIcons.add),
          label: Text(l.impAddCondition),
        ),
      ],
    );
  }
}

/// Asks for a file column, a condition and, for `is` and `is not`, the value; the distinct
/// values of the chosen column are offered as the value is typed.
class _FilterDialog extends ConsumerStatefulWidget {
  const _FilterDialog({
    required this.header,
    required this.fileId,
    required this.sheet,
  });
  final List<String> header;
  final String fileId;
  final String? sheet;

  @override
  ConsumerState<_FilterDialog> createState() => _FilterDialogState();
}

class _FilterDialogState extends ConsumerState<_FilterDialog> {
  late String _column = widget.header.first;
  FilterOp _op = FilterOp.equals;
  String _value = '';

  bool get _ok => !filterTakesValue(_op) || _value.trim().isNotEmpty;

  /// The distinct values of the chosen column; empty while loading or when they cannot be read.
  List<String> get _choices {
    final answer = ref
        .watch(
          importColumnValuesProvider((
            fileId: widget.fileId,
            sheet: widget.sheet,
            column: _column,
            label: null,
          )),
        )
        .value;
    return [for (final v in answer?.values ?? const <ColumnValue>[]) v.value];
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final takesValue = filterTakesValue(_op);
    final choices = takesValue ? _choices : const <String>[];
    return AlertDialog(
      title: Text(l.impAddCondition),
      content: SizedBox(
        width: 420,
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            DropdownButtonFormField<String>(
              key: const ValueKey('imp-filter-column'),
              isExpanded: true,
              initialValue: _column,
              decoration: InputDecoration(labelText: l.impConditionColumn),
              items: [
                for (final h in widget.header.toSet())
                  DropdownMenuItem(
                    value: h,
                    child: Text(h, overflow: TextOverflow.ellipsis),
                  ),
              ],
              onChanged: (v) => setState(() {
                if (v == null || v == _column) return;
                _column = v;
                // The typed value belonged to the other column.
                _value = '';
              }),
            ),
            const SizedBox(height: 12),
            DropdownButtonFormField<FilterOp>(
              key: const ValueKey('imp-filter-op'),
              isExpanded: true,
              initialValue: _op,
              decoration: InputDecoration(labelText: l.impConditionOp),
              items: [
                for (final op in FilterOp.$valuesDefined)
                  DropdownMenuItem(
                    value: op,
                    child: Text(filterOpLabel(l, op)),
                  ),
              ],
              onChanged: (v) => setState(() {
                _op = v ?? _op;
                // The value field goes away with an op that compares no value, and comes back
                // empty: drop the value too, so what is saved is what is shown. Between `is` and
                // `is not` the field stays, and so does its value.
                if (!filterTakesValue(_op)) _value = '';
              }),
            ),
            if (takesValue) ...[
              const SizedBox(height: 12),
              Autocomplete<String>(
                // A new column brings its own values.
                key: ValueKey('imp-filter-values-$_column'),
                optionsBuilder: (v) {
                  final typed = normalizeName(v.text);
                  return choices.where(
                    (c) => typed.isEmpty || c.toLowerCase().contains(typed),
                  );
                },
                onSelected: (v) => setState(() => _value = v),
                fieldViewBuilder: (context, controller, focus, submit) =>
                    TextField(
                      key: const ValueKey('imp-filter-value'),
                      controller: controller,
                      focusNode: focus,
                      decoration: InputDecoration(labelText: l.impFixedValue),
                      onChanged: (v) => setState(() => _value = v),
                      onSubmitted: (_) => submit(),
                    ),
              ),
            ],
          ],
        ),
      ),
      actions: [
        TextButton(
          onPressed: () => Navigator.pop(context),
          child: Text(l.cancel),
        ),
        FilledButton(
          key: const ValueKey('imp-filter-ok'),
          onPressed: _ok
              ? () => Navigator.pop(
                  context,
                  rowFilter(_column, _op, _value.trim()),
                )
              : null,
          child: Text(l.save),
        ),
      ],
    );
  }
}

/// What a run does with rows that have the same key.
class _DuplicateRule extends ConsumerWidget {
  const _DuplicateRule({required this.rule});
  final OnDuplicate rule;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final l = context.l10n;
    final theme = Theme.of(context);
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Text(l.impDuplicateKeys, style: theme.textTheme.titleSmall),
        Text(
          l.impDuplicateKeysHelp,
          style: theme.textTheme.bodySmall?.copyWith(
            color: theme.colorScheme.onSurfaceVariant,
          ),
        ),
        const SizedBox(height: 8),
        ConstrainedBox(
          constraints: const BoxConstraints(maxWidth: 360),
          child: DropdownButtonFormField<OnDuplicate>(
            key: ValueKey('imp-on-duplicate-${rule.json}'),
            isExpanded: true,
            initialValue: rule,
            decoration: InputDecoration(
              labelText: l.impDuplicateKeys,
              isDense: true,
            ),
            items: [
              DropdownMenuItem(
                value: OnDuplicate.error,
                child: Text(l.impDupError),
              ),
              DropdownMenuItem(
                value: OnDuplicate.first,
                child: Text(l.impDupFirst),
              ),
              DropdownMenuItem(
                value: OnDuplicate.last,
                child: Text(l.impDupLast),
              ),
            ],
            onChanged: (v) {
              if (v != null) {
                ref.read(importWizardProvider.notifier).setOnDuplicate(v);
              }
            },
          ),
        ),
      ],
    );
  }
}

/// How rows find their record (ADR 0103): by the key, or by the external id when it is known.
/// Shown only while `external_id` is mapped.
class _MatchOnChoice extends ConsumerWidget {
  const _MatchOnChoice({required this.value});
  final String value;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final l = context.l10n;
    final theme = Theme.of(context);
    return Padding(
      key: const ValueKey('imp-match-on'),
      padding: const EdgeInsets.only(bottom: 8),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text(l.impMatchOn, style: theme.textTheme.titleSmall),
          const SizedBox(height: 4),
          SegmentedButton<String>(
            segments: [
              ButtonSegment(
                value: matchOnKey,
                label: Text(
                  l.impMatchOnKey,
                  key: const ValueKey('imp-match-on-key'),
                ),
              ),
              ButtonSegment(
                value: matchOnExternalId,
                label: Text(
                  l.impMatchOnExternalId,
                  key: const ValueKey('imp-match-on-external-id'),
                ),
              ),
            ],
            selected: {value},
            onSelectionChanged: (v) =>
                ref.read(importWizardProvider.notifier).setMatchOn(v.first),
          ),
          const SizedBox(height: 4),
          Text(
            l.impMatchOnHelp,
            style: theme.textTheme.bodySmall?.copyWith(
              color: theme.colorScheme.onSurfaceVariant,
            ),
          ),
        ],
      ),
    );
  }
}

class _Note extends StatelessWidget {
  const _Note({
    super.key,
    required this.icon,
    required this.color,
    required this.text,
  });
  final IconData icon;
  final Color color;
  final String text;

  @override
  Widget build(BuildContext context) => Padding(
    padding: const EdgeInsets.symmetric(vertical: 2),
    child: Semantics(
      liveRegion: true,
      child: Row(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Icon(icon, size: 18, color: color),
          const SizedBox(width: 8),
          Expanded(child: Text(text)),
        ],
      ),
    ),
  );
}

/// Asks for the name to save the mapping under.
class _NameDialog extends StatefulWidget {
  const _NameDialog({required this.initial});
  final String initial;

  @override
  State<_NameDialog> createState() => _NameDialogState();
}

class _NameDialogState extends State<_NameDialog> {
  late final _name = TextEditingController(text: widget.initial);

  @override
  void dispose() {
    _name.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    return AlertDialog(
      title: Text(l.impSaveMapping),
      content: TextField(
        key: const ValueKey('imp-mapping-name'),
        controller: _name,
        autofocus: true,
        decoration: InputDecoration(labelText: l.impMappingName),
        onSubmitted: (v) => Navigator.pop(context, v.trim()),
      ),
      actions: [
        TextButton(
          onPressed: () => Navigator.pop(context),
          child: Text(l.cancel),
        ),
        FilledButton(
          key: const ValueKey('imp-mapping-name-ok'),
          onPressed: () => Navigator.pop(context, _name.text.trim()),
          child: Text(l.save),
        ),
      ],
    );
  }
}

/// The saved mappings of the entity: tap one to take it, or delete it.
class _SavedMappingsDialog extends ConsumerWidget {
  const _SavedMappingsDialog();

  Future<void> _delete(
    BuildContext context,
    WidgetRef ref,
    ImportMapping m,
  ) async {
    final l = context.l10n;
    final sure = await showDialog<bool>(
      context: context,
      builder: (ctx) => AlertDialog(
        title: Text(l.delete),
        content: Text(l.impDeleteMappingConfirm(m.name)),
        actions: [
          TextButton(
            onPressed: () => Navigator.pop(ctx, false),
            child: Text(l.cancel),
          ),
          FilledButton(
            key: const ValueKey('imp-delete-mapping-confirm'),
            onPressed: () => Navigator.pop(ctx, true),
            child: Text(l.delete),
          ),
        ],
      ),
    );
    if (sure != true || !context.mounted) return;
    await runAction(
      context,
      () => ref.read(importWizardProvider.notifier).deleteMapping(m),
      success: l.impMappingDeleted(m.name),
    );
  }

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final l = context.l10n;
    final s = ref.watch(importWizardProvider);
    return AlertDialog(
      title: Text(l.impMappingsMenu),
      content: SizedBox(
        width: 420,
        child: s.savedLoading
            ? const LinearProgressIndicator()
            : s.saved.isEmpty
            ? Text(l.impNoMappings)
            : ListView(
                shrinkWrap: true,
                children: [
                  for (final m in s.saved)
                    ListTile(
                      key: ValueKey('imp-mapping-${m.name}'),
                      contentPadding: EdgeInsets.zero,
                      title: Text(m.name, overflow: TextOverflow.ellipsis),
                      onTap: () {
                        ref.read(importWizardProvider.notifier).useMapping(m);
                        Navigator.pop(context);
                      },
                      trailing: IconButton(
                        key: ValueKey('imp-mapping-delete-${m.name}'),
                        tooltip: l.impDeleteMapping(m.name),
                        icon: const Icon(AppIcons.delete),
                        onPressed: () => _delete(context, ref, m),
                      ),
                    ),
                ],
              ),
      ),
      actions: [
        TextButton(
          onPressed: () => Navigator.pop(context),
          child: Text(l.close),
        ),
      ],
    );
  }
}
