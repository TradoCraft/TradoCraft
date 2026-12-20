import 'package:flutter_test/flutter_test.dart';
import 'package:tradocraft_app/app/api.dart';
import 'package:tradocraft_app/features/admin/imports/error_actions.dart';
import 'package:tradocraft_app/features/admin/imports/transform_logic.dart';

void main() {
  test('a row is left out by the cell of the refused value', () {
    const e = StoredError(
      row: 3,
      message: 'bad',
      fileColumn: 'VAT',
      value: 'BE0',
    );
    final f = leaveRowFilter(e)!;
    expect((f.column, f.op, f.value), ('VAT', FilterOp.equals, 'BE0'));
    expect(hasFilter([f], f), isTrue);
    expect(leaveRowFilter(const StoredError(row: 3, message: 'bad')), isNull);
  });

  test('no row is left out by a value that reads as yes or no', () {
    for (final value in ['1', 'Yes', 'false']) {
      final e = StoredError(
        row: 3,
        message: 'bad',
        fileColumn: 'Qty',
        value: value,
      );
      expect(leaveRowFilter(e), isNull, reason: value);
    }
  });

  test('a refused value is added to the translation of its column', () {
    final first = withBlankedValue(null, 'BE0')!;
    final both = withBlankedValue(first, 'BE1')!;
    expect(
      [for (final e in both.translate!.values) (e.from, e.to)],
      [('BE0', ''), ('BE1', '')],
    );
    expect(blanksValue(both, 'be0'), isTrue);
    expect(
      withBlankedValue(const ColumnChange.date('DD/MM/YYYY'), 'x'),
      isNull,
    );
    expect(withBlankedValue(null, 'x' * 201), isNull);
  });
}
