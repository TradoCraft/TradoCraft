import '../api/generated/export.dart'
    show CustomFieldDefinition, CustomFieldEntity, CustomFieldKind;

/// Pure rules of the additional fields (ADR 0118), kept apart from the widgets so they can be
/// tested alone. A value is edited as text (a draft): what is stored, as text, with `true` and
/// `false` for a Yes/No; an empty draft means no value.

/// The text in [lang], else English, else the first one by language code, else [fallback]. A
/// blank label counts as missing.
String pickLabel(Map<String, String>? labels, String lang, String fallback) {
  String? get(String code) {
    final t = labels?[code]?.trim();
    return t == null || t.isEmpty ? null : t;
  }

  final first = [
    for (final code in (labels?.keys.toList() ?? <String>[])..sort()) get(code),
  ].nonNulls.firstOrNull;
  return get(lang) ?? get('en') ?? first ?? fallback;
}

/// The label of [def] for a person reading in [lang]; the key when it has none.
String fieldLabel(CustomFieldDefinition def, String lang) =>
    pickLabel(def.labels, lang, def.key);

/// The permission that lets a person change the custom values of a record of [entity].
String writePermission(CustomFieldEntity entity) => switch (entity) {
  CustomFieldEntity.customer => 'customers.write',
  CustomFieldEntity.contact => 'contacts.write',
  CustomFieldEntity.supplier => 'purchasing.write',
  CustomFieldEntity.product => 'products.write',
  CustomFieldEntity.$unknown => '',
};

/// What a stored value is as an editable text: empty when there is none.
String draftOf(Object? value) => switch (value) {
  null => '',
  String s => s,
  _ => value.toString(),
};

/// The values of a loaded record by key, as the text of each.
Map<String, String> draftsOf(Object? values) => values is Map
    ? {for (final e in values.entries) '${e.key}': draftOf(e.value)}
    : <String, String>{};

/// What is wrong with a draft; the server checks the same.
enum DraftProblem { number, tooLong, date, boolean }

/// The longest text a text field takes.
const maxTextLength = 2000;

/// Whether [s] is a decimal as the server reads one: digits with an optional sign and one
/// optional `.` or `,` separator.
bool isDecimal(String s) =>
    RegExp(r'^[+-]?(\d+([.,]\d*)?|[.,]\d+)$').hasMatch(s.trim());

/// Whether [s] is a calendar date `YYYY-MM-DD`.
bool isIsoDate(String s) {
  final m = RegExp(r'^(\d{4})-(\d{2})-(\d{2})$').firstMatch(s.trim());
  if (m == null) return false;
  final y = int.parse(m.group(1)!);
  final mo = int.parse(m.group(2)!);
  final d = int.parse(m.group(3)!);
  final date = DateTime(y, mo, d);
  return date.year == y && date.month == mo && date.day == d;
}

/// The problem with [draft] for [kind], or null.
DraftProblem? draftProblem(CustomFieldKind kind, String draft) {
  final t = draft.trim();
  if (t.isEmpty) return null;
  return switch (kind) {
    CustomFieldKind.number => isDecimal(t) ? null : DraftProblem.number,
    CustomFieldKind.boolean =>
      t == 'true' || t == 'false' ? null : DraftProblem.boolean,
    CustomFieldKind.date => isIsoDate(t) ? null : DraftProblem.date,
    CustomFieldKind.text =>
      t.runes.length > maxTextLength ? DraftProblem.tooLong : null,
    _ => null,
  };
}

/// The JSON the values endpoint takes for a valid [draft]: null clears, a Yes/No is a boolean,
/// the rest is the trimmed text.
Object? valueOfDraft(CustomFieldKind kind, String draft) {
  final t = draft.trim();
  if (t.isEmpty) return null;
  return kind == CustomFieldKind.boolean ? t == 'true' : t;
}

/// The keys to send and the keys that cannot be sent.
typedef ChangedValues = ({
  Map<String, Object?> changes,
  Map<String, DraftProblem> problems,
});

/// The keys of the active definitions whose text differs from what was loaded; the other keys
/// stay out of the request, so a save never touches what the person did not change.
ChangedValues changedValues(
  List<CustomFieldDefinition> defs,
  Map<String, String> baseline,
  Map<String, String> drafts,
) {
  final changes = <String, Object?>{};
  final problems = <String, DraftProblem>{};
  for (final d in defs.where((d) => d.active)) {
    final now = (drafts[d.key] ?? '').trim();
    final was = (baseline[d.key] ?? '').trim();
    if (now == was) continue;
    final problem = draftProblem(d.kind, now);
    if (problem != null) {
      problems[d.key] = problem;
    } else {
      changes[d.key] = valueOfDraft(d.kind, now);
    }
  }
  return (changes: changes, problems: problems);
}

/// Whether anything is worth showing: an active definition, or a stored value of a retired one.
bool showsAnything(
  List<CustomFieldDefinition> defs,
  Map<String, String> baseline,
) => defs.any((d) => d.active || (baseline[d.key] ?? '').isNotEmpty);

/// The definitions to show: the active ones, and retired ones that hold a value.
List<CustomFieldDefinition> visibleDefinitions(
  List<CustomFieldDefinition> defs,
  Map<String, String> baseline,
) => [
  for (final d in defs)
    if (d.active || (baseline[d.key] ?? '').isNotEmpty) d,
];
