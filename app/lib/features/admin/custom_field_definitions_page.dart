import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../app/api.dart';
import '../../l10n/l10n.dart';
import '../../shared/actions.dart';
import '../../shared/custom_fields_logic.dart';
import '../../shared/custom_fields_section.dart'
    show customFieldDefinitionsProvider, customFieldKindLabel;

/// The most options a choice takes (the server's limit).
const maxChoiceOptions = 200;

final _keyPattern = RegExp(r'^[a-z][a-z0-9_]{0,63}$');

/// The name of an entity for a person.
String customFieldEntityLabel(AppLocalizations l, CustomFieldEntity e) =>
    switch (e) {
      CustomFieldEntity.contact => l.cfEntityContact,
      CustomFieldEntity.supplier => l.cfEntitySupplier,
      CustomFieldEntity.product => l.cfEntityProduct,
      _ => l.cfEntityCustomer,
    };

/// The language codes the label inputs offer: the company's content languages, then any language
/// a stored label has that the company no longer lists (so it can be seen and removed).
List<String> labelLanguages(List<String> company, Iterable<String> stored) => [
  ...company,
  for (final c in stored.toSet())
    if (!company.contains(c)) c,
];

/// Additional fields (ADR 0118): the integrator-defined fields of customers, contacts, suppliers
/// and products. List per entity, create, edit (incl. the options of a choice), deactivate and
/// delete; the server refuses deleting a field that is in use (409) and says to deactivate it.
class CustomFieldDefinitionsPage extends ConsumerStatefulWidget {
  const CustomFieldDefinitionsPage({super.key});

  @override
  ConsumerState<CustomFieldDefinitionsPage> createState() =>
      _CustomFieldDefinitionsPageState();
}

class _CustomFieldDefinitionsPageState
    extends ConsumerState<CustomFieldDefinitionsPage> {
  CustomFieldEntity _entity = CustomFieldEntity.customer;

  Future<void> _edit([CustomFieldDefinition? d]) async {
    final saved = await showDialog<bool>(
      context: context,
      builder: (_) =>
          CustomFieldDefinitionDialog(entity: _entity, definition: d),
    );
    if (saved == true && mounted) {
      ref.invalidate(customFieldDefinitionsProvider(_entity));
    }
  }

  Future<void> _delete(CustomFieldDefinition d) async {
    final l = context.l10n;
    final sure = await showDialog<bool>(
      context: context,
      builder: (ctx) => AlertDialog(
        title: Text(l.delete),
        content: Text(l.cfDeleteConfirm(d.key)),
        actions: [
          TextButton(
            onPressed: () => Navigator.pop(ctx, false),
            child: Text(l.cancel),
          ),
          FilledButton(
            key: const ValueKey('cfdef-delete-confirm'),
            onPressed: () => Navigator.pop(ctx, true),
            child: Text(l.delete),
          ),
        ],
      ),
    );
    if (sure != true || !mounted) return;
    // A 409 (in use) is shown as the server's message: "... deactivate it instead".
    final ok = await runAction(
      context,
      () => ref.read(apiProvider).customFields.deleteDefinition(id: d.id),
      success: l.cfDeleted,
    );
    if (ok && mounted) ref.invalidate(customFieldDefinitionsProvider(_entity));
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final theme = Theme.of(context);
    final lang = Localizations.localeOf(context).languageCode;
    final defs = ref.watch(customFieldDefinitionsProvider(_entity));
    return ListView(
      padding: const EdgeInsets.all(16),
      children: [
        Row(
          children: [
            Expanded(
              child: Semantics(
                header: true,
                child: Text(
                  l.adminCustomFields,
                  style: theme.textTheme.headlineSmall,
                ),
              ),
            ),
            FilledButton.icon(
              key: const ValueKey('cfdef-new'),
              onPressed: () => _edit(),
              icon: const Icon(Icons.add),
              label: Text(l.cfNew),
            ),
          ],
        ),
        const SizedBox(height: 12),
        Wrap(
          spacing: 12,
          runSpacing: 8,
          crossAxisAlignment: WrapCrossAlignment.center,
          children: [
            Text(l.cfEntityLabel),
            SegmentedButton<CustomFieldEntity>(
              key: const ValueKey('cfdef-entity'),
              showSelectedIcon: false,
              segments: [
                for (final e in const [
                  CustomFieldEntity.customer,
                  CustomFieldEntity.contact,
                  CustomFieldEntity.supplier,
                  CustomFieldEntity.product,
                ])
                  ButtonSegment(
                    value: e,
                    label: Text(customFieldEntityLabel(l, e)),
                  ),
              ],
              selected: {_entity},
              onSelectionChanged: (s) => setState(() => _entity = s.first),
            ),
          ],
        ),
        const SizedBox(height: 8),
        defs.when(
          loading: () => const LinearProgressIndicator(),
          error: (e, _) => Row(
            children: [
              Expanded(child: Text(errorMessage(e))),
              TextButton(
                key: const ValueKey('cfdef-retry'),
                onPressed: () =>
                    ref.invalidate(customFieldDefinitionsProvider(_entity)),
                child: Text(l.retry),
              ),
            ],
          ),
          data: (list) => list.isEmpty
              ? Padding(
                  key: const ValueKey('cfdef-empty'),
                  padding: const EdgeInsets.symmetric(vertical: 16),
                  child: Text(l.cfEmpty),
                )
              : Column(
                  children: [
                    for (final d in list)
                      ListTile(
                        key: ValueKey('cfdef-${d.key}'),
                        title: Text(fieldLabel(d, lang)),
                        subtitle: Text(
                          [
                            d.key,
                            customFieldKindLabel(l, d.kind),
                            if (!d.active) l.inactive,
                          ].join(' · '),
                        ),
                        trailing: Row(
                          mainAxisSize: MainAxisSize.min,
                          children: [
                            IconButton(
                              key: ValueKey('cfdef-edit-${d.key}'),
                              tooltip: l.edit,
                              icon: const Icon(Icons.edit_outlined),
                              onPressed: () => _edit(d),
                            ),
                            IconButton(
                              key: ValueKey('cfdef-del-${d.key}'),
                              tooltip: l.delete,
                              icon: const Icon(Icons.delete_outline),
                              onPressed: () => _delete(d),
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

/// One option of a choice while it is edited: its value and a label per language.
class _OptionRow {
  _OptionRow(this.languages, [ChoiceOption? o])
    : value = TextEditingController(text: o?.value ?? ''),
      labels = {
        for (final c in languages)
          c: TextEditingController(text: o?.labels?[c] ?? ''),
      };
  final List<String> languages;
  final TextEditingController value;
  final Map<String, TextEditingController> labels;

  void dispose() {
    value.dispose();
    for (final c in labels.values) {
      c.dispose();
    }
  }
}

/// Create ([definition] null) or edit dialog of an additional field; pops true when saved. Key
/// and type are fixed once created, because stored values refer to them.
class CustomFieldDefinitionDialog extends ConsumerStatefulWidget {
  const CustomFieldDefinitionDialog({
    super.key,
    required this.entity,
    this.definition,
  });
  final CustomFieldEntity entity;
  final CustomFieldDefinition? definition;

  @override
  ConsumerState<CustomFieldDefinitionDialog> createState() =>
      _CustomFieldDefinitionDialogState();
}

class _CustomFieldDefinitionDialogState
    extends ConsumerState<CustomFieldDefinitionDialog> {
  late final List<String> _languages = labelLanguages(languageCodes, [
    ...?widget.definition?.labels.keys,
    for (final o in widget.definition?.options ?? const <ChoiceOption>[])
      ...?o.labels?.keys,
  ]);
  late final _key = TextEditingController(text: widget.definition?.key);
  late final Map<String, TextEditingController> _labels = {
    for (final c in _languages)
      c: TextEditingController(text: widget.definition?.labels[c] ?? ''),
  };
  late final _sort = TextEditingController(
    text: '${widget.definition?.sortOrder ?? 0}',
  );
  late CustomFieldKind _kind = widget.definition?.kind ?? CustomFieldKind.text;
  late bool _active = widget.definition?.active ?? true;
  late final List<_OptionRow> _options = [
    for (final o in widget.definition?.options ?? const <ChoiceOption>[])
      _OptionRow(_languages, o),
  ];
  bool _busy = false;
  String? _error;

  bool get _editing => widget.definition != null;

  @override
  void dispose() {
    _key.dispose();
    _sort.dispose();
    for (final c in _labels.values) {
      c.dispose();
    }
    for (final o in _options) {
      o.dispose();
    }
    super.dispose();
  }

  /// The labels that say something, trimmed.
  static Map<String, String> _clean(Map<String, TextEditingController> m) => {
    for (final e in m.entries)
      if (e.value.text.trim().isNotEmpty) e.key: e.value.text.trim(),
  };

  /// Mirrors the server rules; returns an error message or null.
  String? _check() {
    final l = context.l10n;
    if (!_keyPattern.hasMatch(_key.text.trim())) return l.cfKeyInvalid;
    if (_clean(_labels).isEmpty) return l.cfLabelRequired;
    if (int.tryParse(_sort.text.trim()) == null) return l.sortOrderInvalid;
    if (_kind == CustomFieldKind.choice) {
      if (_options.isEmpty) return l.cfOptionsNeeded;
      if (_options.length > maxChoiceOptions) return l.cfOptionsTooMany;
      final seen = <String>{};
      for (final o in _options) {
        final v = o.value.text.trim();
        if (v.isEmpty) return l.cfOptionValueBlank;
        if (!seen.add(v)) return l.cfOptionDuplicate;
      }
    }
    return null;
  }

  Future<void> _save() async {
    final problem = _check();
    if (problem != null) {
      setState(() => _error = problem);
      return;
    }
    setState(() {
      _busy = true;
      _error = null;
    });
    final body = CustomFieldDefinitionInput(
      entity: widget.entity,
      key: _key.text.trim(),
      kind: _kind,
      labels: _clean(_labels),
      options: _kind == CustomFieldKind.choice
          ? [
              for (final o in _options)
                ChoiceOption(
                  value: o.value.text.trim(),
                  labels: _clean(o.labels),
                ),
            ]
          : null,
      sortOrder: int.parse(_sort.text.trim()),
      active: _active,
    );
    final api = ref.read(apiProvider).customFields;
    final d = widget.definition;
    final ok = await runAction(context, () async {
      if (d == null) {
        await api.createDefinition(body: body);
      } else {
        await api.updateDefinition(id: d.id, body: body);
      }
    }, success: context.l10n.saved);
    if (!mounted) return;
    if (ok) {
      Navigator.pop(context, true);
    } else {
      setState(() => _busy = false);
    }
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final theme = Theme.of(context);
    // Closing the dialog is refused while the save request runs, so the list always refreshes
    // from the dialog's result.
    return PopScope(
      canPop: !_busy,
      child: AlertDialog(
        title: Text(_editing ? l.cfEdit : l.cfNew),
        content: SizedBox(
          width: 560,
          child: SingleChildScrollView(
            child: Column(
              mainAxisSize: MainAxisSize.min,
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text(
                  customFieldEntityLabel(l, widget.entity),
                  style: theme.textTheme.titleSmall,
                ),
                TextField(
                  key: const ValueKey('cfdef-key'),
                  controller: _key,
                  enabled: !_editing && !_busy,
                  autofocus: !_editing,
                  decoration: InputDecoration(labelText: l.cfKey),
                ),
                const SizedBox(height: 8),
                DropdownButtonFormField<CustomFieldKind>(
                  key: const ValueKey('cfdef-kind'),
                  initialValue: _kind,
                  isExpanded: true,
                  decoration: InputDecoration(labelText: l.type),
                  items: [
                    for (final k in const [
                      CustomFieldKind.text,
                      CustomFieldKind.number,
                      CustomFieldKind.boolean,
                      CustomFieldKind.date,
                      CustomFieldKind.choice,
                    ])
                      DropdownMenuItem(
                        value: k,
                        child: Text(customFieldKindLabel(l, k)),
                      ),
                  ],
                  onChanged: _editing || _busy
                      ? null
                      : (v) => setState(() => _kind = v ?? _kind),
                ),
                for (final c in _languages)
                  TextField(
                    key: ValueKey('cfdef-label-$c'),
                    controller: _labels[c],
                    enabled: !_busy,
                    decoration: InputDecoration(
                      labelText: l.cfLabelIn(languageName(c)),
                    ),
                  ),
                TextField(
                  key: const ValueKey('cfdef-sort'),
                  controller: _sort,
                  enabled: !_busy,
                  keyboardType: TextInputType.number,
                  decoration: InputDecoration(labelText: l.sortOrder),
                ),
                SwitchListTile(
                  key: const ValueKey('cfdef-active'),
                  contentPadding: EdgeInsets.zero,
                  title: Text(l.active),
                  value: _active,
                  onChanged: _busy ? null : (v) => setState(() => _active = v),
                ),
                if (_kind == CustomFieldKind.choice) ...[
                  Semantics(
                    header: true,
                    child: Text(
                      l.attrOptions,
                      style: theme.textTheme.titleSmall,
                    ),
                  ),
                  for (final (i, o) in _options.indexed)
                    Card(
                      key: ObjectKey(o),
                      margin: const EdgeInsets.symmetric(vertical: 6),
                      child: Padding(
                        padding: const EdgeInsets.all(8),
                        child: Column(
                          children: [
                            Row(
                              children: [
                                Expanded(
                                  child: TextField(
                                    key: ValueKey('cfdef-option-value-$i'),
                                    controller: o.value,
                                    enabled: !_busy,
                                    decoration: InputDecoration(
                                      labelText: l.attrOptionValue,
                                    ),
                                  ),
                                ),
                                IconButton(
                                  key: ValueKey('cfdef-option-remove-$i'),
                                  tooltip: l.remove,
                                  icon: const Icon(Icons.delete_outline),
                                  onPressed: _busy
                                      ? null
                                      : () => setState(() {
                                          _options.removeAt(i).dispose();
                                        }),
                                ),
                              ],
                            ),
                            for (final c in _languages)
                              TextField(
                                key: ValueKey('cfdef-option-label-$i-$c'),
                                controller: o.labels[c],
                                enabled: !_busy,
                                decoration: InputDecoration(
                                  labelText: l.cfLabelIn(languageName(c)),
                                ),
                              ),
                          ],
                        ),
                      ),
                    ),
                  TextButton.icon(
                    key: const ValueKey('cfdef-option-add'),
                    onPressed: _busy
                        ? null
                        : () => setState(
                            () => _options.add(_OptionRow(_languages)),
                          ),
                    icon: const Icon(Icons.add),
                    label: Text(l.attrAddOption),
                  ),
                ],
                if (_error != null)
                  Semantics(
                    liveRegion: true,
                    child: Padding(
                      padding: const EdgeInsets.only(top: 8),
                      child: Text(
                        _error!,
                        key: const ValueKey('cfdef-error'),
                        style: TextStyle(color: theme.colorScheme.error),
                      ),
                    ),
                  ),
              ],
            ),
          ),
        ),
        actions: [
          TextButton(
            onPressed: _busy ? null : () => Navigator.pop(context, false),
            child: Text(l.cancel),
          ),
          FilledButton(
            key: const ValueKey('cfdef-save'),
            onPressed: _busy ? null : _save,
            child: Text(l.save),
          ),
        ],
      ),
    );
  }
}
