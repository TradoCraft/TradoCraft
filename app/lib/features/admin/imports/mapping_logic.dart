import 'dart:convert';

import '../../../app/api.dart';
import '../../../l10n/language_names.dart';
import 'transform_logic.dart';

/// Pure rules of the column mapping step (no widgets), kept apart so they can be tested alone.

/// File column names are compared trimmed and case-insensitively, as the server does.
String normalizeName(String s) => s.trim().toLowerCase();

/// What Salesforce appends to the names of custom fields, relations and the parts of compound
/// fields (`Colour__c`).
final _sourceSuffix = RegExp(r'__(c|pc|r|pr|s)$', caseSensitive: false);

/// [header] without surrounding space and [_sourceSuffix]: the name to recognize it by.
String bareName(String header) {
  final text = header.trim();
  final bare = text.replaceFirst(_sourceSuffix, '');
  return bare.isEmpty ? text : bare;
}

/// The member of a per-language family (`name` for `name_fr`) that the file column [header]
/// names: the prefix, `_` and a two-letter code. The server checks the code against ISO 639-1.
String? familyField(ImportColumn column, String header) {
  if (!column.perLanguage) return null;
  final h = normalizeName(header);
  final prefix = '${column.name}_';
  if (!h.startsWith(prefix)) return null;
  final code = h.substring(prefix.length);
  return RegExp(r'^[a-z]{2}$').hasMatch(code) ? h : null;
}

/// Whether [column] is a keyed family (`attr` for `attr_kw`, `attr_ip`).
bool isKeyed(ImportColumn column) => column.perKey ?? false;

/// The members of the keyed families of [entity]: field name (`attr_kw`) to what a person calls
/// it and how a cell is written (`Power — number (kW)`).
Map<String, String> keyedMembers(ImportDescription entity) => {
  for (final c in entity.columns)
    if (isKeyed(c))
      for (final f in entity.families ?? const <ColumnFamily>[])
        if (f.prefix == c.name)
          for (final m in f.members)
            '${c.name}_${m.key}': '${m.label} — ${m.hint}',
};

/// The member of a keyed family that the file column [header] names: by its field name
/// (`attr_kw`), or by the key or the label alone (`kw`, `Power`), as a technical sheet has them.
String? keyedField(ImportDescription entity, String header) {
  final h = normalizeName(header);
  for (final c in entity.columns) {
    if (!isKeyed(c)) continue;
    for (final f in entity.families ?? const <ColumnFamily>[]) {
      if (f.prefix != c.name) continue;
      for (final m in f.members) {
        final field = '${c.name}_${m.key}';
        if (h == field || h == m.key || h == normalizeName(m.label)) {
          return field;
        }
      }
    }
  }
  return null;
}

/// The reserved field of the id a record had in another system (ADR 0103).
const externalIdField = 'external_id';

/// The reserved field of the label of that other system (ADR 0103).
const externalSourceField = 'external_source';

/// How a run finds the stored record of a row (ADR 0103).
const matchOnKey = 'key';
const matchOnExternalId = 'external_id';

/// Whether [entity] keeps external references: its mapping knows [externalIdField] and
/// [externalSourceField].
bool keepsExternalRefs(ImportDescription entity) =>
    entity.externalRefs ?? false;

/// Whether a row of [entity] with an external id may leave out its key when rows are matched on
/// their external id (ADR 0121).
bool keyOptionalWithExternalId(ImportDescription entity) =>
    entity.keyOptionalWithExternalId ?? false;

/// The prefix of the field of an additional field (ADR 0118): `cf_<key>`.
const customFieldPrefix = 'cf_';

/// The shape of the field of an additional field; no column of an entity starts with `cf_`.
final _customFieldShape = RegExp(r'^cf_[a-z][a-z0-9_]{0,63}$');

/// Whether [field] is named like the field of an additional field, whether it exists or not.
bool isCustomFieldName(String field) => _customFieldShape.hasMatch(field);

/// The field of the additional field with [key].
String customFieldName(String key) => '$customFieldPrefix$key';

/// The fields the active [custom] definitions offer, in the order of the definitions.
List<String> customFieldNames(List<CustomFieldDefinition> custom) => [
  for (final d in custom)
    if (d.active) customFieldName(d.key),
];

/// The reserved fields of [entity]: both external reference fields, or none.
List<String> reservedFields(ImportDescription entity) =>
    keepsExternalRefs(entity)
    ? const [externalIdField, externalSourceField]
    : const [];

/// Whether [field] is a field of [entity]: a column name, a member of a per-language family or
/// one of its reserved fields.
bool isEntityField(
  ImportDescription entity,
  String field, {
  List<CustomFieldDefinition> custom = const [],
  bool keepUnknownCustom = false,
}) =>
    reservedFields(entity).contains(field) ||
    customFieldNames(custom).contains(field) ||
    // The definitions could not be loaded: a saved additional field cannot be judged, so it stays.
    (keepUnknownCustom && isCustomFieldName(field)) ||
    keyedMembers(entity).containsKey(field) ||
    entity.columns.any(
      (c) =>
          (!c.perLanguage && !isKeyed(c) && c.name == field) ||
          familyField(c, field) != null,
    );

/// The way a run matches rows as it is sent: [matchOnExternalId] only while [externalIdField] has
/// a file column or a fixed value, [matchOnKey] otherwise.
String effectiveMatchOn(
  String matchOn,
  List<String?> fields, {
  Map<String, String> fixed = const {},
}) =>
    matchOn == matchOnExternalId &&
        (fields.contains(externalIdField) || fixed.containsKey(externalIdField))
    ? matchOnExternalId
    : matchOnKey;

/// The fields offered for the file column [header]: the plain columns, and of a per-language
/// family the members the header names followed by the member of every one of [languages] (the
/// company's content languages), so any language can be chosen for any column.
List<String> columnFieldOptions(
  ImportDescription entity,
  String header, {
  List<CustomFieldDefinition> custom = const [],
  List<String> languages = const [],
}) => [
  for (final c in entity.columns)
    if (isKeyed(c))
      ...keyedMembers(entity).keys.where((f) => f.startsWith('${c.name}_'))
    else if (!c.perLanguage)
      c.name
    else ...{
      ...familyMembersNamed(c, header),
      for (final code in languages) '${c.name}_$code',
    },
  ...reservedFields(entity),
  ...customFieldNames(custom),
];

/// The parts of a name: lowercased, split on every character that is not a letter or a digit,
/// empty parts dropped (`ITEM_NAME_EN__x` gives `item`, `name`, `en`, `x`).
List<String> nameParts(String name) => [
  for (final p in normalizeName(bareName(name)).split(_partSeparator))
    if (p.isNotEmpty) p,
];

final _partSeparator = RegExp(r'[^\p{L}\p{N}]+', unicode: true);

/// Whether [code] is an ISO 639-1 language code, as the server checks a language member.
bool isLanguageCode(String code) =>
    code.length == 2 && languageNames.containsKey(code);

/// The per-language family [field] is a member of, and its language (`name_fr` gives
/// `('name', 'fr')`), or null.
(String, String)? languageMember(ImportDescription entity, String field) {
  for (final c in entity.columns) {
    if (!c.perLanguage || !field.startsWith('${c.name}_')) continue;
    final code = field.substring(c.name.length + 1);
    if (isLanguageCode(code)) return (c.name, code);
  }
  return null;
}

/// Where [run] occurs as consecutive parts of [parts], or -1.
int _runAt(List<String> parts, List<String> run) {
  if (run.isEmpty) return -1;
  for (var i = 0; i + run.length <= parts.length; i++) {
    var all = true;
    for (var j = 0; j < run.length; j++) {
      if (parts[i + j] != run[j]) {
        all = false;
        break;
      }
    }
    if (all) return i;
  }
  return -1;
}

/// The language codes among the parts of [header], in order and once each.
List<String> _headerLanguages(List<String> parts, List<String> prefix) => [
  ...{
    for (final p in parts)
      if (isLanguageCode(p) && !prefix.contains(p)) p,
  },
];

/// The members of the per-language family [column] that the file column [header] names:
/// - the member it is named exactly (`name_fr`);
/// - else, when one of its parts is the family prefix (`name`) or its last part is a language,
///   the member of every language among its parts (`item_name_en__x` names `name_en`,
///   `title_fr` names `name_fr`). Two languages name two members; neither is paired on its own.
List<String> familyMembersNamed(ImportColumn column, String header) {
  if (!column.perLanguage) return const [];
  final exact = familyField(column, header);
  if (exact != null) return [exact];
  final parts = nameParts(header);
  final prefix = nameParts(column.name);
  final codes = _headerLanguages(parts, prefix);
  if (codes.isEmpty) return const [];
  final named = _runAt(parts, prefix) >= 0 || isLanguageCode(parts.last);
  return named ? [for (final c in codes) '${column.name}_$c'] : const [];
}

/// The member of a per-language family that a proposal by name may pair the file column
/// [header] with: the member it is named exactly, or the one member it names by a part equal to
/// the family prefix and exactly one language part. Null when it names none or is ambiguous.
String? familyAutoMember(ImportColumn column, String header) =>
    switch (familyPrefixMembers(column, header)) {
      [final only] => only,
      _ => null,
    };

/// The members of the per-language family [column] that the file column [header] claims for a
/// proposal by name: the member it is named exactly, or the member of every language part when a
/// run of its parts is the family prefix. A header that claims two members pairs with neither, but
/// its claims still compete with every other header's.
List<String> familyPrefixMembers(ImportColumn column, String header) {
  if (!column.perLanguage) return const [];
  final exact = familyField(column, header);
  if (exact != null) return [exact];
  final parts = nameParts(header);
  final prefix = nameParts(column.name);
  if (_runAt(parts, prefix) < 0) return const [];
  return [for (final c in _headerLanguages(parts, prefix)) '${column.name}_$c'];
}

/// The member of the per-language family [column] that a file column offers first: see
/// [familyMembersNamed].
String? familyOption(ImportColumn column, String header) =>
    familyMembersNamed(column, header).firstOrNull;

/// The fields suggested for the file column [header], best first: the members of per-language
/// families it names, and every other field (plain columns, keyed members, reserved fields,
/// active additional fields by their key) whose parts occur as consecutive parts of the header
/// (`ITEM_PRODUCT_TYPE_OLD` suggests `product_type`). The longest match comes first. A
/// suggestion is never paired on its own: a header can contain a field's name and mean another.
List<String> fieldSuggestions(
  ImportDescription entity,
  String header, {
  List<CustomFieldDefinition> custom = const [],
}) {
  final parts = nameParts(header);
  if (parts.isEmpty) return const [];
  final scored = <(String, int)>[];
  void consider(String field, List<String> fieldParts) {
    if (_runAt(parts, fieldParts) >= 0) scored.add((field, fieldParts.length));
  }

  for (final c in entity.columns) {
    if (c.perLanguage) {
      final prefix = nameParts(c.name);
      final byPrefix = _runAt(parts, prefix) >= 0;
      for (final m in familyMembersNamed(c, header)) {
        scored.add((m, byPrefix ? prefix.length + 1 : 1));
      }
    } else if (!isKeyed(c)) {
      consider(c.name, nameParts(c.name));
    }
  }
  for (final f in keyedMembers(entity).keys) {
    consider(f, nameParts(f));
  }
  for (final f in reservedFields(entity)) {
    consider(f, nameParts(f));
  }
  for (final d in custom) {
    if (d.active) consider(customFieldName(d.key), nameParts(d.key));
  }
  final seen = <String>{};
  final unique = [
    for (final s in scored)
      if (seen.add(s.$1)) s,
  ];
  // Stable: equal matches keep the order of the fields.
  final order = {for (var i = 0; i < unique.length; i++) unique[i].$1: i};
  unique.sort((a, b) {
    final c = b.$2.compareTo(a.$2);
    if (c != 0) return c;
    final l = b.$1.length.compareTo(a.$1.length);
    return l != 0 ? l : order[a.$1]!.compareTo(order[b.$1]!);
  });
  return [for (final s in unique) s.$1];
}

/// [text] as a date the importer reads (`YYYY-MM-DD`, any year), or null when it is not one; a
/// day that does not exist (`2025-02-30`) is not one either.
DateTime? parseIsoDate(String text) {
  final m = RegExp(r'^(\d{4})-(\d{2})-(\d{2})$').firstMatch(text.trim());
  if (m == null) return null;
  final y = int.parse(m.group(1)!);
  final mo = int.parse(m.group(2)!);
  final d = int.parse(m.group(3)!);
  final date = DateTime(y, mo, d);
  return date.year == y && date.month == mo && date.day == d ? date : null;
}

/// [d] as the importer reads a date: `YYYY-MM-DD`.
String isoDate(DateTime d) {
  String pad(int n, int w) => n.toString().padLeft(w, '0');
  return '${pad(d.year, 4)}-${pad(d.month, 2)}-${pad(d.day, 2)}';
}

/// The fields a fixed value can be given: every column that is not a per-language family, and
/// the reserved fields.
List<ImportColumn> fixableColumns(
  ImportDescription entity, {
  List<CustomFieldDefinition> custom = const [],
}) => [
  for (final c in entity.columns)
    if (!c.perLanguage && !isKeyed(c)) c,
  for (final f in reservedFields(entity))
    ImportColumn(
      name: f,
      kind: ColumnKind.text,
      requiredValue: false,
      perLanguage: false,
    ),
  // An additional field takes a fixed value like a column of its kind (a date from the picker).
  for (final d in custom)
    if (d.active)
      ImportColumn(
        name: customFieldName(d.key),
        kind: d.kind == CustomFieldKind.date
            ? ColumnKind.date
            : ColumnKind.text,
        requiredValue: false,
        perLanguage: false,
      ),
];

/// The columns that together identify a record.
List<String> keyColumns(ImportDescription entity) {
  final keys = entity.keyColumns;
  return keys.isEmpty ? [entity.keyColumn] : keys;
}

/// The fixed values of a saved mapping whose fields the entity still has: field -> value.
Map<String, String> fixedFromMapping(
  ImportDescription entity,
  ImportMapping m, {
  List<CustomFieldDefinition> custom = const [],
  bool keepUnknownCustom = false,
}) => {
  for (final p in m.columns)
    if (p.column == null &&
        p.value != null &&
        isEntityField(
          entity,
          p.field,
          custom: custom,
          keepUnknownCustom: keepUnknownCustom,
        ))
      p.field: p.value!,
};

/// The additional fields a saved mapping names that are not active definitions any more (or not
/// of this entity): they are dropped from the proposal, and the person is told.
List<String> droppedCustomFields(
  ImportMapping m,
  List<CustomFieldDefinition> custom,
) {
  final known = customFieldNames(custom);
  return [
    for (final f in {
      for (final p in m.columns)
        if (isCustomFieldName(p.field)) p.field,
    })
      if (!known.contains(f)) f,
  ];
}

/// The result of proposing a mapping: one field name (or null = ignore) per file column, and
/// the saved mapping it came from (null when columns were paired by name).
class MappingProposal {
  const MappingProposal(this.fields, this.from, [this.changes = const []]);
  final List<String?> fields;

  /// The value change of each file column (empty = none), see [ColumnChange].
  final List<ColumnChange?> changes;
  final ImportMapping? from;
}

/// The saved mapping whose file columns all occur in [header]; the one that covers most columns
/// when several do. Null when none fits.
ImportMapping? bestSavedMapping(
  List<String> header,
  List<ImportMapping> saved,
) {
  final present = {for (final h in header) normalizeName(h)};
  ImportMapping? best;
  for (final m in saved) {
    if (m.columns.isEmpty) continue;
    // Fixed values need no file column.
    if (!m.columns.every(
      (p) => p.column == null || present.contains(normalizeName(p.column!)),
    )) {
      continue;
    }
    if (best == null || m.columns.length > best.columns.length) best = m;
  }
  return best;
}

/// File columns paired with the field of the same name; a repeated header name is paired once,
/// so the proposal does not start with a conflict. A column left unpaired then takes the member
/// of a per-language family it names by its parts ([familyAutoMember]), when it names exactly
/// one and no other column is paired with, or names, that member.
List<String?> sameNameFields(
  List<String> header,
  ImportDescription entity, {
  List<CustomFieldDefinition> custom = const [],
}) {
  final byName = {
    for (final c in entity.columns)
      if (!c.perLanguage && !isKeyed(c)) normalizeName(c.name): c.name,
    for (final f in reservedFields(entity)) f: f,
    for (final f in customFieldNames(custom)) f: f,
  };
  String? field(String h) =>
      byName[normalizeName(h)] ??
      entity.columns.map((c) => familyField(c, h)).nonNulls.firstOrNull ??
      keyedField(entity, h);
  final used = <String>{};
  final asWritten = [for (final h in header) field(h)];
  // A header with a source suffix takes a field no other header is named exactly.
  final named = [
    for (var i = 0; i < header.length; i++)
      asWritten[i] ??
          switch (field(bareName(header[i]))) {
            final f? when !asWritten.contains(f) => f,
            _ => null,
          },
  ];
  final fields = [
    for (final f in named)
      if (f case final f? when used.add(f)) f else null,
  ];
  // Members named by parts. Every unpaired column's claims count, also those of a column that
  // names two members; a column is paired only when it names one member, no other column names
  // it, and no column is paired with it.
  final claimed = [
    for (var i = 0; i < header.length; i++)
      named[i] != null
          ? const <String>[]
          : [
              for (final c in entity.columns)
                ...familyPrefixMembers(c, header[i]),
            ],
  ];
  final claims = <String, int>{};
  for (final members in claimed) {
    for (final m in members.toSet()) {
      claims[m] = (claims[m] ?? 0) + 1;
    }
  }
  for (var i = 0; i < header.length; i++) {
    if (claimed[i] case [final m] when claims[m] == 1 && !used.contains(m)) {
      fields[i] = m;
    }
  }
  return fields;
}

MappingProposal proposeMapping({
  required List<String> header,
  required ImportDescription entity,
  required List<ImportMapping> saved,
  List<CustomFieldDefinition> custom = const [],
  bool keepUnknownCustom = false,
}) {
  final m = bestSavedMapping(header, saved);
  if (m == null) {
    return MappingProposal(
      sameNameFields(header, entity, custom: custom),
      null,
    );
  }
  final c = columnsFromMapping(
    header,
    entity,
    m,
    custom: custom,
    keepUnknownCustom: keepUnknownCustom,
  );
  return MappingProposal(c.fields, m, c.changes);
}

/// The fields a saved mapping gives to the file columns in [header]; a column it does not name
/// is ignored, and so is a pair whose field the entity no longer has.
List<String?> fieldsFromMapping(
  List<String> header,
  ImportDescription entity,
  ImportMapping m, {
  List<CustomFieldDefinition> custom = const [],
  bool keepUnknownCustom = false,
}) => columnsFromMapping(
  header,
  entity,
  m,
  custom: custom,
  keepUnknownCustom: keepUnknownCustom,
).fields;

/// The fields and the value changes (ADR 0119) a saved mapping gives to the file columns in
/// [header], one of each per column. A change stays with its column, so loading a mapping and
/// sending it again keeps it.
({List<String?> fields, List<ColumnChange?> changes}) columnsFromMapping(
  List<String> header,
  ImportDescription entity,
  ImportMapping m, {
  List<CustomFieldDefinition> custom = const [],
  bool keepUnknownCustom = false,
}) {
  final byColumn = <String, ColumnPair>{};
  for (final p in m.columns) {
    final column = p.column;
    if (column != null &&
        isEntityField(
          entity,
          p.field,
          custom: custom,
          keepUnknownCustom: keepUnknownCustom,
        )) {
      byColumn.putIfAbsent(normalizeName(column), () => p);
    }
  }
  final used = <String>{};
  final fields = <String?>[];
  final changes = <ColumnChange?>[];
  for (final h in header) {
    final p = byColumn[normalizeName(h)];
    if (p != null && used.add(p.field)) {
      fields.add(p.field);
      changes.add(ColumnChange.ofPair(p));
    } else {
      fields.add(null);
      changes.add(null);
    }
  }
  return (fields: fields, changes: changes);
}

/// What is wrong with, or missing from, a mapping.
class MappingCheck {
  const MappingCheck({
    required this.missingKeys,
    required this.duplicates,
    required this.unmapped,
    required this.unmappedRequired,
    this.unmetGroups = const [],
    this.externalSourceMissing = false,
    this.unknownCustom = const [],
  });

  /// The key fields that have neither a file column nor a fixed value.
  final List<String> missingKeys;

  /// A key field has neither a file column nor a fixed value.
  bool get keyMissing => missingKeys.isNotEmpty;

  /// Fields chosen for more than one file column, or for a file column and a fixed value.
  final Set<String> duplicates;

  /// Fields without a file column.
  final List<String> unmapped;

  /// Fields without a file column that a new record needs.
  final List<String> unmappedRequired;

  /// Groups of fields of which a new record needs one, with none mapped or fixed.
  final List<List<String>> unmetGroups;

  /// [externalIdField] is mapped but [externalSourceField] is neither mapped nor fixed.
  final bool externalSourceMissing;

  /// Fields named like an additional field that is no active definition of the entity (a run
  /// would be refused).
  final List<String> unknownCustom;

  bool get blocked =>
      keyMissing ||
      duplicates.isNotEmpty ||
      externalSourceMissing ||
      unknownCustom.isNotEmpty;
}

MappingCheck checkMapping(
  List<String?> fields,
  ImportDescription entity, {
  Map<String, String> fixed = const {},
  List<CustomFieldDefinition> custom = const [],
  bool customKnown = true,
  String matchOn = matchOnKey,
}) {
  // An entity that allows rows without a key needs none while rows are matched on their
  // external id ([matchOn] is the way a run is sent, see [effectiveMatchOn]).
  final byReference =
      keyOptionalWithExternalId(entity) && matchOn == matchOnExternalId;
  final seen = <String>{};
  final dup = <String>{};
  for (final f in fields) {
    if (f != null && !seen.add(f)) dup.add(f);
  }
  for (final f in fixed.keys) {
    if (!seen.add(f)) dup.add(f);
  }
  final unmapped = [
    for (final c in entity.columns)
      if (!c.perLanguage && !isKeyed(c) && !seen.contains(c.name)) c.name,
  ];
  return MappingCheck(
    missingKeys: [
      for (final k in keyColumns(entity))
        if (!byReference && !seen.contains(k)) k,
    ],
    duplicates: dup,
    unmapped: unmapped,
    unmappedRequired: [
      for (final c in entity.columns)
        if (c.requiredValue &&
            !(byReference && keyColumns(entity).contains(c.name)) &&
            !seen.contains(c.name))
          c.name,
    ],
    unmetGroups: [
      for (final g in entity.requiredAny)
        if (!g.any(seen.contains)) g,
    ],
    externalSourceMissing:
        seen.contains(externalIdField) && !seen.contains(externalSourceField),
    unknownCustom: [
      for (final f in seen)
        if (customKnown &&
            isCustomFieldName(f) &&
            !customFieldNames(custom).contains(f))
          f,
    ],
  );
}

/// The pairs to send with a job: null (the header names our columns exactly, as ADR 0029) when
/// every file column is the field of the same name and nothing is ignored; the non-ignored
/// pairs otherwise (with the value [changes] of their columns), followed by the [fixed] values.
/// Equality is exact here: the strict header of the server is exact too.
List<ColumnPair>? columnsToSend(
  List<String> header,
  List<String?> fields, {
  Map<String, String> fixed = const {},
  List<ColumnChange?> changes = const [],
}) {
  ColumnChange? changeAt(int i) => i < changes.length ? changes[i] : null;
  var identity = fixed.isEmpty;
  for (var i = 0; i < header.length; i++) {
    if (fields[i] != header[i] || changeAt(i) != null) identity = false;
  }
  if (identity) return null;
  return [
    for (var i = 0; i < header.length; i++)
      if (fields[i] != null)
        // An ignored column keeps no change: a pair without a field is not sent.
        changeAt(i)?.pair(header[i], fields[i]!) ??
            ColumnPair(column: header[i], field: fields[i]!),
    for (final e in fixed.entries) ColumnPair(value: e.value, field: e.key),
  ];
}

/// Identifies what a check was run for; Apply is possible only when it equals the current one.
String runSignature({
  required String fileId,
  required String entity,
  required String? sheet,
  required List<ColumnPair>? columns,
  List<RowFilter> filters = const [],
  OnDuplicate onDuplicate = OnDuplicate.error,
  String matchOn = matchOnKey,
}) => jsonEncode([
  fileId,
  entity,
  sheet,
  columns == null
      ? null
      : [
          for (final p in columns)
            [p.column, p.value, p.field, ?(ColumnChange.ofPair(p)?.key)],
        ],
  filtersKey(filters),
  onDuplicate.json,
  if (matchOn != matchOnKey) matchOn,
]);

/// Whether a condition compares the cell with a value (`is`, `is not`).
bool filterTakesValue(FilterOp op) =>
    op == FilterOp.equals || op == FilterOp.notEquals;

/// A condition as the server takes it: the column trimmed, a value only where one is compared.
RowFilter rowFilter(String column, FilterOp op, [String? value]) => RowFilter(
  column: column.trim(),
  op: op,
  value: filterTakesValue(op) ? value : null,
);

/// The conditions as comparable text: two lists with the same conditions give the same text.
String filtersKey(List<RowFilter> filters) => jsonEncode([
  for (final f in filters) [normalizeName(f.column), f.op.json, f.value],
]);

/// The conditions of a saved mapping that still make sense for a file with [header]: those on a
/// column the file does not have are left out (the server would refuse them).
List<RowFilter> filtersFromMapping(ImportMapping m, List<String> header) {
  final present = {for (final h in header) normalizeName(h)};
  return [
    for (final f in m.filters ?? const <RowFilter>[])
      if (f.op != FilterOp.$unknown &&
          present.contains(normalizeName(f.column)))
        f,
  ];
}

/// The duplicate rule of a saved mapping; `error` for an old mapping or an unknown rule.
OnDuplicate onDuplicateFromMapping(ImportMapping m) {
  final rule = m.onDuplicate;
  return rule == null || rule == OnDuplicate.$unknown
      ? OnDuplicate.error
      : rule;
}

/// How a saved mapping matches rows: [matchOnKey] unless it says [matchOnExternalId].
String matchOnOf(ImportMapping m) =>
    m.matchOn == MatchOn.externalId ? matchOnExternalId : matchOnKey;

/// The value to send for [matchOn]: null (the server's default, `key`) unless it is
/// [matchOnExternalId].
MatchOn? matchOnValue(String matchOn) =>
    matchOn == matchOnExternalId ? MatchOn.externalId : null;
