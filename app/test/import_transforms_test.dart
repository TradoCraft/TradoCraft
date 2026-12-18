import 'dart:typed_data';

import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

import 'fake_http.dart';
import 'imports_admin_test.dart' hide main;

/// Value transforms in the import wizard (ADR 0119): the "Change values" dialog of a mapped
/// column, and that a transform of a saved mapping survives loading, saving and running.

Map<String, Object?> entity({bool refs = true}) => {
  'audit_entity': 'customer',
  'file_stem': 'customers',
  'key': 'customers',
  'key_column': 'code',
  'key_columns': ['code'],
  'required_any': [],
  'external_refs': refs,
  'columns': [
    {'kind': 'code', 'name': 'code', 'required': true, 'per_language': false},
    {'kind': 'text', 'name': 'name', 'required': true, 'per_language': false},
    {'kind': 'text', 'name': 'city', 'required': false, 'per_language': false},
    {'kind': 'date', 'name': 'since', 'required': false, 'per_language': false},
  ],
};

Map<String, Object?> values(List<(String, int)> v, {bool truncated = false}) =>
    {
      'values': [
        for (final (a, n) in v) {'value': a, 'label': null, 'rows': n},
      ],
      'truncated': truncated,
    };

List<Object?> sources(List<(String, int)> v) => [
  for (final (a, n) in v) {'source': a, 'count': n},
];

final termsMapping = {
  'id': 'm1',
  'name': 'Legacy',
  'entity': 'customers',
  'columns': [
    {'column': 'code', 'field': 'code'},
    {'column': 'name', 'field': 'name'},
    {
      'column': 'city',
      'field': 'city',
      'translate': {
        'values': [
          {'from': 'NET30', 'to': '30'},
        ],
        'otherwise': 'error',
      },
    },
  ],
  'created_at': '2026-11-01T10:00:00Z',
  'updated_at': '2026-11-01T10:00:00Z',
};

ImportsServer server({
  List<Object?> saved = const [],
  bool refs = true,
  Object? Function(Object?)? valuesRoute,
  List<String> columns = const ['code', 'name', 'city'],
  Object? Function(Object?)? sourcesRoute,
}) {
  final s = ImportsServer(
    entities: [entity(refs: refs)],
    saved: saved,
    preview: () => previewJson(columns: columns),
  );
  s.http.routes['GET /api/v1/imports/files/f1/values'] =
      valuesRoute ?? (_) => values([('NET30', 4), ('NET60', 2)]);
  s.http.routes['GET /api/v1/external-refs/sources'] =
      sourcesRoute ?? (_) => sources(const []);
  return s;
}

Finder key(String k) => find.byKey(ValueKey(k));

Future<void> openChange(WidgetTester tester, int i) async {
  await tester.ensureVisible(key('imp-change-$i'));
  await tester.tap(key('imp-change-$i'));
  await tester.pumpAndSettle();
}

Future<void> chooseKind(WidgetTester tester, String label) async {
  await tester.tap(
    find.byWidgetPredicate((w) => w.key.toString().contains('imp-chg-kind-')),
  );
  await tester.pumpAndSettle();
  await tapText(tester, label);
}

Future<void> save(WidgetTester tester) async {
  await tester.tap(key('imp-chg-ok'));
  await tester.pumpAndSettle();
}

void main() {
  group('the dialog', () {
    testWidgets(
      'a column with no field has no control; ignoring clears the change',
      (tester) async {
        final s = server();
        await pump(tester, s, picked: _picked);
        await toColumns(tester);
        expect(key('imp-change-2'), findsOneWidget);
        await openChange(tester, 2);
        await chooseKind(tester, 'Date format');
        await save(tester);
        expect(find.text('Change values: Date DD/MM/YYYY'), findsOneWidget);
        await setField(tester, 2, 'city', 'Ignore');
        expect(key('imp-change-2'), findsNothing);
        // Mapped again: the change is gone.
        await setField(tester, 2, null, 'city');
        expect(find.text('Change values'), findsWidgets);
        expect(find.textContaining('Date DD/MM/YYYY'), findsNothing);
      },
    );

    testWidgets('translate: rows, load from file, otherwise, validation, sent', (
      tester,
    ) async {
      final s = server();
      await pump(tester, s, picked: _picked);
      await toColumns(tester);
      await openChange(tester, 2);
      await chooseKind(tester, 'Translate values');
      // No entry yet: a blank row, nothing to save as a translation of its own.
      expect(key('imp-chg-tr-from-0'), findsOneWidget);
      expect(tester.widget<FilledButton>(key('imp-chg-ok')).onPressed, isNull);
      await tester.tap(key('imp-chg-tr-load'));
      await tester.pumpAndSettle();
      expect(find.text('2 values from the file added.'), findsOneWidget);
      expect(find.text('4 rows'), findsOneWidget);
      // The blank row stays first; loaded values follow.
      await tester.enterText(key('imp-chg-tr-from-1'), 'NET30');
      await tester.pumpAndSettle();
      expect(
        find.text(
          'This value is in the list twice (spaces and capitals are ignored).',
        ),
        findsNothing,
      );
      await tester.enterText(key('imp-chg-tr-to-1'), '30');
      await tester.enterText(key('imp-chg-tr-from-2'), 'net30');
      await tester.pumpAndSettle();
      expect(
        find.text(
          'This value is in the list twice (spaces and capitals are ignored).',
        ),
        findsOneWidget,
      );
      expect(tester.widget<FilledButton>(key('imp-chg-ok')).onPressed, isNull);
      await tester.enterText(key('imp-chg-tr-from-2'), 'NET60');
      await tester.enterText(key('imp-chg-tr-to-2'), '60');
      await tester.tap(key('imp-chg-tr-remove-0'));
      await tester.pumpAndSettle();
      await tester.tap(
        find.byWidgetPredicate(
          (w) => w.key.toString().contains('imp-chg-otherwise-'),
        ),
      );
      await tester.pumpAndSettle();
      await tapText(tester, 'Report an error');
      await save(tester);
      expect(find.text('Change values: Translate (2)'), findsOneWidget);

      // The check sends it.
      await tester.tap(checkButton());
      await settle(tester);
      final pair = (s.jobBody['columns'] as List).firstWhere(
        (c) => (c as Map)['column'] == 'city',
      ) as Map;
      expect(pair['translate'], {
        'values': [
          {'from': 'NET30', 'to': '30'},
          {'from': 'NET60', 'to': '60'},
        ],
        'otherwise': 'error',
      });
      expect(pair.containsKey('date_format'), isFalse);

      // Opening it again shows what was saved.
      await openChange(tester, 2);
      expect(
        tester.widget<TextField>(key('imp-chg-tr-from-1')).controller!.text,
        'NET60',
      );
    });

    testWidgets(
      'loaded suggestions aggregate counts and need an explicit edit',
      (tester) async {
        final s = server(
          valuesRoute: (_) => values([('ACME', 1), ('Acme', 2)]),
        );
        await pump(tester, s, picked: _picked);
        await toColumns(tester);
        await openChange(tester, 2);
        await chooseKind(tester, 'Translate values');
        await tester.tap(key('imp-chg-tr-load'));
        await tester.pumpAndSettle();
        expect(find.text('3 rows'), findsOneWidget);
        expect(
          tester.widget<FilledButton>(key('imp-chg-ok')).onPressed,
          isNull,
        );
        await tester.enterText(key('imp-chg-tr-to-1'), 'New');
        await tester.pumpAndSettle();
        expect(
          tester.widget<FilledButton>(key('imp-chg-ok')).onPressed,
          isNotNull,
        );
      },
    );

    testWidgets('translate: a file with more than 500 values says so', (
      tester,
    ) async {
      final s = server(valuesRoute: (_) => values([('A', 1)], truncated: true));
      await pump(tester, s, picked: _picked);
      await toColumns(tester);
      await openChange(tester, 2);
      await chooseKind(tester, 'Translate values');
      await tester.tap(key('imp-chg-tr-load'));
      await tester.pumpAndSettle();
      expect(
        find.textContaining('only the first 500 were loaded'),
        findsOneWidget,
      );
    });

    testWidgets('translate: a failed load shows the error and keeps the rows', (
      tester,
    ) async {
      final s = server(valuesRoute: (_) => throw StateError('boom'));
      await pump(tester, s, picked: _picked);
      await toColumns(tester);
      await openChange(tester, 2);
      await chooseKind(tester, 'Translate values');
      await tester.enterText(key('imp-chg-tr-from-0'), 'x');
      await tester.tap(key('imp-chg-tr-load'));
      await tester.pumpAndSettle();
      expect(key('imp-chg-tr-note'), findsOneWidget);
      expect(
        tester.widget<TextField>(key('imp-chg-tr-from-0')).controller!.text,
        'x',
      );
    });

    testWidgets('date: preview, custom pattern validation, time, sent', (
      tester,
    ) async {
      final s = server(
        columns: const ['code', 'name', 'since'],
        valuesRoute: (_) =>
            values([('31/12/2026', 1), ('31/02/2026', 1), ('x', 1)]),
      );
      await pump(tester, s, picked: _picked);
      await toColumns(tester);
      // A date field: the date format is suggested at once.
      await openChange(tester, 2);
      expect(key('imp-chg-date-suggest'), findsOneWidget);
      expect(find.text('31/12/2026  →  2026-12-31'), findsOneWidget);
      expect(find.text('31/02/2026  →  not recognised'), findsOneWidget);
      // Another pattern, refused until it is a pattern.
      await tester.tap(
        find.byWidgetPredicate(
          (w) => w.key.toString().contains('imp-chg-date-pattern-'),
        ),
      );
      await tester.pumpAndSettle();
      await tapText(tester, 'Other pattern');
      expect(tester.widget<FilledButton>(key('imp-chg-ok')).onPressed, isNull);
      await tester.enterText(key('imp-chg-date-custom'), 'DD/MM');
      await tester.pumpAndSettle();
      expect(find.textContaining('needs a year'), findsOneWidget);
      expect(tester.widget<FilledButton>(key('imp-chg-ok')).onPressed, isNull);
      await tester.enterText(key('imp-chg-date-custom'), 'DMYYYY');
      await tester.pumpAndSettle();
      expect(find.textContaining('must be separated'), findsOneWidget);
      await tester.enterText(key('imp-chg-date-custom'), 'D/M/YYYY');
      await tester.pumpAndSettle();
      expect(
        tester.widget<FilledButton>(key('imp-chg-ok')).onPressed,
        isNotNull,
      );
      await tester.tap(key('imp-chg-date-time'));
      await tester.pumpAndSettle();
      await save(tester);
      expect(find.text('Change values: Date D/M/YYYY[time]'), findsOneWidget);
      await tester.tap(checkButton());
      await settle(tester);
      final pair = (s.jobBody['columns'] as List).firstWhere(
        (c) => (c as Map)['column'] == 'since',
      ) as Map;
      expect(pair['date_format'], 'D/M/YYYY[time]');
    });

    testWidgets('lookup: only entities with external references; sent', (
      tester,
    ) async {
      final s = server();
      await pump(tester, s, picked: _picked);
      await toColumns(tester);
      await openChange(tester, 2);
      await chooseKind(tester, 'Look up another record');
      expect(tester.widget<FilledButton>(key('imp-chg-ok')).onPressed, isNull);
      // Nothing was imported with an external id yet: said in one line, typing still works.
      expect(key('imp-chg-lk-nosources'), findsOneWidget);
      expect(s.count('GET /api/v1/external-refs/sources'), 1);
      await tester.enterText(key('imp-chg-lk-source'), 'legacy');
      await tester.pumpAndSettle();
      await save(tester);
      expect(find.text('Change values: Look up Customers'), findsOneWidget);
      await tester.tap(checkButton());
      await settle(tester);
      final pair = (s.jobBody['columns'] as List).firstWhere(
        (c) => (c as Map)['column'] == 'city',
      ) as Map;
      expect(pair['lookup'], {'entity': 'customers', 'source': 'legacy'});
    });

    testWidgets('lookup: the one source in use is filled in', (tester) async {
      final s = server(sourcesRoute: (_) => sources([('legacy', 12)]));
      await pump(tester, s, picked: _picked);
      await toColumns(tester);
      await openChange(tester, 2);
      await chooseKind(tester, 'Look up another record');
      expect(find.text('In use: legacy (12)'), findsOneWidget);
      expect(key('imp-chg-lk-nosources'), findsNothing);
      expect(
        tester.widget<TextField>(key('imp-chg-lk-source')).controller!.text,
        'legacy',
      );
      await save(tester);
      await tester.tap(checkButton());
      await settle(tester);
      final pair = (s.jobBody['columns'] as List).firstWhere(
        (c) => (c as Map)['column'] == 'city',
      ) as Map;
      expect(pair['lookup'], {'entity': 'customers', 'source': 'legacy'});
    });

    testWidgets('lookup: several sources are offered, other text is allowed', (
      tester,
    ) async {
      final s = server(
        sourcesRoute: (_) => sources([('Webshop', 1), ('legacy', 12)]),
      );
      await pump(tester, s, picked: _picked);
      await toColumns(tester);
      await openChange(tester, 2);
      await chooseKind(tester, 'Look up another record');
      expect(find.text('In use: Webshop (1), legacy (12)'), findsOneWidget);
      // Nothing is chosen for the user when there is a choice.
      final field = key('imp-chg-lk-source');
      expect(tester.widget<TextField>(field).controller!.text, '');
      expect(tester.widget<FilledButton>(key('imp-chg-ok')).onPressed, isNull);
      // Focus lists them; typing narrows the list; a tap takes one.
      await tester.tap(field);
      await tester.pumpAndSettle();
      expect(find.text('Webshop'), findsOneWidget);
      expect(find.text('legacy'), findsOneWidget);
      await tester.enterText(field, 'web');
      await tester.pumpAndSettle();
      expect(find.text('legacy'), findsNothing);
      await tester.tap(find.text('Webshop'));
      await tester.pumpAndSettle();
      expect(tester.widget<TextField>(field).controller!.text, 'Webshop');
      expect(
        tester.widget<FilledButton>(key('imp-chg-ok')).onPressed,
        isNotNull,
      );
      // A label that is not in the list is still accepted.
      await tester.enterText(field, 'old system');
      await tester.pumpAndSettle();
      await save(tester);
      await tester.tap(checkButton());
      await settle(tester);
      final pair = (s.jobBody['columns'] as List).firstWhere(
        (c) => (c as Map)['column'] == 'city',
      ) as Map;
      expect(pair['lookup'], {'entity': 'customers', 'source': 'old system'});
    });

    testWidgets('lookup: sources that cannot be read leave the field usable', (
      tester,
    ) async {
      final s = server(
        sourcesRoute: (_) => const FakeStatus(403, {
          'error': 'forbidden',
          'message': 'Not allowed.',
        }),
      );
      await pump(tester, s, picked: _picked);
      await toColumns(tester);
      await openChange(tester, 2);
      await chooseKind(tester, 'Look up another record');
      expect(key('imp-chg-lk-sources-error'), findsOneWidget);
      await tester.enterText(key('imp-chg-lk-source'), 'legacy');
      await tester.pumpAndSettle();
      expect(
        tester.widget<FilledButton>(key('imp-chg-ok')).onPressed,
        isNotNull,
      );
    });

    testWidgets('lookup: without such an entity there is nothing to look up', (
      tester,
    ) async {
      final s = server(refs: false);
      await pump(tester, s, picked: _picked);
      await toColumns(tester);
      await openChange(tester, 2);
      await chooseKind(tester, 'Look up another record');
      expect(key('imp-chg-lk-none'), findsOneWidget);
      expect(tester.widget<FilledButton>(key('imp-chg-ok')).onPressed, isNull);
    });

    testWidgets('lookup: entities that cannot be read can be asked again', (
      tester,
    ) async {
      final s = server();
      var fail = false;
      s.http.routes['GET /api/v1/imports/entities'] = (_) => fail
          ? const FakeStatus(500, {'error': 'internal', 'message': 'boom'})
          : [entity()];
      await pump(tester, s, picked: _picked);
      await toColumns(tester);
      fail = true;
      await openChange(tester, 2);
      await chooseKind(tester, 'Look up another record');
      expect(key('imp-chg-lk-none'), findsNothing);
      expect(key('imp-chg-lk-error'), findsOneWidget);
      expect(tester.widget<FilledButton>(key('imp-chg-ok')).onPressed, isNull);
      fail = false;
      await tester.tap(key('imp-chg-lk-retry'));
      await tester.pumpAndSettle();
      expect(key('imp-chg-lk-error'), findsNothing);
      expect(key('imp-chg-lk-none'), findsNothing);
    });

    testWidgets('changing a transform makes an earlier check out of date', (
      tester,
    ) async {
      final s = server();
      await pump(tester, s, picked: _picked);
      await toColumns(tester);
      await tester.tap(checkButton());
      await settle(tester);
      expect(enabled(tester, applyButton()), isTrue);
      await openChange(tester, 2);
      await chooseKind(tester, 'Date format');
      await save(tester);
      expect(enabled(tester, applyButton()), isFalse);
    });

    testWidgets(
      'the skip rows editor says conditions see the original values',
      (tester) async {
        await pump(tester, server(), picked: _picked);
        await toColumns(tester);
        expect(key('imp-skip-raw'), findsOneWidget);
      },
    );
  });

  group('a saved mapping with a transform', () {
    testWidgets('is shown, run and saved again with it', (tester) async {
      final s = server(saved: [termsMapping]);
      await pump(tester, s, picked: _picked);
      await toColumns(tester);
      expect(find.text('Change values: Translate (1)'), findsOneWidget);
      await tester.tap(checkButton());
      await settle(tester);
      var pair = (s.jobBody['columns'] as List).firstWhere(
        (c) => (c as Map)['column'] == 'city',
      ) as Map;
      expect(pair['translate']['otherwise'], 'error');
      expect(pair['translate']['values'], [
        {'from': 'NET30', 'to': '30'},
      ]);

      await tester.tap(key('imp-save-mapping'));
      await tester.pumpAndSettle();
      await tester.enterText(key('imp-mapping-name'), 'Copy');
      await tester.tap(key('imp-mapping-name-ok'));
      await tester.pumpAndSettle();
      final put = s.http.bodies['PUT /api/v1/imports/mappings'] as Map;
      pair = (put['columns'] as List).firstWhere(
        (c) => (c as Map)['column'] == 'city',
      ) as Map;
      expect(pair['translate']['values'], [
        {'from': 'NET30', 'to': '30'},
      ]);
      expect(pair['translate']['otherwise'], 'error');
    });

    testWidgets('taking it from the list brings the transform back', (
      tester,
    ) async {
      final s = server(saved: [termsMapping]);
      await pump(tester, s, picked: _picked);
      await toColumns(tester);
      await openChange(tester, 2);
      await chooseKind(tester, 'Leave the values as they are');
      await save(tester);
      expect(find.textContaining('Translate (1)'), findsNothing);
      await tester.tap(key('imp-saved-mappings'));
      await tester.pumpAndSettle();
      await tester.tap(key('imp-mapping-Legacy'));
      await tester.pumpAndSettle();
      expect(find.text('Change values: Translate (1)'), findsOneWidget);
    });
  });
}

final _picked = (
  name: 'klanten.xlsx',
  bytes: Uint8List.fromList([0x50, 0x4B, 0x03, 0x04, 0xE9, 0xFF]),
);
