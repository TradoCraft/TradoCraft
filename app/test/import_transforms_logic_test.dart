import 'dart:convert';

import 'package:flutter_test/flutter_test.dart';
import 'package:tradocraft_app/app/api.dart';
import 'package:tradocraft_app/features/admin/imports/mapping_logic.dart';
import 'package:tradocraft_app/features/admin/imports/transform_logic.dart';

/// Value transforms of mapped columns (ADR 0119): the date grammar as the server reads it (the
/// cases of the Rust unit tests), the checks of a translation, and the way a change travels
/// between a saved mapping, the wizard and the pairs sent.

final entity = ImportDescription.fromJson({
  'audit_entity': 'customer',
  'file_stem': 'customers',
  'key': 'customers',
  'key_column': 'code',
  'key_columns': ['code'],
  'required_any': [],
  'external_refs': true,
  'columns': [
    {'kind': 'code', 'name': 'code', 'required': true, 'per_language': false},
    {'kind': 'text', 'name': 'name', 'required': true, 'per_language': false},
    {
      'kind': 'number',
      'name': 'terms',
      'required': false,
      'per_language': false,
    },
    {'kind': 'date', 'name': 'since', 'required': false, 'per_language': false},
  ],
});

ImportMapping mapping(List<Map<String, Object?>> pairs) =>
    ImportMapping.fromJson({
      'id': 'm1',
      'name': 'Legacy',
      'entity': 'customers',
      'columns': pairs,
      'created_at': '2026-11-01T10:00:00Z',
      'updated_at': '2026-11-01T10:00:00Z',
    });

String? date(String pattern, String text) =>
    DatePattern.parse(pattern).apply(text);

bool badPattern(String p) => DatePattern.tryParse(p) == null;

void main() {
  group('date patterns', () {
    test('dates are rewritten as ISO', () {
      expect(date('DD/MM/YYYY', '31/12/2026'), '2026-12-31');
      expect(date('DD/MM/YYYY', ' 05/01/2027 '), '2027-01-05');
      expect(date('D/M/YYYY', '5/1/2027'), '2027-01-05');
      expect(date('D/M/YYYY', '15/11/2027'), '2027-11-15');
      expect(date('MM-DD-YYYY', '12-31-2026'), '2026-12-31');
      expect(date('DD.MM.YYYY', '01.02.2027'), '2027-02-01');
      expect(date('YYYYMMDD', '20261231'), '2026-12-31');
      expect(date('YYYY-MM-DD', '2026-12-31'), '2026-12-31');
      expect(date('DD MM YYYY', '31 12 2026'), '2026-12-31');
    });

    test('two-digit years: 00-69 are 20xx, 70-99 are 19xx', () {
      expect(date('DD/MM/YY', '01/01/00'), '2000-01-01');
      expect(date('DD/MM/YY', '01/01/69'), '2069-01-01');
      expect(date('DD/MM/YY', '01/01/70'), '1970-01-01');
      expect(date('DD/MM/YY', '31/12/99'), '1999-12-31');
    });

    test('days that do not exist and texts that do not match are refused', () {
      expect(date('DD/MM/YYYY', '31/02/2027'), isNull);
      expect(date('DD/MM/YYYY', '29/02/2027'), isNull);
      expect(date('DD/MM/YYYY', '29/02/2028'), '2028-02-29');
      expect(date('DD/MM/YYYY', '31/13/2026'), isNull);
      expect(date('DD/MM/YYYY', '00/01/2026'), isNull);
      expect(date('DD/MM/YYYY', '1/1/2026'), isNull);
      expect(date('DD/MM/YYYY', '31-12-2026'), isNull);
      expect(date('DD/MM/YYYY', '31/12/26'), isNull);
      expect(date('DD/MM/YYYY', '31/12/2026 10:30'), isNull);
      expect(date('DD/MM/YYYY', '31/12/20261'), isNull);
      expect(date('DD/MM/YYYY', ''), isNull);
      expect(date('D/M/YYYY', '111/1/2026'), isNull);
    });

    test('a time part is dropped only when the pattern says so', () {
      const p = 'DD/MM/YYYY[time]';
      expect(date(p, '31/12/2026'), '2026-12-31');
      expect(date(p, '31/12/2026 10:30'), '2026-12-31');
      expect(date(p, '31/12/2026 23:59:59'), '2026-12-31');
      expect(date(p, '31/12/2026T10:30:05.250'), '2026-12-31');
      expect(date(p, '31/12/2026 24:00'), isNull);
      expect(date(p, '31/12/2026 10:60'), isNull);
      expect(date(p, '31/12/2026 10'), isNull);
      expect(date(p, '31/12/2026 10:30.5'), isNull);
      expect(date(p, '31/12/2026 10:30 PM'), isNull);
      expect(date(p, '31/12/2026x'), isNull);
    });

    test('patterns are checked', () {
      for (final bad in [
        '',
        'DD/MM',
        'DD/MM/YYYY/DD',
        'DD/MM/YYYYYY',
        'YYYY-MM-DD HH:mm',
        'dd/mm/yyyy',
        'DMYYYY',
        'D/MYY',
        '[time]',
        'DD/MM/YYYY[time] ',
        '[time]DD/MM/YYYY',
        'DD[/MM/YYYY',
        '-' * (maxDateFormat + 1),
        'D MMM',
      ]) {
        expect(badPattern(bad), isTrue, reason: bad);
      }
      expect(badPattern('YYYYMMDD'), isFalse);
      for (final p in commonDatePatterns) {
        expect(badPattern(p), isFalse, reason: p);
        expect(badPattern(withTime(p, true)), isFalse, reason: p);
      }
    });

    test('the reason of a refusal', () {
      DatePatternIssue issue(String p) {
        try {
          DatePattern.parse(p);
        } on DatePatternException catch (e) {
          return e.issue;
        }
        throw StateError('accepted');
      }

      expect(issue(''), DatePatternIssue.empty);
      expect(issue('-' * 41), DatePatternIssue.tooLong);
      expect(issue('dd/MM/YYYY'), DatePatternIssue.unknownToken);
      expect(issue('DD/MM'), DatePatternIssue.parts);
      expect(issue('DMYYYY'), DatePatternIssue.adjacent);
    });

    test('with and without the time token', () {
      expect(withTime('DD/MM/YYYY', true), 'DD/MM/YYYY[time]');
      expect(withTime('DD/MM/YYYY[time]', false), 'DD/MM/YYYY');
      expect(dateBase('DD/MM/YYYY[time]'), 'DD/MM/YYYY');
    });
  });

  group('translations and lookups', () {
    List<TranslateEntry> e(List<(String, String)> l) => [
      for (final (a, b) in l) TranslateEntry(from: a, to: b),
    ];

    test('are bounded and have no duplicates', () {
      expect(translateListIssue(const []), TranslateIssue.noEntries);
      expect(translateRowIssues(e([('A', '1'), (' a ', '2')])), [
        null,
        TranslateIssue.duplicate,
      ]);
      expect(translateRowIssues(e([('', '1'), ('  ', '2')])), [
        null,
        TranslateIssue.duplicate,
      ]);
      // Folded as the server folds: ß is ss, a final sigma is a sigma.
      expect(translateRowIssues(e([('Straße', '1'), ('STRASSE', '2')])), [
        null,
        TranslateIssue.duplicate,
      ]);
      expect(foldValue(' ΟΔΟΣ '), foldValue('οδος'));
      expect(foldValue('Ofﬁce'), 'office');
      final many = e([
        for (var i = 0; i <= maxTranslateEntries; i++) ('$i', 'x'),
      ]);
      expect(translateListIssue(many), TranslateIssue.tooMany);
      expect(translateOk(many.take(maxTranslateEntries).toList()), isTrue);
      final long = 'x' * (maxTranslateFrom + 1);
      expect(translateRowIssues(e([(long, '1')])), [
        TranslateIssue.fromTooLong,
      ]);
      expect(translateRowIssues(e([('a', 'x' * (maxTranslateTo + 1))])), [
        TranslateIssue.toTooLong,
      ]);
      expect(translateOk(e([('a', '')])), isTrue);
    });

    test('rows with nothing in them are left out, from is trimmed', () {
      final c = cleanEntries(
        e([(' a ', ''), ('', ''), ('', '30'), ('  ', '')]),
      );
      expect([for (final x in c) (x.from, x.to)], [('a', ''), ('', '30')]);
    });

    test('a lookup needs both names within the limit', () {
      expect(lookupOk('customers', 'legacy'), isTrue);
      expect(lookupOk('customers', '  '), isFalse);
      expect(lookupOk('', 'legacy'), isFalse);
      expect(lookupOk('customers', 'x' * 65), isFalse);
      expect(cleanLookup(' customers ', ' legacy ').source, 'legacy');
    });

    test('the one source in use is suggested and typed text stays', () {
      // An empty field takes the only source; several or none suggest nothing.
      expect(suggestSource('', null, ['legacy']), 'legacy');
      expect(suggestSource('  ', null, ['legacy']), 'legacy');
      expect(suggestSource('', null, ['legacy', 'webshop']), isNull);
      expect(suggestSource('', null, []), isNull);
      // What was typed, or what a saved lookup holds, is never replaced.
      expect(suggestSource('other', null, ['legacy']), isNull);
      expect(suggestSource('other', 'legacy', []), isNull);
      // An earlier suggestion follows the entity: replaced, or emptied.
      expect(suggestSource('legacy', 'legacy', ['erp']), 'erp');
      expect(suggestSource('legacy', 'legacy', ['erp', 'legacy']), '');
      expect(suggestSource('legacy', 'legacy', []), '');
      expect(suggestSource('legacy', 'legacy', ['legacy']), isNull);
    });

    test('sources are offered by what is typed, without regard to case', () {
      const all = ['Webshop', 'legacy', 'old ERP'];
      expect(matchingSources('', all), all);
      expect(matchingSources(' ', all), all);
      expect(matchingSources('LEG', all), ['legacy']);
      expect(matchingSources('e', all), all);
      expect(matchingSources('erp', all), ['old ERP']);
      expect(matchingSources('zzz', all), isEmpty);
    });
  });

  group('changes travel with their column', () {
    final header = ['code', 'Terms', 'Since', 'Owner', 'Name'];
    final pairs = <Map<String, Object?>>[
      {'column': 'code', 'field': 'code'},
      {
        'column': 'Terms',
        'field': 'terms',
        'translate': {
          'values': [
            {'from': 'NET30', 'to': '30'},
            {'from': '', 'to': '14'},
          ],
          'otherwise': 'error',
        },
      },
      {'column': 'Since', 'field': 'since', 'date_format': 'DD/MM/YYYY[time]'},
      {
        'column': 'Owner',
        'field': 'name',
        'lookup': {'entity': 'customers', 'source': 'legacy'},
      },
    ];

    test(
      'loading a saved mapping and sending it again keeps every transform',
      () {
        final c = columnsFromMapping(header, entity, mapping(pairs));
        expect(c.fields, ['code', 'terms', 'since', 'name', null]);
        expect(c.changes[0], isNull);
        expect(c.changes[1]?.translate?.values.length, 2);
        expect(c.changes[2]?.dateFormat, 'DD/MM/YYYY[time]');
        expect(c.changes[3]?.lookup?.entity, 'customers');
        final sent = columnsToSend(header, c.fields, changes: c.changes)!;
        expect(
          jsonDecode(jsonEncode([for (final p in sent) p.toJson()])),
          pairs,
        );
      },
    );

    test('a transform alone stops the pairs being the identity', () {
      final fields = ['code', 'name'];
      expect(columnsToSend(['code', 'name'], fields), isNull);
      final sent = columnsToSend(
        ['code', 'name'],
        fields,
        changes: [null, const ColumnChange.date('DD/MM/YYYY')],
      );
      expect(sent, isNotNull);
      expect(sent![1].dateFormat, 'DD/MM/YYYY');
    });

    test('a pair of a field the entity lost carries no change over', () {
      final c = columnsFromMapping(
        ['Gone'],
        entity,
        mapping([
          {'column': 'Gone', 'field': 'nothing', 'date_format': 'DD/MM/YYYY'},
        ]),
      );
      expect(c.fields, [null]);
      expect(c.changes, [null]);
    });

    test('the run signature changes with the transform', () {
      String sig(List<ColumnPair> p) => runSignature(
        fileId: 'f',
        entity: 'customers',
        sheet: null,
        columns: p,
      );
      final plain = [const ColumnPair(column: 'a', field: 'since')];
      final dated = [const ColumnChange.date('DD/MM/YYYY').pair('a', 'since')];
      final other = [const ColumnChange.date('MM/DD/YYYY').pair('a', 'since')];
      expect({sig(plain), sig(dated), sig(other)}.length, 3);
      expect(
        sig(dated),
        sig([const ColumnChange.date('DD/MM/YYYY').pair('a', 'since')]),
      );
      final t1 = ColumnChange.translate(
        const Translate(
          values: [TranslateEntry(from: 'a', to: '1')],
        ),
      );
      final t2 = ColumnChange.translate(
        const Translate(
          values: [TranslateEntry(from: 'a', to: '1')],
          otherwise: Otherwise.error,
        ),
      );
      expect(
        sig([t1.pair('a', 'terms')]) == sig([t2.pair('a', 'terms')]),
        isFalse,
      );
      expect(t1 == t2, isFalse);
    });

    test('plain pairs and fixed values carry no change', () {
      expect(
        ColumnChange.ofPair(const ColumnPair(column: 'a', field: 'b')),
        isNull,
      );
      expect(
        ColumnChange.ofPair(const ColumnPair(value: 'x', field: 'b')),
        isNull,
      );
    });
  });
}
