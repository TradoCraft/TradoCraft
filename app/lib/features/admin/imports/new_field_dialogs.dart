import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../../app/api.dart';
import '../../../l10n/l10n.dart';
import 'new_field_logic.dart';

/// A definition created from a file column, and the date pattern its column is read with (when
/// its dates are not `YYYY-MM-DD`).
class NewFieldResult {
  const NewFieldResult(
    this.index,
    this.column,
    this.definition,
    this.dateFormat, {
    this.existed = false,
  });

  /// The file column, by index and header.
  final int index;
  final String column;
  final CustomFieldDefinition definition;
  final String? dateFormat;

  /// The key was taken (409) by a definition of the same kind, taken as made by an earlier
  /// attempt whose answer was lost.
  final bool existed;
}

/// Hands a definition to the wizard; whether it paired the column with it.
typedef NewFieldPairing = bool Function(NewFieldResult);

/// Creates the definition of [d], or finds the one an earlier attempt made (see
/// [createOrFindDefinition]).
Future<NewFieldResult> _createDefinition(
  WidgetRef ref,
  _Draft d,
  String entity,
  String lang,
) async {
  final api = ref.read(apiProvider).customFields;
  final input = d.input(entity, lang);
  final r = await createOrFindDefinition(
    input,
    create: () => api.createDefinition(body: input),
    list: () => api.listDefinitions(entity: input.entity),
  );
  return NewFieldResult(
    d.index,
    d.column,
    r.definition,
    d.sentDateFormat,
    existed: r.existed,
  );
}

/// What is proposed and edited for one file column.
class _Draft {
  _Draft(this.index, this.column, String key)
    : key = TextEditingController(text: key),
      label = TextEditingController(text: proposeCustomLabel(column));

  final int index;
  final String column;
  final TextEditingController key;
  final TextEditingController label;
  final options = TextEditingController();
  CustomFieldKind kind = CustomFieldKind.text;

  /// The pattern the dates of the column are written in, as read from its values.
  String? dateFormat;

  /// The person chose the kind or typed options: the values no longer change them.
  bool kindEdited = false;
  bool reading = false;
  bool read = false;
  String? readError;

  void dispose() {
    key.dispose();
    label.dispose();
    options.dispose();
  }

  void propose(ProposedKind p) {
    if (kindEdited) return;
    kind = p.kind;
    dateFormat = p.dateFormat;
    options.text = p.options.join('\n');
  }

  /// The date pattern to set on the column: only while the field stays a date.
  String? get sentDateFormat =>
      kind == CustomFieldKind.date ? dateFormat : null;

  NewFieldIssue? issue(Iterable<String> taken) => newFieldIssue(
    key: key.text.trim(),
    label: label.text,
    kind: kind,
    options: optionsFromText(options.text),
    taken: taken,
  );

  CustomFieldDefinitionInput input(String entity, String lang) => newFieldInput(
    entity: entity,
    key: key.text.trim(),
    label: label.text,
    lang: lang,
    kind: kind,
    options: optionsFromText(options.text),
  );
}

String _kindName(AppLocalizations l, CustomFieldKind k) => switch (k) {
  CustomFieldKind.text => l.cfKindText,
  CustomFieldKind.number => l.cfKindNumber,
  CustomFieldKind.boolean => l.cfKindBoolean,
  CustomFieldKind.date => l.cfKindDate,
  CustomFieldKind.choice => l.cfKindChoice,
  CustomFieldKind.$unknown => k.name,
};

String? _issueText(AppLocalizations l, NewFieldIssue? i) => switch (i) {
  null => null,
  NewFieldIssue.key => l.cfKeyInvalid,
  NewFieldIssue.keyTaken => l.impNewFieldKeyTaken,
  NewFieldIssue.label => l.impNewFieldLabelInvalid,
  NewFieldIssue.options => l.impNewFieldOptionsInvalid,
};

/// The key, label, kind and options of one draft.
class _DraftFields extends StatelessWidget {
  const _DraftFields({
    required this.draft,
    required this.prefix,
    required this.onChanged,
    this.issue,
    this.autofocus = false,
    this.enabled = true,
    this.horizontal = false,
  });

  final _Draft draft;
  final bool horizontal;
  final String prefix;
  final VoidCallback onChanged;
  final NewFieldIssue? issue;
  final bool autofocus;
  final bool enabled;

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final d = draft;
    final keyIssue =
        issue == NewFieldIssue.key || issue == NewFieldIssue.keyTaken;
    final keyField = TextField(
      key: ValueKey('$prefix-key'),
      controller: d.key,
      autofocus: autofocus,
      enabled: enabled,
      decoration: InputDecoration(
        labelText: l.cfKey,
        isDense: true,
        errorText: keyIssue ? _issueText(l, issue) : null,
        errorMaxLines: 3,
      ),
      onChanged: (_) => onChanged(),
    );
    final labelField = TextField(
      key: ValueKey('$prefix-label'),
      controller: d.label,
      enabled: enabled,
      decoration: InputDecoration(
        labelText: l.impNewFieldLabel,
        isDense: true,
        errorText: issue == NewFieldIssue.label ? _issueText(l, issue) : null,
      ),
      onChanged: (_) => onChanged(),
    );
    final kindField = DropdownButtonFormField<CustomFieldKind>(
      key: ValueKey('$prefix-kind-${d.kind.name}'),
      initialValue: d.kind,
      isExpanded: true,
      decoration: InputDecoration(labelText: l.impNewFieldKind, isDense: true),
      items: [
        for (final k in CustomFieldKind.values)
          if (k != CustomFieldKind.$unknown)
            DropdownMenuItem(value: k, child: Text(_kindName(l, k))),
      ],
      onChanged: !enabled
          ? null
          : (k) {
              if (k == null) return;
              d.kind = k;
              d.kindEdited = true;
              onChanged();
            },
    );
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      mainAxisSize: MainAxisSize.min,
      children: [
        if (horizontal)
          Row(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Expanded(child: keyField),
              const SizedBox(width: 8),
              Expanded(child: labelField),
              const SizedBox(width: 8),
              Expanded(child: kindField),
            ],
          )
        else ...[
          keyField,
          const SizedBox(height: 8),
          labelField,
          const SizedBox(height: 8),
          kindField,
        ],
        if (d.kind == CustomFieldKind.choice) ...[
          const SizedBox(height: 8),
          TextField(
            key: ValueKey('$prefix-options'),
            controller: d.options,
            enabled: enabled,
            minLines: 2,
            maxLines: 6,
            decoration: InputDecoration(
              labelText: l.impNewFieldOptions,
              isDense: true,
              errorText: issue == NewFieldIssue.options
                  ? _issueText(l, issue)
                  : null,
              errorMaxLines: 3,
            ),
            onChanged: (_) {
              d.kindEdited = true;
              onChanged();
            },
          ),
        ],
        if (d.reading)
          Padding(
            padding: const EdgeInsets.only(top: 8),
            child: Text(
              l.impNewFieldReading,
              style: Theme.of(context).textTheme.bodySmall,
            ),
          ),
        if (d.readError != null)
          Padding(
            padding: const EdgeInsets.only(top: 8),
            child: Text(
              l.impNewFieldValuesFailed(d.readError!),
              style: Theme.of(context).textTheme.bodySmall,
            ),
          ),
        if (d.sentDateFormat != null)
          Padding(
            padding: const EdgeInsets.only(top: 8),
            child: Text(
              l.impNewFieldDateFormat(d.sentDateFormat!),
              key: ValueKey('$prefix-date-format'),
              style: Theme.of(context).textTheme.bodySmall,
            ),
          ),
      ],
    );
  }
}

/// Reads the distinct values of the draft's column and proposes its kind from them.
Future<void> _readValues(
  WidgetRef ref,
  _Draft d,
  String fileId,
  String? sheet,
  void Function(VoidCallback) update,
) async {
  if (d.read || d.reading) return;
  update(() => d.reading = true);
  try {
    final values = await ref
        .read(apiProvider)
        .imports
        .importFileColumnValues(id: fileId, sheet: sheet, column: d.column);
    update(() {
      d.reading = false;
      d.read = true;
      d.propose(proposeCustomKind(values.values, truncated: values.truncated));
    });
  } catch (e) {
    update(() {
      d.reading = false;
      d.read = true;
      d.readError = errorMessage(e);
    });
  }
}

/// Creates an additional field for one file column that has no field: the key, label and kind
/// are proposed from its header and values, and can be changed. The definition is handed to
/// [onCreated] at once, which says whether the column was paired; then the dialog pops the result
/// and that answer. It cannot be closed while the definition is being created.
class NewFieldDialog extends ConsumerStatefulWidget {
  const NewFieldDialog({
    super.key,
    required this.index,
    required this.column,
    required this.fileId,
    required this.sheet,
    required this.entity,
    required this.taken,
    required this.lang,
    required this.onCreated,
  });

  final int index;
  final String column;
  final String fileId;
  final String? sheet;

  /// The custom-field entity (`customer`, `product`, ...).
  final String entity;

  /// The keys of the entity's definitions.
  final Set<String> taken;

  /// The language the label is given in.
  final String lang;
  final NewFieldPairing onCreated;

  @override
  ConsumerState<NewFieldDialog> createState() => _NewFieldDialogState();
}

class _NewFieldDialogState extends ConsumerState<NewFieldDialog> {
  late final _Draft _draft = _Draft(
    widget.index,
    widget.column,
    proposeCustomKey(widget.column, widget.taken),
  );
  bool _busy = false;
  bool _tried = false;
  String? _error;

  @override
  void initState() {
    super.initState();
    _readValues(ref, _draft, widget.fileId, widget.sheet, (f) {
      if (mounted) setState(f);
    });
  }

  @override
  void dispose() {
    _draft.dispose();
    super.dispose();
  }

  Future<void> _create() async {
    setState(() => _tried = true);
    if (_draft.issue(widget.taken) != null) return;
    setState(() {
      _busy = true;
      _error = null;
    });
    try {
      final r = await _createDefinition(
        ref,
        _draft,
        widget.entity,
        widget.lang,
      );
      // Handed over also when the dialog is gone, so a created field is never lost.
      final paired = widget.onCreated(r);
      if (!mounted) return;
      Navigator.pop(context, (result: r, paired: paired));
    } catch (e) {
      if (mounted) {
        setState(() {
          _busy = false;
          _error = errorMessage(e);
        });
      }
    }
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final issue = _tried ? _draft.issue(widget.taken) : null;
    // The barrier, Escape and Back: not while the definition is being created.
    return PopScope(
      canPop: !_busy,
      child: AlertDialog(
        title: Text(l.impNewFieldFor(widget.column)),
        content: SizedBox(
          width: 420,
          child: SingleChildScrollView(
            child: Column(
              mainAxisSize: MainAxisSize.min,
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: [
                _DraftFields(
                  draft: _draft,
                  prefix: 'imp-new-field',
                  issue: issue,
                  autofocus: true,
                  enabled: !_busy,
                  onChanged: () => setState(() {}),
                ),
                if (_error != null)
                  Padding(
                    padding: const EdgeInsets.only(top: 12),
                    child: Semantics(
                      liveRegion: true,
                      child: Text(
                        _error!,
                        key: const ValueKey('imp-new-field-error'),
                        style: TextStyle(
                          color: Theme.of(context).colorScheme.error,
                        ),
                      ),
                    ),
                  ),
              ],
            ),
          ),
        ),
        actions: [
          TextButton(
            onPressed: _busy ? null : () => Navigator.pop(context),
            child: Text(l.cancel),
          ),
          FilledButton(
            key: const ValueKey('imp-new-field-create'),
            onPressed: _busy || _draft.reading ? null : _create,
            child: Text(l.impNewFieldCreate),
          ),
        ],
      ),
    );
  }
}

/// Creates additional fields for several file columns that have no field: every such column is
/// listed with its proposal and a checkbox (unchecked). The checked ones are created one after
/// another; each one created is handed to [onCreated] at once, and every row says how it went,
/// also when its column could not be paired. It cannot be closed while fields are being created.
class NewFieldsDialog extends ConsumerStatefulWidget {
  const NewFieldsDialog({
    super.key,
    required this.columns,
    required this.fileId,
    required this.sheet,
    required this.entity,
    required this.taken,
    required this.lang,
    required this.onCreated,
    required this.onRemoved,
  });

  /// The file columns without a field: `(index, header)`.
  final List<(int, String)> columns;
  final String fileId;
  final String? sheet;
  final String entity;
  final Set<String> taken;
  final String lang;
  final NewFieldPairing onCreated;

  /// Told when a field created here is deleted again.
  final void Function(NewFieldResult) onRemoved;

  @override
  ConsumerState<NewFieldsDialog> createState() => _NewFieldsDialogState();
}

class _NewFieldsDialogState extends ConsumerState<NewFieldsDialog> {
  late final List<_Draft> _drafts;
  final Set<int> _checked = {};

  /// Per row: null (not tried), done (created or found) or why it failed.
  final Map<int, _RowOutcome> _outcome = {};
  late final Set<String> _taken = {...widget.taken};

  /// The fields created here, by row: these can be undone.
  final Map<int, NewFieldResult> _created = {};
  bool _busy = false;
  bool _tried = false;

  @override
  void initState() {
    super.initState();
    // The keys are unique among the rows too.
    final proposed = <String>{...widget.taken};
    _drafts = [];
    for (final (i, h) in widget.columns) {
      final k = proposeCustomKey(h, proposed);
      proposed.add(k);
      _drafts.add(_Draft(i, h, k));
    }
  }

  @override
  void dispose() {
    for (final d in _drafts) {
      d.dispose();
    }
    super.dispose();
  }

  /// The keys a checked row must not take: those of the entity and of the other checked rows.
  Set<String> _takenFor(int row) => {
    ..._taken,
    for (final r in _checked)
      if (r != row && !(_outcome[r]?.done ?? false)) _drafts[r].key.text.trim(),
  };

  void _toggle(int row, bool on) {
    setState(() => on ? _checked.add(row) : _checked.remove(row));
    if (on) {
      _readValues(ref, _drafts[row], widget.fileId, widget.sheet, (f) {
        if (mounted) setState(f);
      });
    }
  }

  List<int> get _pending => [
    for (final r in _checked.toList()..sort())
      if (!(_outcome[r]?.done ?? false)) r,
  ];

  Future<void> _create() async {
    setState(() => _tried = true);
    final rows = _pending;
    if (rows.isEmpty ||
        rows.any((r) => _drafts[r].issue(_takenFor(r)) != null)) {
      return;
    }
    setState(() => _busy = true);
    for (final r in rows) {
      final d = _drafts[r];
      try {
        final result = await _createDefinition(
          ref,
          d,
          widget.entity,
          widget.lang,
        );
        _taken.add(result.definition.key);
        // A field that was there before is not ours to delete.
        if (!result.existed) _created[r] = result;
        final paired = widget.onCreated(result);
        final o = _RowOutcome.done(existed: result.existed, paired: paired);
        if (mounted) setState(() => _outcome[r] = o);
      } catch (e) {
        final o = _RowOutcome.failed(errorMessage(e));
        if (mounted) setState(() => _outcome[r] = o);
      }
      if (!mounted) return;
    }
    setState(() => _busy = false);
  }

  /// Deletes the field just created for row [r], so it can be named otherwise or left out.
  Future<void> _undo(int r) async {
    final result = _created[r]!;
    setState(() => _busy = true);
    try {
      await ref
          .read(apiProvider)
          .customFields
          .deleteDefinition(id: result.definition.id);
      // Also when the dialog is gone, so the wizard does not keep a deleted field.
      widget.onRemoved(result);
      if (!mounted) return;
      setState(() {
        _busy = false;
        _created.remove(r);
        _outcome.remove(r);
        _checked.remove(r);
        _taken.remove(result.definition.key);
      });
    } catch (e) {
      if (!mounted) return;
      final was = _outcome[r]!;
      setState(() {
        _busy = false;
        _outcome[r] = _RowOutcome.done(
          existed: false,
          paired: was.paired,
          undoError: errorMessage(e),
        );
      });
    }
  }

  Widget _row(BuildContext context, int r) {
    final l = context.l10n;
    final theme = Theme.of(context);
    final d = _drafts[r];
    final on = _checked.contains(r);
    final outcome = _outcome[r];
    final done = outcome?.done ?? false;
    return Padding(
      key: ValueKey('imp-new-fields-row-$r'),
      padding: const EdgeInsets.only(bottom: 8),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          CheckboxListTile(
            key: ValueKey('imp-new-fields-check-$r'),
            value: on,
            dense: true,
            contentPadding: EdgeInsets.zero,
            controlAffinity: ListTileControlAffinity.leading,
            // The checkbox is labelled with the column it is for.
            title: Text(d.column, overflow: TextOverflow.ellipsis),
            subtitle: outcome == null
                ? null
                : Text(
                    switch (outcome) {
                      _RowOutcome(undoError: final e?) =>
                        l.impNewFieldsRowFailed(e),
                      _RowOutcome(error: final e?) => l.impNewFieldsRowFailed(
                        e,
                      ),
                      _RowOutcome(paired: false) => l.impNewFieldsRowNotPaired,
                      _RowOutcome(existed: true) => l.impNewFieldsRowExisted,
                      _ => l.impNewFieldsRowCreated,
                    },
                    key: ValueKey('imp-new-fields-outcome-$r'),
                    style: TextStyle(
                      color: outcome.paired
                          ? theme.colorScheme.primary
                          : theme.colorScheme.error,
                    ),
                  ),
            onChanged: _busy || done ? null : (v) => _toggle(r, v ?? false),
          ),
          if (_created.containsKey(r))
            Align(
              alignment: AlignmentDirectional.centerStart,
              child: TextButton(
                key: ValueKey('imp-new-fields-undo-$r'),
                onPressed: _busy ? null : () => _undo(r),
                child: Text(l.impNewFieldsUndo),
              ),
            ),
          Padding(
            padding: const EdgeInsetsDirectional.only(start: 40),
            child: _DraftFields(
              draft: d,
              prefix: 'imp-new-fields-$r',
              horizontal: true,
              enabled: !_busy && !done,
              issue: _tried && on && !done ? d.issue(_takenFor(r)) : null,
              onChanged: () => setState(() {}),
            ),
          ),
        ],
      ),
    );
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final theme = Theme.of(context);
    final created = _outcome.values.where((o) => o.done).length;
    final failed = _outcome.length - created;
    final reading = _pending.any((r) => _drafts[r].reading);
    // The barrier, Escape and Back: not while fields are being created.
    return PopScope(
      canPop: !_busy,
      child: AlertDialog(
        title: Text(l.impNewFieldsTitle),
        content: SizedBox(
          width: 640,
          height: 520,
          child: widget.columns.isEmpty
              ? Text(l.impNewFieldsNone)
              : Column(
                  crossAxisAlignment: CrossAxisAlignment.stretch,
                  children: [
                    Text(l.impNewFieldsHelp, style: theme.textTheme.bodySmall),
                    const SizedBox(height: 8),
                    Expanded(
                      child: SingleChildScrollView(
                        child: Column(
                          crossAxisAlignment: CrossAxisAlignment.stretch,
                          children: [
                            for (var r = 0; r < _drafts.length; r++)
                              _row(context, r),
                          ],
                        ),
                      ),
                    ),
                    if (_outcome.isNotEmpty)
                      Semantics(
                        liveRegion: true,
                        child: Text(
                          l.impNewFieldsDone(created, failed),
                          key: const ValueKey('imp-new-fields-done'),
                        ),
                      ),
                  ],
                ),
        ),
        actions: [
          TextButton(
            key: const ValueKey('imp-new-fields-close'),
            onPressed: _busy ? null : () => Navigator.pop(context),
            child: Text(l.close),
          ),
          FilledButton(
            key: const ValueKey('imp-new-fields-create'),
            onPressed: _busy || reading || _pending.isEmpty ? null : _create,
            child: Text(l.impNewFieldsCreateChecked),
          ),
        ],
      ),
    );
  }
}

/// How the creation of a row of [NewFieldsDialog] went: done (created, or found as made by an
/// earlier attempt: [existed]), and [paired] when its column was paired; or the [error].
class _RowOutcome {
  const _RowOutcome.done({
    required this.existed,
    required this.paired,
    this.undoError,
  }) : error = null;
  const _RowOutcome.failed(String this.error)
    : existed = false,
      paired = false,
      undoError = null;

  final bool existed;
  final bool paired;
  final String? error;

  /// Why the created field could not be deleted again.
  final String? undoError;

  bool get done => error == null;
}

/// A button that opens a dialog and gets the focus back once it is closed, also when it was
/// pressed with a pointer (a dialog gives the focus back only to what had it before).
class FocusReturningButton extends StatefulWidget {
  const FocusReturningButton({
    super.key,
    required this.onPressed,
    required this.icon,
    required this.label,
    this.outlined = false,
  });

  final Future<void> Function() onPressed;
  final Widget icon;
  final Widget label;
  final bool outlined;

  @override
  State<FocusReturningButton> createState() => _FocusReturningButtonState();
}

class _FocusReturningButtonState extends State<FocusReturningButton> {
  final _focus = FocusNode();

  @override
  void dispose() {
    _focus.dispose();
    super.dispose();
  }

  Future<void> _press() async {
    await widget.onPressed();
    if (mounted && _focus.canRequestFocus) _focus.requestFocus();
  }

  @override
  Widget build(BuildContext context) => widget.outlined
      ? OutlinedButton.icon(
          focusNode: _focus,
          onPressed: _press,
          icon: widget.icon,
          label: widget.label,
        )
      : TextButton.icon(
          focusNode: _focus,
          onPressed: _press,
          icon: widget.icon,
          label: widget.label,
        );
}
