import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../../app/api.dart';
import '../../../l10n/l10n.dart';
import '../../../shared/app_icons.dart';
import 'imports_api.dart';
import 'job_widgets.dart' show entityLabel;
import 'missing_zones.dart' show ColumnRef, importColumnValuesProvider;
import 'transform_logic.dart';

/// The answer of [ChangeDialog]: the new change of the column, null for "leave the values". A
/// cancelled dialog returns no [ChangeResult] at all.
class ChangeResult {
  const ChangeResult(this.change);
  final ColumnChange? change;
}

/// What the dialog does with the values of a column.
enum ChangeKind { none, translate, date, lookup }

/// A short text of a change for the row of its column (`Translate (4)`), or null for none.
String? changeSummary(AppLocalizations l, ColumnChange? c) {
  if (c == null) return null;
  final t = c.translate;
  if (t != null) return l.impChangeTranslate(t.values.length);
  final d = c.dateFormat;
  if (d != null) return l.impChangeDate(d);
  return l.impChangeLookup(entityLabel(l, c.lookup!.entity));
}

/// The words of a problem with a date pattern.
String datePatternIssueText(AppLocalizations l, DatePatternException e) =>
    switch (e.issue) {
      DatePatternIssue.empty => l.impDateErrEmpty,
      DatePatternIssue.tooLong => l.impDateErrTooLong(maxDateFormat),
      DatePatternIssue.unknownToken => l.impDateErrToken(e.token),
      DatePatternIssue.parts => l.impDateErrParts,
      DatePatternIssue.adjacent => l.impDateErrAdjacent,
    };

String _translateIssueText(AppLocalizations l, TranslateIssue i) => switch (i) {
  TranslateIssue.noEntries => l.impTrNoEntries,
  TranslateIssue.tooMany => l.impTrTooMany(maxTranslateEntries),
  TranslateIssue.fromTooLong => l.impTrFromLong(maxTranslateFrom),
  TranslateIssue.toTooLong => l.impTrToLong(maxTranslateTo),
  TranslateIssue.duplicate => l.impTrDuplicate,
};

class _Row {
  _Row(String from, String to, {this.active = false})
    : from = TextEditingController(text: from),
      to = TextEditingController(text: to);
  bool active;
  final TextEditingController from;
  final TextEditingController to;
  void dispose() {
    from.dispose();
    to.dispose();
  }
}

const _otherPattern = '';

/// Asks what a mapped file column does to its cells: nothing, translate values, read dates
/// written in another format, or look up the record another system gave an id to (ADR 0119).
class ChangeDialog extends ConsumerStatefulWidget {
  const ChangeDialog({
    super.key,
    required this.column,
    required this.fileId,
    required this.sheet,
    required this.initial,
    this.fieldKind,
    this.spreadsheetSamples,
  });

  /// The file column.
  final String column;
  final String fileId;
  final String? sheet;
  final ColumnChange? initial;

  /// The kind of the entity field the column feeds; a date field suggests a date format.
  final ColumnKind? fieldKind;
  final List<(String, bool)>? spreadsheetSamples;

  @override
  ConsumerState<ChangeDialog> createState() => _ChangeDialogState();
}

class _ChangeDialogState extends ConsumerState<ChangeDialog> {
  late ChangeKind _kind;
  final List<_Row> _rows = [];
  Otherwise _otherwise = Otherwise.keep;
  // How many rows of the file hold each loaded value, by value.
  final Map<String, int> _counts = {};
  String? _loadNote;
  bool _loadFailed = false;
  bool _loading = false;

  String _common = commonDatePatterns.first;
  final _custom = TextEditingController();
  bool _time = false;

  String? _entity;
  final _source = TextEditingController();
  final _sourceFocus = FocusNode();
  // The source the dialog filled in itself, and the entity whose sources were last applied.
  String? _suggestedSource;
  String? _sourcesAppliedFor;

  bool _suggested = false;

  @override
  void initState() {
    super.initState();
    final c = widget.initial;
    _kind = ChangeKind.none;
    if (c?.translate case final t?) {
      _kind = ChangeKind.translate;
      for (final e in t.values) {
        _rows.add(_Row(e.from, e.to, active: true));
      }
      _otherwise = t.otherwise ?? Otherwise.keep;
    } else if (c?.dateFormat case final d?) {
      _kind = ChangeKind.date;
      _time = d.endsWith(timeToken);
      final base = dateBase(d);
      if (commonDatePatterns.contains(base)) {
        _common = base;
      } else {
        _common = _otherPattern;
        _custom.text = base;
      }
    } else if (c?.lookup case final l?) {
      _kind = ChangeKind.lookup;
      _entity = l.entity;
      _source.text = l.source;
    } else if (widget.fieldKind == ColumnKind.date) {
      _kind = ChangeKind.date;
      _suggested = true;
    }
  }

  @override
  void dispose() {
    for (final r in _rows) {
      r.dispose();
    }
    _custom.dispose();
    _source.dispose();
    _sourceFocus.dispose();
    super.dispose();
  }

  ColumnRef get _ref => (
    fileId: widget.fileId,
    sheet: widget.sheet,
    column: widget.column,
    label: null,
  );

  List<TranslateEntry> get _entries => [
    for (final r in _rows)
      if (r.active) TranslateEntry(from: r.from.text.trim(), to: r.to.text),
  ];

  String get _datePattern => withTime(
    _common == _otherPattern
        ? (_time ? _custom.text.trimLeft() : _custom.text.trim())
        : _common,
    _time,
  );

  DatePatternException? get _dateError {
    try {
      DatePattern.parse(_datePattern);
      return null;
    } on DatePatternException catch (e) {
      return e;
    }
  }

  /// The lookup entities offered: those that keep external references, and the one already
  /// chosen.
  List<String> _entityKeys() {
    final list = ref.watch(lookupEntitiesProvider).value ?? const [];
    return [
      for (final e in list)
        if (e.externalRefs ?? false) e.key,
      if (_entity != null && !list.any((e) => e.key == _entity)) _entity!,
    ];
  }

  bool get _ok => switch (_kind) {
    ChangeKind.none => true,
    ChangeKind.translate => translateOk(_entries),
    ChangeKind.date => _dateError == null,
    ChangeKind.lookup => _entity != null && lookupOk(_entity!, _source.text),
  };

  ColumnChange? get _result => switch (_kind) {
    ChangeKind.none => null,
    ChangeKind.translate => ColumnChange.translate(
      Translate(values: _entries, otherwise: _otherwise),
    ),
    ChangeKind.date => ColumnChange.date(_datePattern),
    ChangeKind.lookup => ColumnChange.lookup(
      cleanLookup(_entity!, _source.text),
    ),
  };

  Future<void> _load() async {
    setState(() {
      _loading = true;
      _loadNote = null;
      _loadFailed = false;
    });
    try {
      final answer = await ref.read(importColumnValuesProvider(_ref).future);
      if (!mounted) return;
      final have = {for (final r in _rows) foldValue(r.from.text)};
      var added = 0;
      setState(() {
        _counts.clear();
        for (final v in answer.values) {
          final text = v.value.trim();
          _counts.update(
            foldValue(text),
            (n) => n + v.rows,
            ifAbsent: () => v.rows,
          );
          if (text.isEmpty || !have.add(foldValue(text))) continue;
          _rows.add(_Row(text, ''));

          added++;
        }
        _loading = false;
        _loadNote = context.l10n.impTrLoaded(added);
        if (answer.truncated) {
          _loadNote = '$_loadNote ${context.l10n.impTrTruncated}';
        }
      });
    } catch (e) {
      if (!mounted) return;
      setState(() {
        _loading = false;
        _loadFailed = true;
        _loadNote = errorMessage(e);
      });
    }
  }

  String _kindLabel(AppLocalizations l, ChangeKind k) => switch (k) {
    ChangeKind.none => l.impChangeNone,
    ChangeKind.translate => l.impChangeKindTranslate,
    ChangeKind.date => l.impChangeKindDate,
    ChangeKind.lookup => l.impChangeKindLookup,
  };

  /// How many rows of the file hold the value of translation row [i], when it was loaded.
  String? _rowHelp(AppLocalizations l, int i) {
    final n = _counts[foldValue(_rows[i].from.text)];
    return n == null ? null : l.impTrRowCount(n);
  }

  Widget _translate(AppLocalizations l) {
    final rowIssues = translateRowIssues(_entries);
    final listIssue = _rows.isEmpty ? null : translateListIssue(_entries);
    // The issues are of the cleaned entries; map them back to the rows that survive cleaning.
    final byRow = <int, TranslateIssue>{};
    var k = 0;
    for (var i = 0; i < _rows.length; i++) {
      if (!_rows[i].active) continue;
      final issue = k < rowIssues.length ? rowIssues[k] : null;
      if (issue != null) byRow[i] = issue;
      k++;
    }
    final theme = Theme.of(context);
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Text(
          l.impTrCompareHelp,
          style: theme.textTheme.bodySmall?.copyWith(
            color: theme.colorScheme.onSurfaceVariant,
          ),
        ),
        const SizedBox(height: 8),
        for (var i = 0; i < _rows.length; i++)
          Padding(
            padding: const EdgeInsets.symmetric(vertical: 4),
            child: Row(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Expanded(
                  child: TextField(
                    key: ValueKey('imp-chg-tr-from-$i'),
                    controller: _rows[i].from,
                    decoration: InputDecoration(
                      labelText: l.impTrFrom,
                      isDense: true,
                      helperText: _rowHelp(l, i),
                      errorText: byRow[i] == null
                          ? null
                          : _translateIssueText(l, byRow[i]!),
                      errorMaxLines: 3,
                    ),
                    onChanged: (_) => setState(() {
                      _rows[i].active = true;
                    }),
                  ),
                ),
                const Padding(
                  padding: EdgeInsets.fromLTRB(6, 10, 6, 0),
                  child: ExcludeSemantics(child: Text('→')),
                ),
                Expanded(
                  child: TextField(
                    key: ValueKey('imp-chg-tr-to-$i'),
                    controller: _rows[i].to,
                    decoration: InputDecoration(
                      labelText: l.impTrTo,
                      isDense: true,
                    ),
                    onChanged: (_) => setState(() {
                      _rows[i].active = true;
                    }),
                  ),
                ),
                IconButton(
                  key: ValueKey('imp-chg-tr-remove-$i'),
                  tooltip: l.impTrRemove(i + 1),
                  icon: const Icon(AppIcons.delete),
                  onPressed: () => setState(() => _rows.removeAt(i).dispose()),
                ),
              ],
            ),
          ),
        if (listIssue != null)
          Padding(
            padding: const EdgeInsets.only(top: 4),
            child: Text(
              _translateIssueText(l, listIssue),
              key: const ValueKey('imp-chg-tr-list-issue'),
              style: TextStyle(color: theme.colorScheme.error),
            ),
          ),
        const SizedBox(height: 4),
        Wrap(
          spacing: 8,
          runSpacing: 4,
          children: [
            OutlinedButton.icon(
              key: const ValueKey('imp-chg-tr-add'),
              onPressed: () => setState(() => _rows.add(_Row('', ''))),
              icon: const Icon(AppIcons.add),
              label: Text(l.impTrAdd),
            ),
            OutlinedButton.icon(
              key: const ValueKey('imp-chg-tr-load'),
              onPressed: _loading ? null : _load,
              icon: const Icon(AppIcons.fileUpload),
              label: Text(l.impTrLoad),
            ),
          ],
        ),
        if (_loading) const LinearProgressIndicator(),
        if (_loadNote != null)
          Padding(
            padding: const EdgeInsets.only(top: 4),
            child: Semantics(
              liveRegion: true,
              child: Text(
                _loadNote!,
                key: const ValueKey('imp-chg-tr-note'),
                style: _loadFailed
                    ? TextStyle(color: theme.colorScheme.error)
                    : theme.textTheme.bodySmall,
              ),
            ),
          ),
        const SizedBox(height: 12),
        DropdownButtonFormField<Otherwise>(
          key: ValueKey('imp-chg-otherwise-${_otherwise.json}'),
          isExpanded: true,
          initialValue: _otherwise,
          decoration: InputDecoration(
            labelText: l.impTrOtherwise,
            helperText: l.impTrOtherwiseHelp,
            helperMaxLines: 3,
          ),
          items: [
            DropdownMenuItem(value: Otherwise.keep, child: Text(l.impTrKeep)),
            DropdownMenuItem(
              value: Otherwise.empty,
              child: Text(l.impTrMakeEmpty),
            ),
            DropdownMenuItem(
              value: Otherwise.error,
              child: Text(l.impTrReportError),
            ),
          ],
          onChanged: (v) => setState(() => _otherwise = v ?? _otherwise),
        ),
      ],
    );
  }

  Widget _date(AppLocalizations l) {
    final theme = Theme.of(context);
    final error = _dateError;
    final pattern = DatePattern.tryParse(_datePattern);
    final samples =
        (widget.spreadsheetSamples ??
                [
                  for (final v
                      in ref
                              .watch(importColumnValuesProvider(_ref))
                              .value
                              ?.values ??
                          const <ColumnValue>[])
                    (v.value, false),
                ])
            .where((v) => v.$1.trim().isNotEmpty)
            .toSet()
            .take(5)
            .toList();
    final muted = theme.textTheme.bodySmall?.copyWith(
      color: theme.colorScheme.onSurfaceVariant,
    );
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        if (_suggested)
          Padding(
            padding: const EdgeInsets.only(bottom: 8),
            child: Text(
              l.impChangeSuggestDate,
              key: const ValueKey('imp-chg-date-suggest'),
              style: muted,
            ),
          ),
        Text(l.impDateHelp, style: muted),
        const SizedBox(height: 8),
        DropdownButtonFormField<String>(
          key: ValueKey('imp-chg-date-pattern-$_common'),
          isExpanded: true,
          initialValue: _common,
          decoration: InputDecoration(labelText: l.impDatePattern),
          items: [
            for (final p in commonDatePatterns)
              DropdownMenuItem(value: p, child: Text(p)),
            DropdownMenuItem(value: _otherPattern, child: Text(l.impDateOther)),
          ],
          onChanged: (v) => setState(() => _common = v ?? _common),
        ),
        if (_common == _otherPattern) ...[
          const SizedBox(height: 8),
          TextField(
            key: const ValueKey('imp-chg-date-custom'),
            controller: _custom,
            decoration: InputDecoration(
              labelText: l.impDateCustom,
              helperText: l.impDateCustomHelp,
              errorText: error == null ? null : datePatternIssueText(l, error),
              errorMaxLines: 3,
            ),
            onChanged: (_) => setState(() {}),
          ),
        ],
        SwitchListTile(
          key: const ValueKey('imp-chg-date-time'),
          contentPadding: EdgeInsets.zero,
          title: Text(l.impDateTime),
          subtitle: Text(l.impDateTimeHelp),
          value: _time,
          onChanged: (v) => setState(() => _time = v),
        ),
        Text(l.impDatePreview, style: theme.textTheme.titleSmall),
        if (pattern == null || samples.isEmpty)
          Text(
            pattern == null ? '—' : l.impDateNoSamples,
            key: const ValueKey('imp-chg-date-nosamples'),
            style: muted,
          )
        else
          for (var i = 0; i < samples.length; i++)
            Padding(
              key: ValueKey('imp-chg-date-sample-$i'),
              padding: const EdgeInsets.symmetric(vertical: 2),
              child: Text.rich(
                TextSpan(
                  children: [
                    TextSpan(text: samples[i].$1),
                    const TextSpan(text: '  →  '),
                    if ((samples[i].$2
                            ? samples[i].$1
                            : pattern.apply(samples[i].$1))
                        case final iso?)
                      TextSpan(text: iso)
                    else
                      TextSpan(
                        text: l.impDateNotRecognised,
                        style: TextStyle(color: theme.colorScheme.error),
                      ),
                  ],
                ),
              ),
            ),
      ],
    );
  }

  Widget _lookup(AppLocalizations l) {
    final theme = Theme.of(context);
    final keys = _entityKeys();
    if (keys.isEmpty) {
      // Not knowing the entities yet, or failing to, is not "there are none".
      final entities = ref.watch(lookupEntitiesProvider);
      if (entities.isLoading) {
        return const Center(
          child: CircularProgressIndicator(key: ValueKey('imp-chg-lk-loading')),
        );
      }
      if (entities.hasError) {
        return Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text(
              errorMessage(entities.error!),
              key: const ValueKey('imp-chg-lk-error'),
              style: TextStyle(color: theme.colorScheme.error),
            ),
            TextButton(
              key: const ValueKey('imp-chg-lk-retry'),
              onPressed: () => ref.invalidate(lookupEntitiesProvider),
              child: Text(l.retry),
            ),
          ],
        );
      }
      return Text(l.impLkNoEntities, key: const ValueKey('imp-chg-lk-none'));
    }
    final entity = keys.contains(_entity) ? _entity : keys.first;
    // The shown choice is the one that is saved.
    _entity = entity;
    final tooLong = _source.text.trim().runes.length > maxLookupName;
    final answer = ref.watch(externalSourcesProvider(entity!));
    final sources = answer.value;
    final names = [
      for (final s in sources ?? const <ExternalSource>[]) s.source,
    ];
    if (sources != null && _sourcesAppliedFor != entity) {
      // Once per entity: the one source in use is filled in, unless something was typed.
      WidgetsBinding.instance.addPostFrameCallback((_) {
        if (!mounted || _entity != entity || _sourcesAppliedFor == entity) {
          return;
        }
        setState(() {
          _sourcesAppliedFor = entity;
          final next = suggestSource(_source.text, _suggestedSource, names);
          if (next != null) {
            _source.text = next;
            _suggestedSource = next.isEmpty ? null : next;
          }
        });
      });
    }
    final muted = theme.textTheme.bodySmall?.copyWith(
      color: theme.colorScheme.onSurfaceVariant,
    );
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Text(l.impLkHelp, style: muted),
        const SizedBox(height: 8),
        DropdownButtonFormField<String>(
          key: const ValueKey('imp-chg-lk-entity'),
          isExpanded: true,
          initialValue: entity,
          decoration: InputDecoration(labelText: l.impLkEntity),
          items: [
            for (final k in keys)
              DropdownMenuItem(value: k, child: Text(entityLabel(l, k))),
          ],
          onChanged: (v) => setState(() {
            if (_suggestedSource != null) _source.clear();
            _suggestedSource = null;
            _sourcesAppliedFor = null;
            _entity = v;
          }),
        ),
        const SizedBox(height: 8),
        Autocomplete<String>(
          textEditingController: _source,
          focusNode: _sourceFocus,
          optionsBuilder: (value) => matchingSources(value.text, names),
          onSelected: (_) => setState(() => _suggestedSource = null),
          fieldViewBuilder: (context, controller, focusNode, onSubmitted) =>
              TextField(
                key: const ValueKey('imp-chg-lk-source'),
                controller: controller,
                focusNode: focusNode,
                decoration: InputDecoration(
                  labelText: l.impLkSource,
                  helperText: l.impLkSourceHelp,
                  helperMaxLines: 3,
                  errorText: tooLong ? l.impLkNamesLong(maxLookupName) : null,
                ),
                onChanged: (_) => setState(() => _suggestedSource = null),
                onSubmitted: (_) => onSubmitted(),
              ),
        ),
        if (answer.hasError && sources == null)
          Padding(
            padding: const EdgeInsets.only(top: 4),
            child: Text(
              errorMessage(answer.error!),
              key: const ValueKey('imp-chg-lk-sources-error'),
              style: muted,
            ),
          )
        else if (sources != null)
          Padding(
            padding: const EdgeInsets.only(top: 4),
            child: Semantics(
              liveRegion: true,
              child: sources.isEmpty
                  ? Text(
                      l.impLkNoSources,
                      key: const ValueKey('imp-chg-lk-nosources'),
                      style: muted,
                    )
                  : Text(
                      l.impLkSourcesInUse(
                        [for (final s in sources) '${s.source} (${s.count})']
                            .join(', '),
                      ),
                      key: const ValueKey('imp-chg-lk-sources'),
                      style: muted,
                    ),
            ),
          ),
      ],
    );
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    return AlertDialog(
      title: Text(l.impChangeTitle(widget.column)),
      content: SizedBox(
        width: 560,
        child: SingleChildScrollView(
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            mainAxisSize: MainAxisSize.min,
            children: [
              DropdownButtonFormField<ChangeKind>(
                key: ValueKey('imp-chg-kind-${_kind.name}'),
                isExpanded: true,
                initialValue: _kind,
                decoration: InputDecoration(labelText: l.impChangeKind),
                items: [
                  for (final k in ChangeKind.values)
                    DropdownMenuItem(value: k, child: Text(_kindLabel(l, k))),
                ],
                onChanged: (v) => setState(() {
                  _kind = v ?? _kind;
                  if (_kind != ChangeKind.date) _suggested = false;
                  if (_kind == ChangeKind.translate && _rows.isEmpty) {
                    _rows.add(_Row('', ''));
                  }
                }),
              ),
              const SizedBox(height: 12),
              switch (_kind) {
                ChangeKind.none => const SizedBox.shrink(),
                ChangeKind.translate => _translate(l),
                ChangeKind.date => _date(l),
                ChangeKind.lookup => _lookup(l),
              },
            ],
          ),
        ),
      ),
      actions: [
        TextButton(
          onPressed: () => Navigator.pop(context),
          child: Text(l.cancel),
        ),
        FilledButton(
          key: const ValueKey('imp-chg-ok'),
          onPressed: _ok
              ? () => Navigator.pop(context, ChangeResult(_result))
              : null,
          child: Text(l.save),
        ),
      ],
    );
  }
}
