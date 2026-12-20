import '../../../app/api.dart';
import 'mapping_logic.dart';
import 'transform_logic.dart';

/// Pure rules for getting past a refused value of a check without editing the file: a
/// condition that leaves the row out, or a change of values that reads the value as empty.

/// Most conditions the server takes.
const maxFilters = 50;

/// The condition that skips the rows holding the refused value; null when the problem does not
/// trace back to a cell, or for a value that reads as yes or no: the server takes `1`, `yes`
/// and `true` for one another, so the condition would leave out rows that hold something else.
RowFilter? leaveRowFilter(StoredError e) {
  final column = e.fileColumn;
  final value = e.value;
  if (column == null || value == null) return null;
  const aliases = {'true', '1', 'yes', 'false', '0', 'no'};
  if (aliases.contains(value.trim().toLowerCase())) return null;
  return rowFilter(column, FilterOp.equals, value);
}

/// Whether [filters] already hold the condition [f].
bool hasFilter(List<RowFilter> filters, RowFilter f) {
  final wanted = filtersKey([f]);
  return filters.any((x) => filtersKey([x]) == wanted);
}

/// Whether [field] may be left empty by a change of values: not a key, not required, and not
/// part of an external reference.
bool canBlankField(ImportDescription entity, String field) =>
    !field.startsWith('external_') &&
    !entity.keyColumns.contains(field) &&
    !entity.columns.any((c) => c.name == field && c.requiredValue);

/// Whether [change] already reads [value] as an empty cell.
bool blanksValue(ColumnChange? change, String value) =>
    change?.translate?.values.any(
      (e) => e.to.isEmpty && foldValue(e.from) == foldValue(value),
    ) ??
    false;

/// [change] with [value] read as an empty cell; null when the column cannot take that (it
/// reads dates or looks up records, or the translation or the value is too long).
ColumnChange? withBlankedValue(ColumnChange? change, String value) {
  if (change != null && change.translate == null) return null;
  if (value.runes.length > maxTranslateFrom) return null;
  final t = change?.translate;
  final entries = [
    for (final e in t?.values ?? const <TranslateEntry>[])
      if (foldValue(e.from) != foldValue(value)) e,
    TranslateEntry(from: value, to: ''),
  ];
  if (entries.length > maxTranslateEntries) return null;
  return ColumnChange.translate(
    Translate(values: entries, otherwise: t?.otherwise ?? Otherwise.keep),
  );
}
