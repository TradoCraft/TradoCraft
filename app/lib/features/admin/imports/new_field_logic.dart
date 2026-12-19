import '../../../app/api.dart';
import 'mapping_logic.dart' show parseIsoDate;
import 'transform_logic.dart';

/// Pure rules of creating an additional field (ADR 0118) from a file column that has no field:
/// the key, the label and the kind proposed for it. Kept apart so they can be tested alone; the
/// server decides (see `crates/core/src/custom_fields.rs`).

/// The longest key the server takes.
const maxCustomKey = 64;

/// The longest label the server takes.
const maxCustomLabel = 200;

/// The most options of a choice the server takes.
const maxCustomOptions = 200;

/// A choice is proposed for at most this many distinct values.
const maxProposedChoices = 20;

/// The shape of a key: a lowercase letter, then lowercase letters, digits and `_`.
final customKeyShape = RegExp(r'^[a-z][a-z0-9_]*$');

/// Whether the server takes [key] as the key of a definition.
bool customKeyOk(String key) =>
    key.length <= maxCustomKey && customKeyShape.hasMatch(key);

/// What Salesforce appends to the names of its custom fields and relations (`Colour__c`).
final _sourceSuffix = RegExp(r'__(c|pc|r|pr)$', caseSensitive: false);

/// [header] as a name to propose from: without surrounding space and [_sourceSuffix].
String _nameOf(String header) {
  final text = header.trim();
  final bare = text.replaceFirst(_sourceSuffix, '');
  return bare.isEmpty ? text : bare;
}

/// The key proposed for the file column [header]: without a Salesforce suffix, lowercase, every run of other characters than
/// `a-z` and `0-9` made one `_`, `_` trimmed, `f_` in front when it does not start with a letter,
/// at most [maxCustomKey] characters; then made unique against [taken] (the keys of the entity's
/// definitions, inactive ones included) by appending `_2`, `_3`, ...
String proposeCustomKey(String header, Iterable<String> taken) {
  var base = _nameOf(header)
      .toLowerCase()
      .replaceAll(RegExp(r'[^a-z0-9]+'), '_')
      .replaceAll(RegExp(r'^_+|_+$'), '');
  if (base.isEmpty) base = 'field';
  if (!RegExp(r'^[a-z]').hasMatch(base)) base = 'f_$base';
  String cut(String s, int max) => (s.length <= max ? s : s.substring(0, max))
      .replaceAll(RegExp(r'_+$'), '');
  base = cut(base, maxCustomKey);
  final used = taken.toSet();
  if (!used.contains(base)) return base;
  for (var n = 2; ; n++) {
    final suffix = '_$n';
    final key = '${cut(base, maxCustomKey - suffix.length)}$suffix';
    if (!used.contains(key)) return key;
  }
}

/// The label proposed for the file column [header]: without a Salesforce suffix, its words separated by spaces (`_`, `-`, `.`
/// and spaces separate them), a header in capitals in lowercase, and the first letter a capital.
/// Other parts stay as they are (`item_title_de__x` gives `Item title de x`).
String proposeCustomLabel(String header) {
  final words = [
    for (final w in _nameOf(header).split(RegExp(r'[\s_.\-]+')))
      if (w.isNotEmpty) w,
  ];
  var text = words.isEmpty ? header.trim() : words.join(' ');
  if (text.isEmpty) return text;
  final shouting = text.toUpperCase() == text && text.toLowerCase() != text;
  if (shouting) text = text.toLowerCase();
  text = text[0].toUpperCase() + text.substring(1);
  return text.length <= maxCustomLabel
      ? text
      : text.substring(0, maxCustomLabel).trimRight();
}

/// What the values of a column suggest an additional field to be.
class ProposedKind {
  const ProposedKind(this.kind, {this.options = const [], this.dateFormat});

  final CustomFieldKind kind;

  /// The values of a choice, in the order they first appear.
  final List<String> options;

  /// The date pattern (ADR 0119) the column's dates are written in, when they are not
  /// `YYYY-MM-DD`: set as the column's change so the import reads them.
  final String? dateFormat;

  @override
  bool operator ==(Object other) =>
      other is ProposedKind &&
      other.kind == kind &&
      other.dateFormat == dateFormat &&
      other.options.join('\u0000') == options.join('\u0000');

  @override
  int get hashCode => Object.hash(kind, dateFormat, options.join('\u0000'));

  @override
  String toString() => 'ProposedKind($kind, $options, $dateFormat)';
}

const _yesNo = {'true', 'false', 'yes', 'no', '1', '0'};

/// A number as the server reads it: digits with at most one `.` or `,` as decimal mark, an
/// optional sign, no thousands separator.
final _number = RegExp(r'^[+-]?(\d+([.,]\d+)?|[.,]\d+)$');

/// The kind proposed for a column with the distinct non-empty [values] (with the rows of each);
/// [truncated] when there were more than the list holds. In this order:
/// - every value is yes/no-like (`true`, `false`, `yes`, `no`, `1`, `0`, any case): boolean;
/// - every value is a `YYYY-MM-DD` date: date;
/// - every value is a number: number;
/// - every value is a date of one of the common patterns: date, with that pattern;
/// - at most [maxProposedChoices] distinct values, fewer than the rows (values repeat), none of
///   several lines: choice;
/// - else text (also for a column without values).
ProposedKind proposeCustomKind(
  List<ColumnValue> values, {
  bool truncated = false,
}) {
  final texts = [
    for (final v in values)
      if (v.value.trim().isNotEmpty) v.value.trim(),
  ];
  if (texts.isEmpty) return const ProposedKind(CustomFieldKind.text);
  if (texts.every((t) => _yesNo.contains(t.toLowerCase()))) {
    return const ProposedKind(CustomFieldKind.boolean);
  }
  if (texts.every((t) => parseIsoDate(t) != null)) {
    return const ProposedKind(CustomFieldKind.date);
  }
  if (texts.every(_number.hasMatch)) {
    return const ProposedKind(CustomFieldKind.number);
  }
  for (final p in commonDatePatterns) {
    final pattern = DatePattern.tryParse(p);
    if (pattern != null && texts.every((t) => pattern.read(t) != null)) {
      return ProposedKind(CustomFieldKind.date, dateFormat: p);
    }
  }
  final distinct = {...texts};
  final rows = values.fold<int>(0, (n, v) => n + v.rows);
  if (!truncated &&
      distinct.length <= maxProposedChoices &&
      distinct.length < rows &&
      distinct.every((v) => v.length <= maxCustomLabel) &&
      // Options are typed one per line: a value of several lines would be split.
      !distinct.any((v) => v.contains('\n') || v.contains('\r'))) {
    return ProposedKind(CustomFieldKind.choice, options: distinct.toList());
  }
  return const ProposedKind(CustomFieldKind.text);
}

/// The options of a choice as typed: one per line, trimmed, empty lines and repeats left out.
List<String> optionsFromText(String text) => [
  ...{
    for (final line in text.split('\n'))
      if (line.trim().isNotEmpty) line.trim(),
  },
];

/// What is wrong with a proposed definition before it is sent, or null.
enum NewFieldIssue { key, keyTaken, label, options }

NewFieldIssue? newFieldIssue({
  required String key,
  required String label,
  required CustomFieldKind kind,
  required List<String> options,
  Iterable<String> taken = const [],
}) {
  if (!customKeyOk(key)) return NewFieldIssue.key;
  if (taken.contains(key)) return NewFieldIssue.keyTaken;
  final l = label.trim();
  if (l.isEmpty || l.length > maxCustomLabel) return NewFieldIssue.label;
  if (kind == CustomFieldKind.choice &&
      (options.isEmpty ||
          options.length > maxCustomOptions ||
          options.any((o) => o.length > maxCustomLabel))) {
    return NewFieldIssue.options;
  }
  return null;
}

/// The body that creates the definition for [entity] (the `custom_fields` name of the import
/// entity), its label given in the language [lang].
CustomFieldDefinitionInput newFieldInput({
  required String entity,
  required String key,
  required String label,
  required String lang,
  required CustomFieldKind kind,
  List<String> options = const [],
}) => CustomFieldDefinitionInput(
  entity: CustomFieldEntity.fromJson(entity),
  key: key,
  kind: kind,
  labels: {lang: label.trim()},
  options: kind == CustomFieldKind.choice
      ? [for (final o in options) ChoiceOption(value: o)]
      : null,
);

/// Creates a definition with [create]. When its key is taken (409), the definitions are read again
/// with [list]: an active one of the entity, key and kind of [input] is taken as made by an earlier
/// attempt whose answer was lost (`existed`). Else the error stands.
Future<({CustomFieldDefinition definition, bool existed})>
createOrFindDefinition(
  CustomFieldDefinitionInput input, {
  required Future<CustomFieldDefinition> Function() create,
  required Future<List<CustomFieldDefinition>> Function() list,
}) async {
  try {
    return (definition: await create(), existed: false);
  } catch (e, st) {
    if (errorStatus(e) != 409) rethrow;
    List<CustomFieldDefinition> defs;
    try {
      defs = await list();
    } catch (_) {
      Error.throwWithStackTrace(e, st);
    }
    final same = defs
        .where(
          (d) =>
              d.active &&
              d.entity == input.entity &&
              d.key == input.key &&
              d.kind == input.kind,
        )
        .firstOrNull;
    if (same == null) rethrow;
    return (definition: same, existed: true);
  }
}

/// The file columns that no field is chosen for, by index.
List<int> unpairedColumns(List<String?> fields) => [
  for (var i = 0; i < fields.length; i++)
    if (fields[i] == null) i,
];
