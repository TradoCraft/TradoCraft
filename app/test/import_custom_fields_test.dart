import 'dart:typed_data';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:tradocraft_app/app/api.dart';
import 'package:tradocraft_app/features/admin/admin_page.dart';
import 'package:tradocraft_app/features/admin/imports/mapping_logic.dart';
import 'package:tradocraft_app/l10n/app_localizations.dart';
import 'package:tradocraft_app/shared/csv_transfer.dart';

import 'fake_http.dart';

/// Additional fields (ADR 0118) in the import wizard: `cf_<key>` fields for the entities whose
/// description names a custom-field entity.

Map<String, Object?> entityJson({bool custom = true}) => {
  'audit_entity': 'customer',
  'file_stem': 'customers',
  'key': 'customers',
  'key_column': 'code',
  'key_columns': ['code'],
  'required_any': [],
  if (custom) 'custom_fields': 'customer',
  'columns': [
    {'kind': 'code', 'name': 'code', 'required': true, 'per_language': false},
    {'kind': 'text', 'name': 'name', 'required': true, 'per_language': false},
  ],
};

Map<String, Object?> defJson(
  String key,
  String kind, {
  bool active = true,
  int sort = 0,
  Map<String, String>? labels,
}) => {
  'id': 'id-$key',
  'entity': 'customer',
  'key': key,
  'labels': labels ?? {'en': 'Label $key'},
  'kind': kind,
  'options': [],
  'sort_order': sort,
  'active': active,
};

ImportDescription entity({bool custom = true}) =>
    ImportDescription.fromJson(entityJson(custom: custom));

CustomFieldDefinition def(String key, String kind, {bool active = true}) =>
    CustomFieldDefinition.fromJson(defJson(key, kind, active: active));

ImportMapping mapping(List<Map<String, Object?>> columns) =>
    ImportMapping.fromJson({
      'id': 'm1',
      'name': 'Old system',
      'entity': 'customers',
      'columns': columns,
      'created_at': '2026-11-01T10:00:00Z',
      'updated_at': '2026-11-01T10:00:00Z',
    });

Map<String, Object?> jobJson() => {
  'id': 'j1',
  'status': 'done',
  'dry_run': true,
  'entity': 'customers',
  'filename': 'klanten.xlsx',
  'format': 'xlsx',
  'sheet': 'Sheet1',
  'created': 1,
  'updated': 0,
  'unchanged': 0,
  'error_count': 0,
  'errors': [],
  'processed_rows': 1,
  'total_rows': 1,
  'created_at': '2026-11-10T09:30:00Z',
};

FakeHttp server({
  bool custom = true,
  List<String> header = const ['code', 'name', 'Region'],
  List<Object?> saved = const [],
  List<Object?>? defs,
  bool defsFail = false,
}) => FakeHttp({
  'GET /api/v1/me': (_) => meJson(['imports.admin']),
  'GET /api/v1/imports/entities': (_) => [entityJson(custom: custom)],
  'POST /api/v1/imports/files': (_) => {
    'id': 'f1',
    'filename': 'klanten.xlsx',
    'format': 'xlsx',
    'sheets': ['Sheet1'],
    'size_bytes': 2048,
  },
  'GET /api/v1/imports/files/f1/preview': (_) => {
    'columns': header,
    'format': 'xlsx',
    'header_row': 1,
    'row_count': 1,
    'rows': [
      [for (final _ in header) 'v'],
    ],
    'sheet': 'Sheet1',
    'sheets': ['Sheet1'],
  },
  'GET /api/v1/imports/mappings': (_) => saved,
  'GET /api/v1/custom-field-definitions': (_) => defsFail
      ? const FakeStatus(500, {'error': 'internal', 'message': 'boom'})
      : defs ??
            [
              defJson('service_region', 'text', sort: 2),
              defJson('valid_until', 'date', sort: 1),
              defJson('retired', 'text', active: false),
            ],
  'POST /api/v1/imports/jobs': (_) => jobJson(),
});

final _xlsx = (
  name: 'klanten.xlsx',
  bytes: Uint8List.fromList([0x50, 0x4B, 0x03, 0x04, 0xE9, 0xFF]),
);

Future<void> toColumns(WidgetTester tester, FakeHttp http) async {
  tester.view.physicalSize = const Size(1000, 3600);
  tester.view.devicePixelRatio = 1;
  addTearDown(tester.view.reset);
  await tester.pumpWidget(
    ProviderScope(
      overrides: [
        dioProvider.overrideWithValue(fakeDio(http)),
        importFilePickerProvider.overrideWithValue(() async => _xlsx),
      ],
      child: MaterialApp(
        locale: const Locale('en'),
        localizationsDelegates: [
          AppLocalizations.delegate,
          ...GlobalMaterialLocalizations.delegates,
        ],
        supportedLocales: AppLocalizations.supportedLocales,
        home: const Scaffold(body: AdminPage()),
      ),
    ),
  );
  await tester.pumpAndSettle();
  await tester.tap(find.byKey(const ValueKey('imp-choose-file')));
  await tester.pumpAndSettle();
  await tester.tap(
    find.widgetWithText(DropdownButtonFormField<String>, 'What do you import?'),
  );
  await tester.pumpAndSettle();
  await tester.tap(find.text('Customers').last);
  await tester.pumpAndSettle();
}

Finder checkButton() => find.byKey(const ValueKey('imp-run-check'));

Map<String, dynamic> jobBody(FakeHttp http) =>
    Map<String, dynamic>.from(http.bodies['POST /api/v1/imports/jobs'] as Map);

void main() {
  group('the rules', () {
    final custom = [
      def('service_region', 'text'),
      def('old', 'text', active: false),
    ];

    test('only active definitions give fields', () {
      expect(customFieldNames(custom), ['cf_service_region']);
      expect(isCustomFieldName('cf_service_region'), isTrue);
      expect(isCustomFieldName('cf_Bad'), isFalse);
      expect(isCustomFieldName('cf_'), isFalse);
      expect(isCustomFieldName('code'), isFalse);
    });

    test('they are entity fields, offered after the standard ones', () {
      final e = entity();
      expect(isEntityField(e, 'cf_service_region'), isFalse);
      expect(isEntityField(e, 'cf_service_region', custom: custom), isTrue);
      // A retired field is not a field any more.
      expect(isEntityField(e, 'cf_old', custom: custom), isFalse);
      expect(columnFieldOptions(e, 'Region', custom: custom), [
        'code',
        'name',
        'cf_service_region',
      ]);
      expect(columnFieldOptions(e, 'Region'), ['code', 'name']);
    });

    test('a header named like the field is paired, an unknown one is not', () {
      final e = entity();
      expect(
        sameNameFields(
          ['code', 'CF_Service_Region', 'cf_gone'],
          e,
          custom: custom,
        ),
        ['code', 'cf_service_region', null],
      );
      expect(sameNameFields(['cf_service_region'], e), [null]);
    });

    test('a fixed value can be given to one, a date as a date', () {
      final fixable = fixableColumns(
        entity(),
        custom: [def('valid_until', 'date'), def('service_region', 'text')],
      );
      expect(fixable.map((c) => c.name), [
        'code',
        'name',
        'cf_valid_until',
        'cf_service_region',
      ]);
      expect(fixable[2].kind, ColumnKind.date);
      expect(fixable[3].kind, ColumnKind.text);
    });

    test('a valid one is accepted, an unknown one is flagged and blocks', () {
      final e = entity();
      final ok = checkMapping(
        ['code', 'name', 'cf_service_region'],
        e,
        custom: custom,
      );
      expect(ok.unknownCustom, isEmpty);
      expect(ok.blocked, isFalse);
      // Custom fields are optional: they are not among the unmapped.
      expect(ok.unmapped, isEmpty);

      final bad = checkMapping(
        ['code', 'cf_gone', 'cf_old'],
        e,
        custom: custom,
      );
      expect(bad.unknownCustom, ['cf_gone', 'cf_old']);
      expect(bad.blocked, isTrue);
      // Also as a fixed value, and for an entity without any.
      expect(
        checkMapping(
          ['code'],
          e,
          fixed: {'cf_gone': 'x'},
          custom: custom,
        ).blocked,
        isTrue,
      );
      expect(
        checkMapping([
          'code',
          'cf_service_region',
        ], entity(custom: false)).blocked,
        isTrue,
      );
      // The same field twice is still a duplicate.
      expect(
        checkMapping(
          ['code', 'cf_service_region', 'cf_service_region'],
          e,
          custom: custom,
        ).duplicates,
        {'cf_service_region'},
      );
    });

    test(
      'a saved mapping keeps its valid fields and reports the gone ones',
      () {
        final e = entity();
        final m = mapping([
          {'column': 'Nr', 'field': 'code'},
          {'column': 'Region', 'field': 'cf_service_region'},
          {'column': 'Old', 'field': 'cf_gone'},
          {'column': 'Retired', 'field': 'cf_old'},
          {'value': 'North', 'field': 'cf_service_region_fixed'},
          {'value': 'x', 'field': 'cf_service_region'},
        ]);
        final header = ['Nr', 'Region', 'Old', 'Retired'];
        expect(fieldsFromMapping(header, e, m, custom: custom), [
          'code',
          'cf_service_region',
          null,
          null,
        ]);
        // Without the definitions loaded nothing of them is taken.
        expect(fieldsFromMapping(header, e, m), ['code', null, null, null]);
        expect(fixedFromMapping(e, m, custom: custom), {
          'cf_service_region': 'x',
        });
        expect(droppedCustomFields(m, custom), [
          'cf_gone',
          'cf_old',
          'cf_service_region_fixed',
        ]);
        expect(
          droppedCustomFields(
            mapping([
              {'column': 'a', 'field': 'code'},
            ]),
            custom,
          ),
          isEmpty,
        );
        final proposal = proposeMapping(
          header: header,
          entity: e,
          saved: [m],
          custom: custom,
        );
        expect(proposal.from, m);
        expect(proposal.fields[1], 'cf_service_region');
      },
    );

    test('the pairs sent name the field; the check signature follows them', () {
      final pairs = columnsToSend(
        ['code', 'Region'],
        ['code', 'cf_service_region'],
      );
      expect(pairs!.map((p) => (p.column, p.field)), [
        ('code', 'code'),
        ('Region', 'cf_service_region'),
      ]);
      // A header that names the field exactly goes without pairs, as for any column.
      expect(
        columnsToSend(
          ['code', 'cf_service_region'],
          ['code', 'cf_service_region'],
        ),
        isNull,
      );
      String sig(List<ColumnPair>? c) => runSignature(
        fileId: 'f',
        entity: 'customers',
        sheet: null,
        columns: c,
      );
      expect(
        sig(pairs),
        isNot(sig(columnsToSend(['code', 'Region'], ['code', null]))),
      );
    });
  });

  group('the columns step', () {
    testWidgets('offers each active field as Label (cf_key), by sort order', (
      tester,
    ) async {
      final http = server();
      await toColumns(tester, http);
      expect(http.queries.any((q) => q['entity'] == 'customer'), isTrue);
      await tester.tap(find.byKey(const ValueKey('imp-field-2-null')));
      await tester.pumpAndSettle();
      expect(
        find.text('Label service_region (cf_service_region)'),
        findsOneWidget,
      );
      expect(find.text('Label valid_until (cf_valid_until)'), findsOneWidget);
      expect(find.textContaining('retired'), findsNothing);
      await tester.tap(find.text('Label service_region (cf_service_region)'));
      await tester.pumpAndSettle();
      await tester.tap(checkButton());
      await tester.pumpAndSettle();
      expect(jobBody(http)['columns'], [
        {'column': 'code', 'field': 'code'},
        {'column': 'name', 'field': 'name'},
        {'column': 'Region', 'field': 'cf_service_region'},
      ]);
    });

    testWidgets('a header named cf_<key> is paired and needs no pairs', (
      tester,
    ) async {
      final http = server(header: ['code', 'name', 'cf_service_region']);
      await toColumns(tester, http);
      expect(
        find.byKey(const ValueKey('imp-field-2-cf_service_region')),
        findsOneWidget,
      );
      await tester.tap(checkButton());
      await tester.pumpAndSettle();
      expect(jobBody(http).containsKey('columns'), isFalse);
    });

    testWidgets('a fixed value can be given to one', (tester) async {
      final http = server();
      await toColumns(tester, http);
      await tester.tap(find.byKey(const ValueKey('imp-add-fixed')));
      await tester.pumpAndSettle();
      await tester.tap(find.byKey(const ValueKey('imp-fixed-field')));
      await tester.pumpAndSettle();
      await tester.tap(
        find.text('Label service_region (cf_service_region)').last,
      );
      await tester.pumpAndSettle();
      await tester.enterText(
        find.byKey(const ValueKey('imp-fixed-value')),
        'North',
      );
      await tester.pumpAndSettle();
      await tester.tap(find.byKey(const ValueKey('imp-fixed-ok')));
      await tester.pumpAndSettle();
      expect(
        find.byKey(const ValueKey('imp-fixed-cf_service_region')),
        findsOneWidget,
      );
      await tester.tap(checkButton());
      await tester.pumpAndSettle();
      expect(
        jobBody(http)['columns'],
        contains(equals({'value': 'North', 'field': 'cf_service_region'})),
      );
    });

    testWidgets('a saved mapping that names a gone field says so', (
      tester,
    ) async {
      final http = server(
        header: ['code', 'name', 'Region', 'Old'],
        saved: [
          mapping([
            {'column': 'code', 'field': 'code'},
            {'column': 'name', 'field': 'name'},
            {'column': 'Region', 'field': 'cf_service_region'},
            {'column': 'Old', 'field': 'cf_gone'},
          ]).toJson(),
        ],
      );
      await toColumns(tester, http);
      expect(find.byKey(const ValueKey('imp-custom-dropped')), findsOneWidget);
      expect(find.textContaining('cf_gone'), findsOneWidget);
      // The valid field stays chosen, the gone one is ignored: nothing blocks.
      expect(
        find.byKey(const ValueKey('imp-field-2-cf_service_region')),
        findsOneWidget,
      );
      expect(find.byKey(const ValueKey('imp-field-3-null')), findsOneWidget);
      expect(checkButton(), findsOneWidget);
    });

    testWidgets('an entity without additional fields offers none', (
      tester,
    ) async {
      final http = server(custom: false);
      await toColumns(tester, http);
      expect(
        http.requests,
        isNot(contains('GET /api/v1/custom-field-definitions')),
      );
      await tester.tap(find.byKey(const ValueKey('imp-field-2-null')));
      await tester.pumpAndSettle();
      expect(find.textContaining('cf_'), findsNothing);
    });

    testWidgets('definitions that cannot be read are reported', (tester) async {
      final http = server(defsFail: true);
      await toColumns(tester, http);
      expect(
        find.byKey(const ValueKey('imp-custom-load-failed')),
        findsOneWidget,
      );
      expect(find.textContaining('boom'), findsOneWidget);
      await tester.tap(find.byKey(const ValueKey('imp-field-2-null')));
      await tester.pumpAndSettle();
      expect(find.textContaining('cf_'), findsNothing);
    });
  });
}
