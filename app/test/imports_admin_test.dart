import 'dart:async';
import 'dart:convert';
import 'dart:typed_data';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:tradocraft_app/app/api.dart';
import 'package:tradocraft_app/features/admin/admin_page.dart';
import 'package:tradocraft_app/features/admin/imports/import_wizard.dart';
import 'package:tradocraft_app/features/admin/imports/imports_page.dart';
import 'package:tradocraft_app/features/admin/imports/mapping_logic.dart';
import 'package:tradocraft_app/features/admin/imports/missing_zones.dart';
import 'package:tradocraft_app/l10n/app_localizations.dart';
import 'package:tradocraft_app/shared/csv_transfer.dart';

import 'fake_http.dart';

const _entityJson = {
  'audit_entity': 'customer',
  'file_stem': 'customers',
  'key': 'customers',
  'key_column': 'code',
  'key_columns': ['code'],
  'required_any': [],
  'columns': [
    {'kind': 'code', 'name': 'code', 'required': true, 'per_language': false},
    {'kind': 'text', 'name': 'name', 'required': true, 'per_language': false},
    {'kind': 'text', 'name': 'city', 'required': false, 'per_language': false},
  ],
};

Map<String, Object?> fileJson({
  String format = 'xlsx',
  List<String> sheets = const ['Sheet1', 'Data'],
}) => {
  'id': 'f1',
  'filename': 'klanten.xlsx',
  'format': format,
  'sheets': sheets,
  'size_bytes': 2048,
};

Map<String, Object?> previewJson({
  List<String> columns = const ['code', 'name', 'city'],
  String? sheet = 'Sheet1',
}) => {
  'columns': columns,
  'format': 'xlsx',
  'header_row': 1,
  'row_count': 3,
  'rows': [
    for (final r in [
      ['C1', 'Acme', 'Gent'],
      ['C2', 'Beta', 'Luik'],
    ])
      r.take(columns.length).toList(),
  ],
  'sheet': sheet,
  'sheets': ['Sheet1', 'Data'],
};

Map<String, Object?> mappingJson(
  String id,
  String name,
  Map<String, String> pairs,
) => {
  'id': id,
  'name': name,
  'entity': 'customers',
  'columns': [
    for (final e in pairs.entries) {'column': e.key, 'field': e.value},
  ],
  'created_at': '2026-11-01T10:00:00Z',
  'updated_at': '2026-11-01T10:00:00Z',
};

Map<String, Object?> jobJson({
  String id = 'j1',
  String status = 'done',
  bool dryRun = true,
  int created = 0,
  int updated = 0,
  int unchanged = 0,
  int errorCount = 0,
  List<Map<String, Object?>> errors = const [],
  int processed = 0,
  int total = 0,
  String? phase,
  String? message,
  String? by = 'Ann Admin',
  String filename = 'klanten.xlsx',
}) => {
  'id': id,
  'status': status,
  'dry_run': dryRun,
  'entity': 'customers',
  'filename': filename,
  'format': 'xlsx',
  'sheet': 'Sheet1',
  'created': created,
  'updated': updated,
  'unchanged': unchanged,
  'error_count': errorCount,
  'errors': errors,
  'processed_rows': processed,
  'total_rows': total,
  'phase': phase,
  'message': message,
  'requested_by_name': by,
  'created_at': '2026-11-10T09:30:00Z',
};

final _xlsx = (
  name: 'klanten.xlsx',
  bytes: Uint8List.fromList([0x50, 0x4B, 0x03, 0x04, 0xE9, 0xFF]),
);

class ImportsServer {
  ImportsServer({
    List<String> perms = const ['imports.admin'],
    this.entities = const [_entityJson],
    this.saved = const [],
    this.preview,
    this.dryRun,
    this.jobGet,
    this.history,
  }) {
    http = FakeHttp({
      'GET /api/v1/me': (_) => meJson(perms),
      'GET /api/v1/imports/entities': (_) => entities,
      'POST /api/v1/imports/files': (_) => fileJson(),
      'GET /api/v1/imports/files/f1/preview': (_) => (preview ?? previewJson)(),
      'GET /api/v1/imports/mappings': (_) => saved,
      'PUT /api/v1/imports/mappings': (b) {
        final m = b as Map;
        return mappingJson('m9', m['name'] as String, {
          for (final c in m['columns'] as List) c['column']: c['field'],
        });
      },
      'DELETE /api/v1/imports/mappings/m1': (_) => null,
      'POST /api/v1/imports/jobs': (b) {
        final dry = (b as Map)['dry_run'] == true;
        return dry
            ? (dryRun ?? () => jobJson(created: 2, updated: 1, unchanged: 3))()
            : jobJson(dryRun: false, created: 2, updated: 1, unchanged: 3);
      },
      'GET /api/v1/imports/jobs/j1': (_) => (jobGet ?? () => jobJson())(),
      'GET /api/v1/imports/jobs/j1/errors': (_) =>
          'row,column,message\n3,code,Bad\n',
      'POST /api/v1/imports/jobs/j1/cancel': (_) =>
          jobJson(status: 'cancelled'),
      'GET /api/v1/imports/jobs': (_) =>
          (history ?? () => {'items': <Object?>[], 'total': 0})(),
    });
  }

  late final FakeHttp http;
  final List<Object?> entities;
  final List<Object?> saved;
  final Map<String, Object?> Function()? preview;
  final Object? Function()? dryRun;
  final Object? Function()? jobGet;
  final Object? Function()? history;

  int count(String key) => http.requests.where((r) => r == key).length;
  Map<String, dynamic> get jobBody => Map<String, dynamic>.from(
    http.bodies['POST /api/v1/imports/jobs'] as Map,
  );
}

Future<void> pump(
  WidgetTester tester,
  ImportsServer server, {
  PickedFile? picked,
  CsvSaver? saver,
  Size size = const Size(1000, 3600),
  Widget? home,
}) async {
  tester.view.physicalSize = size;
  tester.view.devicePixelRatio = 1;
  addTearDown(tester.view.reset);
  await tester.pumpWidget(
    ProviderScope(
      overrides: [
        dioProvider.overrideWithValue(fakeDio(server.http)),
        importFilePickerProvider.overrideWithValue(() async => picked),
        if (saver != null) csvSaverProvider.overrideWithValue(saver),
      ],
      child: MaterialApp(
        locale: const Locale('en'),
        localizationsDelegates: [
          AppLocalizations.delegate,
          ...GlobalMaterialLocalizations.delegates,
        ],
        supportedLocales: AppLocalizations.supportedLocales,
        home: Scaffold(body: home ?? const AdminPage()),
      ),
    ),
  );
  await tester.pumpAndSettle();
}

/// Lets requests finish without waiting for animations that never end (progress bars).
Future<void> settle(WidgetTester tester) async {
  for (var i = 0; i < 6; i++) {
    await tester.pump(const Duration(milliseconds: 20));
  }
}

Future<void> tapText(WidgetTester tester, String text) async {
  await tester.tap(find.text(text).last);
  await tester.pumpAndSettle();
}

Future<void> upload(WidgetTester tester) async {
  await tester.tap(find.byKey(const ValueKey('imp-choose-file')));
  await tester.pumpAndSettle();
}

Future<void> chooseEntity(
  WidgetTester tester, [
  String label = 'Customers',
]) async {
  await tester.tap(
    find.widgetWithText(DropdownButtonFormField<String>, 'What do you import?'),
  );
  await tester.pumpAndSettle();
  await tapText(tester, label);
}

/// Sets the field of file column [i] (currently showing [current]).
Future<void> setField(
  WidgetTester tester,
  int i,
  String? current,
  String item,
) async {
  await tester.tap(find.byKey(ValueKey('imp-field-$i-$current')));
  await tester.pumpAndSettle();
  await tapText(tester, item);
}

/// File, entity chosen: the columns step shows.
Future<void> toColumns(WidgetTester tester) async {
  await upload(tester);
  await chooseEntity(tester);
}

Finder checkButton() => find.byKey(const ValueKey('imp-run-check'));
Finder applyButton() => find.byKey(const ValueKey('imp-apply'));
bool enabled(WidgetTester tester, Finder f) =>
    tester.widget<FilledButton>(f).onPressed != null;

void main() {
  group('tab visibility', () {
    testWidgets('a user with only imports.admin gets the import page', (
      tester,
    ) async {
      await pump(tester, ImportsServer());
      expect(find.byKey(const ValueKey('imp-choose-file')), findsOneWidget);
      expect(find.text('1. File'), findsOneWidget);
    });

    testWidgets('the Import tab is offered next to the others', (tester) async {
      await pump(
        tester,
        ImportsServer(perms: ['users.admin', 'imports.admin', 'audit.view']),
      );
      expect(
        find.widgetWithText(ButtonSegment<String>, 'Import'),
        findsNothing,
      );
      expect(find.text('Import'), findsOneWidget);
      await tapText(tester, 'Import');
      expect(find.byKey(const ValueKey('imp-choose-file')), findsOneWidget);
    });

    testWidgets('without imports.admin there is no Import tab', (tester) async {
      await pump(tester, ImportsServer(perms: ['users.admin', 'audit.view']));
      expect(find.text('Import'), findsNothing);
      expect(find.byKey(const ValueKey('imp-choose-file')), findsNothing);
    });
  });

  group('file, entity, sheet and preview', () {
    testWidgets('upload sends the raw bytes, then entity and preview', (
      tester,
    ) async {
      final s = ImportsServer();
      await pump(tester, s, picked: _xlsx);
      // Later sections are only titles until the earlier ones are done.
      expect(find.text('What do you import?'), findsNothing);
      await upload(tester);
      expect(s.http.bodies['POST /api/v1/imports/files'], _xlsx.bytes);
      expect(
        s.http.queries[s.http.requests.indexOf('POST /api/v1/imports/files')],
        {'filename': 'klanten.xlsx'},
      );
      expect(find.text('klanten.xlsx'), findsOneWidget);
      expect(find.text('Format: Excel (XLSX), size: 2.0 KB'), findsOneWidget);
      // The first sheet is preselected and previewed.
      expect(
        s.http.queries[s.http.requests.indexOf(
          'GET /api/v1/imports/files/f1/preview',
        )],
        {'sheet': 'Sheet1'},
      );
      expect(
        find.text('3 data rows. The first 2 rows are shown.'),
        findsOneWidget,
      );
      expect(find.byKey(const ValueKey('imp-preview')), findsOneWidget);
      expect(find.text('Acme'), findsOneWidget);
      await chooseEntity(tester);
      expect(find.text('3. Columns'), findsOneWidget);
      expect(find.byKey(const ValueKey('imp-row-0')), findsOneWidget);
    });

    testWidgets('another sheet loads its own preview', (tester) async {
      final s = ImportsServer();
      await pump(tester, s, picked: _xlsx);
      await upload(tester);
      await tester.tap(
        find.widgetWithText(DropdownButtonFormField<String>, 'Sheet'),
      );
      await tester.pumpAndSettle();
      await tapText(tester, 'Data');
      expect(s.http.queries.last, {
        'sheet': 'Data',
      }, reason: 'the preview of the chosen sheet');
      expect(s.count('GET /api/v1/imports/files/f1/preview'), 2);
    });

    testWidgets('413 names the limit, 422 shows the server message', (
      tester,
    ) async {
      final s = ImportsServer();
      s.http.routes['POST /api/v1/imports/files'] = (_) =>
          const FakeStatus(413, {'error': 'too_large', 'message': 'big'});
      await pump(tester, s, picked: _xlsx);
      await upload(tester);
      expect(
        find.text('The file is larger than the limit of 50 MiB.'),
        findsOneWidget,
      );
      s.http.routes['POST /api/v1/imports/files'] = (_) => const FakeStatus(
        422,
        {'error': 'invalid', 'message': 'Legacy .xls files are not supported'},
      );
      await upload(tester);
      expect(find.text('Legacy .xls files are not supported'), findsOneWidget);
      expect(
        find.text('The file is larger than the limit of 50 MiB.'),
        findsNothing,
      );
    });

    testWidgets('an empty file is refused locally', (tester) async {
      final s = ImportsServer();
      await pump(tester, s, picked: (name: 'a.csv', bytes: Uint8List(0)));
      await upload(tester);
      expect(find.text('The file is empty.'), findsOneWidget);
      expect(s.count('POST /api/v1/imports/files'), 0);
    });

    testWidgets('without a writable entity the page says what is needed', (
      tester,
    ) async {
      await pump(tester, ImportsServer(entities: const []), picked: _xlsx);
      await upload(tester);
      expect(
        find.textContaining('permission to write an entity'),
        findsOneWidget,
      );
      expect(find.text('3. Columns'), findsOneWidget);
      expect(find.byKey(const ValueKey('imp-row-0')), findsNothing);
    });

    testWidgets('a CSV has no sheet picker', (tester) async {
      final s = ImportsServer();
      s.http.routes['POST /api/v1/imports/files'] = (_) =>
          fileJson(format: 'csv', sheets: const []);
      await pump(
        tester,
        s,
        picked: (name: 'a.csv', bytes: Uint8List(3)..[0] = 1),
      );
      await upload(tester);
      expect(
        find.widgetWithText(DropdownButtonFormField<String>, 'Sheet'),
        findsNothing,
      );
      expect(
        s.http.queries[s.http.requests.indexOf(
          'GET /api/v1/imports/files/f1/preview',
        )],
        isEmpty,
      );
    });
  });

  group('the column mapping', () {
    testWidgets('a saved mapping that covers the header is proposed', (
      tester,
    ) async {
      final s = ImportsServer(
        saved: [
          mappingJson('m1', 'Dutch', {
            'code': 'code',
            'name': 'name',
            'city': 'city',
          }),
          mappingJson('m2', 'Other', {'Kode': 'code', 'Naam': 'name'}),
          mappingJson('m3', 'Elsewhere', {'Nope': 'code'}),
        ],
        preview: () => previewJson(columns: ['Kode', 'Naam', 'Plaats']),
      );
      await pump(tester, s, picked: _xlsx);
      await toColumns(tester);
      expect(
        find.text('Columns taken from the saved mapping Other.'),
        findsOneWidget,
      );
      expect(find.byKey(const ValueKey('imp-field-0-code')), findsOneWidget);
      expect(find.byKey(const ValueKey('imp-field-1-name')), findsOneWidget);
      expect(find.byKey(const ValueKey('imp-field-2-null')), findsOneWidget);
    });

    testWidgets('without a saved mapping equal names are paired', (
      tester,
    ) async {
      final s = ImportsServer(
        preview: () => previewJson(columns: [' Code ', 'NAME', 'Plaats']),
      );
      await pump(tester, s, picked: _xlsx);
      await toColumns(tester);
      expect(
        find.textContaining('paired with fields of the same name'),
        findsOneWidget,
      );
      expect(find.byKey(const ValueKey('imp-field-0-code')), findsOneWidget);
      expect(find.byKey(const ValueKey('imp-field-1-name')), findsOneWidget);
      expect(find.byKey(const ValueKey('imp-field-2-null')), findsOneWidget);
      // Samples come from the preview.
      expect(find.text('Example: C1'), findsOneWidget);
    });

    testWidgets('an entity named by the link is chosen after the upload', (
      tester,
    ) async {
      await pump(
        tester,
        ImportsServer(),
        picked: _xlsx,
        home: const ImportsPage(initialEntity: 'customers'),
      );
      await upload(tester);
      expect(
        find.byKey(const ValueKey('imp-entity-customers')),
        findsOneWidget,
      );
      expect(checkButton(), findsOneWidget);
    });

    testWidgets('the key column unmapped blocks the check', (tester) async {
      final s = ImportsServer(
        preview: () => previewJson(columns: ['Kode', 'name', 'city']),
      );
      await pump(tester, s, picked: _xlsx);
      await toColumns(tester);
      expect(
        find.text(
          'Key field without a column or fixed value: code. Rows are matched '
          'on it: choose a file column, or add a fixed value below.',
        ),
        findsOneWidget,
      );
      expect(find.text('4. Check'), findsOneWidget);
      expect(checkButton(), findsNothing);
      // The closed steps say what blocks them.
      const blocked =
          'Finish step 3 first. Missing for the key: code (choose a column or '
          'add a fixed value).';
      for (final step in [4, 5]) {
        expect(
          tester.widget<Text>(find.byKey(ValueKey('imp-wait-$step'))).data,
          blocked,
        );
      }
      // Choosing it unblocks.
      await setField(tester, 0, null, 'code (Key) *');
      expect(find.textContaining('Key field without a column'), findsNothing);
      expect(enabled(tester, checkButton()), isTrue);
      expect(find.byKey(const ValueKey('imp-wait-4')), findsNothing);
      expect(
        tester.widget<Text>(find.byKey(const ValueKey('imp-wait-5'))).data,
        'Run the check in step 4 first.',
      );
    });

    testWidgets('steps before the file say which step comes first', (
      tester,
    ) async {
      await pump(tester, ImportsServer(), picked: _xlsx);
      for (final step in [2, 3, 4, 5]) {
        expect(
          tester.widget<Text>(find.byKey(ValueKey('imp-wait-$step'))).data,
          'Finish step 1 first.',
        );
      }
    });

    testWidgets('a fixed date value is typed or picked from a calendar', (
      tester,
    ) async {
      final s = ImportsServer(
        entities: [
          {
            ..._entityJson,
            'key_columns': ['code', 'valid_from'],
            'columns': [
              ...(_entityJson['columns'] as List),
              {
                'kind': 'date',
                'name': 'valid_from',
                'required': true,
                'per_language': false,
              },
            ],
          },
        ],
      );
      await pump(tester, s, picked: _xlsx);
      await toColumns(tester);
      expect(checkButton(), findsNothing);
      expect(
        find.textContaining('Missing for the key: valid_from'),
        findsWidgets,
      );

      await tester.tap(find.byKey(const ValueKey('imp-add-fixed')));
      await tester.pumpAndSettle();
      // A text field does not get a date picker.
      expect(find.byKey(const ValueKey('imp-fixed-pick-date')), findsNothing);
      await tester.tap(find.byKey(const ValueKey('imp-fixed-field')));
      await tester.pumpAndSettle();
      await tapText(tester, 'valid_from');
      final value = find.byKey(const ValueKey('imp-fixed-value'));
      bool saveEnabled() =>
          tester
              .widget<FilledButton>(find.byKey(const ValueKey('imp-fixed-ok')))
              .onPressed !=
          null;
      // A day that does not exist is not a date the importer reads.
      await tester.enterText(value, '2025-02-30');
      await tester.pump();
      expect(find.text('Enter a date as YYYY-MM-DD.'), findsOneWidget);
      expect(saveEnabled(), isFalse);
      // Any year is fine, also before 2000 and after 2100.
      await tester.enterText(value, '2150-06-01');
      await tester.pump();
      expect(find.text('Enter a date as YYYY-MM-DD.'), findsNothing);
      expect(saveEnabled(), isTrue);
      await tester.enterText(value, '1999-12-31');
      await tester.pump();
      expect(saveEnabled(), isTrue);
      // The calendar opens on the typed date; another day of that month is picked.
      await tester.tap(find.byKey(const ValueKey('imp-fixed-pick-date')));
      await tester.pumpAndSettle();
      expect(find.text('December 1999'), findsOneWidget);
      await tester.tap(find.text('15'));
      await tester.pumpAndSettle();
      await tester.tap(find.text('OK'));
      await tester.pumpAndSettle();
      expect(tester.widget<TextField>(value).controller!.text, '1999-12-15');
      await tester.tap(find.byKey(const ValueKey('imp-fixed-ok')));
      await tester.pumpAndSettle();

      expect(
        find.byKey(const ValueKey('imp-fixed-valid_from')),
        findsOneWidget,
      );
      expect(find.text('1999-12-15'), findsOneWidget);
      expect(enabled(tester, checkButton()), isTrue);
    });

    group('missing price zones', () {
      const zonePrices = {
        'audit_entity': 'zone_price',
        'file_stem': 'zone_prices',
        'key': 'zone_prices',
        'key_column': 'product_code',
        'key_columns': ['product_code', 'zone', 'valid_from'],
        'required_any': [],
        'columns': [
          {
            'kind': 'code',
            'name': 'product_code',
            'required': true,
            'per_language': false,
          },
          {
            'kind': 'code',
            'name': 'zone',
            'required': true,
            'per_language': false,
          },
          {
            'kind': 'date',
            'name': 'valid_from',
            'required': true,
            'per_language': false,
          },
          {
            'kind': 'decimal',
            'name': 'unit_price',
            'required': true,
            'per_language': false,
          },
        ],
      };

      ImportsServer zoneServer(List<String> perms) {
        final s = ImportsServer(
          perms: perms,
          entities: const [zonePrices],
          preview: () => previewJson(
            columns: ['product_code', 'zone', 'zone_name', 'unit_price'],
          ),
        );
        final zones = <Object?>[
          {
            'id': 'z1',
            'code': '1',
            'name': 'North',
            'sort_order': 0,
            'default_multiplier': null,
            'default_rounding': null,
          },
        ];
        s.http.routes['GET /api/v1/price-zones'] = (_) => zones;
        s.http.routes['POST /api/v1/price-zones'] = (b) {
          // A code that exists already answers 409, like the server.
          if (zones.any((z) => (z as Map)['code'] == (b as Map)['code'])) {
            return const FakeStatus(409, {
              'message': 'a price zone with this code already exists',
            });
          }
          final m = {
            'sort_order': 0,
            'default_multiplier': null,
            'default_rounding': null,
            ...(b as Map),
            'id': 'z${zones.length + 1}',
          };
          zones.add(m);
          return m;
        };
        s.http.routes['GET /api/v1/imports/files/f1/values'] = (_) => {
          'values': [
            {'value': '1', 'label': 'North', 'rows': 4},
            {'value': '2', 'label': 'South', 'rows': 3},
            {'value': '3', 'label': null, 'rows': 1},
          ],
          'truncated': false,
        };
        return s;
      }

      Future<void> toZoneCheck(WidgetTester tester) async {
        await upload(tester);
        await chooseEntity(tester, 'Prices per zone');
        await tester.tap(find.byKey(const ValueKey('imp-add-fixed')));
        await tester.pumpAndSettle();
        await tester.tap(find.byKey(const ValueKey('imp-fixed-field')));
        await tester.pumpAndSettle();
        await tapText(tester, 'valid_from');
        await tester.tap(find.byKey(const ValueKey('imp-fixed-pick-date')));
        await tester.pumpAndSettle();
        await tester.tap(find.text('OK'));
        await tester.pumpAndSettle();
        await tester.tap(find.byKey(const ValueKey('imp-fixed-ok')));
        await tester.pumpAndSettle();
      }

      testWidgets('are listed and created with names from a file column', (
        tester,
      ) async {
        final s = zoneServer(['imports.admin', 'prices.write']);
        await pump(tester, s, picked: _xlsx, home: const ImportsPage());
        await toZoneCheck(tester);
        expect(
          find.text(
            'Price zones in the file that do not exist yet: 2, 3. Rows with '
            'them fail the check.',
          ),
          findsOneWidget,
        );
        await tester.tap(find.byKey(const ValueKey('imp-create-zones')));
        await tester.pumpAndSettle();
        // The column with "name" in it is proposed; its labels fill the names.
        String nameOf(String code) => tester
            .widget<TextField>(find.byKey(ValueKey('imp-zone-name-$code')))
            .controller!
            .text;
        expect(nameOf('2'), 'South');
        expect(nameOf('3'), '');
        expect(
          tester
              .widget<FilledButton>(
                find.byKey(const ValueKey('imp-zones-create')),
              )
              .onPressed,
          isNull,
          reason: 'every zone needs a name',
        );
        await tester.enterText(
          find.byKey(const ValueKey('imp-zone-name-3')),
          'East',
        );
        await tester.pump();
        await tester.tap(find.byKey(const ValueKey('imp-zones-create')));
        await tester.pumpAndSettle();

        final posted = [
          for (var i = 0; i < s.http.requests.length; i++)
            if (s.http.requests[i] == 'POST /api/v1/price-zones') i,
        ];
        expect(posted, hasLength(2));
        final last = s.http.bodies['POST /api/v1/price-zones'] as Map;
        expect((last['code'], last['name']), ('3', 'East'));
        expect(find.text('2 price zones created'), findsOneWidget);
        expect(find.byKey(const ValueKey('imp-missing-zones')), findsNothing);
      });

      testWidgets('a zone that exists already does not stop the others', (
        tester,
      ) async {
        final s = zoneServer(['imports.admin', 'prices.write']);
        // Zone 2 was created by an earlier attempt whose answer never arrived.
        final post = s.http.routes['POST /api/v1/price-zones']!;
        post({'code': '2', 'name': 'South'});
        s.http.routes['GET /api/v1/price-zones'] = (_) => [
          {
            'id': 'z1',
            'code': '1',
            'name': 'North',
            'sort_order': 0,
            'default_multiplier': null,
            'default_rounding': null,
          },
        ];
        await pump(tester, s, picked: _xlsx, home: const ImportsPage());
        await toZoneCheck(tester);
        await tester.tap(find.byKey(const ValueKey('imp-create-zones')));
        await tester.pumpAndSettle();
        await tester.enterText(
          find.byKey(const ValueKey('imp-zone-name-3')),
          'East',
        );
        await tester.pump();
        await tester.tap(find.byKey(const ValueKey('imp-zones-create')));
        await tester.pumpAndSettle();
        expect(s.count('POST /api/v1/price-zones'), 2);
        expect((s.http.bodies['POST /api/v1/price-zones'] as Map)['code'], '3');
        expect(find.text('2 price zones created'), findsOneWidget);
      });

      testWidgets('the dialog stays open while it saves', (tester) async {
        final s = zoneServer(['imports.admin', 'prices.write']);
        final post = s.http.routes['POST /api/v1/price-zones']!;
        final gate = Completer<void>();
        s.http.routes['POST /api/v1/price-zones'] = (b) async {
          await gate.future;
          return post(b);
        };
        await pump(tester, s, picked: _xlsx, home: const ImportsPage());
        await toZoneCheck(tester);
        await tester.tap(find.byKey(const ValueKey('imp-create-zones')));
        await tester.pumpAndSettle();
        await tester.enterText(
          find.byKey(const ValueKey('imp-zone-name-3')),
          'East',
        );
        await tester.pump();
        await tester.tap(find.byKey(const ValueKey('imp-zones-create')));
        await tester.pump();
        // Neither the barrier nor Back closes it: the zones it creates must reach the panel.
        await tester.tapAt(const Offset(5, 5));
        await tester.pump();
        await tester.binding.handlePopRoute();
        await tester.pump(const Duration(seconds: 1));
        expect(find.byType(CreateZonesDialog), findsOneWidget);
        gate.complete();
        await tester.pumpAndSettle();
        expect(find.byType(CreateZonesDialog), findsNothing);
        expect(s.count('POST /api/v1/price-zones'), 2);
        expect(find.byKey(const ValueKey('imp-missing-zones')), findsNothing);
      });

      testWidgets('a cut-off list of codes is said, even with none missing', (
        tester,
      ) async {
        final s = zoneServer(['imports.admin', 'prices.write']);
        s.http.routes['GET /api/v1/imports/files/f1/values'] = (_) => {
          'values': [
            {'value': '1', 'label': 'North', 'rows': 4},
          ],
          'truncated': true,
        };
        await pump(tester, s, picked: _xlsx, home: const ImportsPage());
        await toZoneCheck(tester);
        expect(
          find.textContaining('more than 500 different zone codes'),
          findsOneWidget,
        );
        expect(find.byKey(const ValueKey('imp-create-zones')), findsNothing);
      });

      testWidgets('without prices.write the panel says who can create them', (
        tester,
      ) async {
        await pump(tester, zoneServer(['imports.admin']), picked: _xlsx);
        await toZoneCheck(tester);
        expect(find.byKey(const ValueKey('imp-missing-zones')), findsOneWidget);
        expect(find.byKey(const ValueKey('imp-create-zones')), findsNothing);
        expect(
          find.textContaining('Administration → Price zones'),
          findsOneWidget,
        );
      });
    });

    testWidgets('a field chosen twice blocks the check', (tester) async {
      await pump(tester, ImportsServer(), picked: _xlsx);
      await toColumns(tester);
      expect(enabled(tester, checkButton()), isTrue);
      await setField(tester, 1, 'name', 'code (Key) *');
      expect(
        find.text('The field code is chosen for more than one column.'),
        findsWidgets,
      );
      expect(checkButton(), findsNothing);
      await setField(tester, 1, 'code', 'Ignore');
      expect(checkButton(), findsOneWidget);
    });

    testWidgets('unmapped fields are listed', (tester) async {
      await pump(
        tester,
        ImportsServer(preview: () => previewJson(columns: ['code', 'x'])),
        picked: _xlsx,
      );
      await toColumns(tester);
      expect(find.text('Needed to create new records: name'), findsOneWidget);
      expect(find.text('Fields without a column: name, city'), findsOneWidget);
    });

    testWidgets('a mapping is saved, replaced after confirmation and deleted', (
      tester,
    ) async {
      final s = ImportsServer(
        saved: [
          mappingJson('m1', 'Dutch', {
            'code': 'code',
            'name': 'name',
            'city': 'city',
          }),
        ],
      );
      await pump(tester, s, picked: _xlsx);
      await toColumns(tester);
      await tester.tap(find.byKey(const ValueKey('imp-save-mapping')));
      await tester.pumpAndSettle();
      // A new name: saved at once.
      await tester.enterText(
        find.byKey(const ValueKey('imp-mapping-name')),
        'Mine',
      );
      await tester.tap(find.byKey(const ValueKey('imp-mapping-name-ok')));
      await tester.pumpAndSettle();
      expect(s.count('PUT /api/v1/imports/mappings'), 1);
      expect(s.http.bodies['PUT /api/v1/imports/mappings'], {
        'supports_transforms': true,
        'name': 'Mine',
        'entity': 'customers',
        'columns': [
          {'column': 'code', 'field': 'code'},
          {'column': 'name', 'field': 'name'},
          {'column': 'city', 'field': 'city'},
        ],
        // Sent as they are, so that saving resets what an earlier save stored.
        'filters': <Object?>[],
        'on_duplicate': 'error',
        'match_on': 'key',
      });
      expect(find.text('Mapping Mine saved'), findsOneWidget);
      // The same name as a saved one: asks first.
      await tester.tap(find.byKey(const ValueKey('imp-save-mapping')));
      await tester.pumpAndSettle();
      await tester.enterText(
        find.byKey(const ValueKey('imp-mapping-name')),
        'Dutch',
      );
      await tester.tap(find.byKey(const ValueKey('imp-mapping-name-ok')));
      await tester.pumpAndSettle();
      expect(find.text('Replace the mapping?'), findsOneWidget);
      expect(s.count('PUT /api/v1/imports/mappings'), 1);
      await tester.tap(find.byKey(const ValueKey('imp-overwrite-confirm')));
      await tester.pumpAndSettle();
      expect(s.count('PUT /api/v1/imports/mappings'), 2);
      // Cancelling the question saves nothing.
      await tester.tap(find.byKey(const ValueKey('imp-save-mapping')));
      await tester.pumpAndSettle();
      await tester.enterText(
        find.byKey(const ValueKey('imp-mapping-name')),
        'Dutch',
      );
      await tester.tap(find.byKey(const ValueKey('imp-mapping-name-ok')));
      await tester.pumpAndSettle();
      await tapText(tester, 'Cancel');
      expect(s.count('PUT /api/v1/imports/mappings'), 2);
      // Delete from the list of saved mappings.
      await tester.tap(find.byKey(const ValueKey('imp-saved-mappings')));
      await tester.pumpAndSettle();
      expect(find.byTooltip('Delete mapping Dutch'), findsOneWidget);
      await tester.tap(find.byTooltip('Delete mapping Dutch'));
      await tester.pumpAndSettle();
      await tester.tap(
        find.byKey(const ValueKey('imp-delete-mapping-confirm')),
      );
      await tester.pumpAndSettle();
      expect(s.count('DELETE /api/v1/imports/mappings/m1'), 1);
      // Snack bars queue: the earlier ones have to go first.
      await tester.pump(const Duration(seconds: 12));
      await tester.pumpAndSettle();
      expect(find.text('Mapping Dutch deleted'), findsOneWidget);
    });

    testWidgets('another saved mapping can be taken from the list', (
      tester,
    ) async {
      final s = ImportsServer(
        saved: [
          mappingJson('m5', 'Cities', {'code': 'code', 'city': 'name'}),
        ],
        preview: () => previewJson(columns: ['code', 'city', 'name']),
      );
      s.http.routes['GET /api/v1/imports/mappings'] = (_) => [
        mappingJson('m5', 'Cities', {'code': 'code', 'city': 'name'}),
      ];
      await pump(tester, s, picked: _xlsx);
      await toColumns(tester);
      // 'Cities' covers code and city, so it was proposed: city -> name, name ignored.
      expect(find.byKey(const ValueKey('imp-field-1-name')), findsOneWidget);
      await setField(tester, 1, 'name', 'city');
      expect(find.byKey(const ValueKey('imp-field-1-city')), findsOneWidget);
      await tester.tap(find.byKey(const ValueKey('imp-saved-mappings')));
      await tester.pumpAndSettle();
      await tester.tap(find.byKey(const ValueKey('imp-mapping-Cities')));
      await tester.pumpAndSettle();
      expect(find.byKey(const ValueKey('imp-field-1-name')), findsOneWidget);
    });
  });

  group('skipping rows and duplicate keys', () {
    Map<String, Object?> cityValues(Object? _) => {
      'values': [
        {'value': 'Gent', 'label': null, 'rows': 1},
        {'value': 'Luik', 'label': null, 'rows': 1},
      ],
      'truncated': false,
    };

    Future<void> addCondition(
      WidgetTester tester, {
      required String column,
      String op = 'is',
      String? typed,
      String? choose,
    }) async {
      await tester.tap(find.byKey(const ValueKey('imp-add-filter')));
      await tester.pumpAndSettle();
      await tester.tap(find.byKey(const ValueKey('imp-filter-column')));
      await tester.pumpAndSettle();
      await tapText(tester, column);
      if (op != 'is') {
        await tester.tap(find.byKey(const ValueKey('imp-filter-op')));
        await tester.pumpAndSettle();
        await tapText(tester, op);
      }
      if (typed != null) {
        await tester.tap(find.byKey(const ValueKey('imp-filter-value')));
        await tester.pumpAndSettle();
        await tester.enterText(
          find.byKey(const ValueKey('imp-filter-value')),
          typed,
        );
        await tester.pumpAndSettle();
      }
      if (choose != null) await tapText(tester, choose);
      await tester.tap(find.byKey(const ValueKey('imp-filter-ok')));
      await tester.pumpAndSettle();
    }

    Future<void> chooseRule(WidgetTester tester, String label) async {
      await tester.tap(find.byType(DropdownButtonFormField<OnDuplicate>));
      await tester.pumpAndSettle();
      await tapText(tester, label);
    }

    testWidgets(
      'conditions offer the values of the file, are removed and sent',
      (tester) async {
        final s = ImportsServer();
        s.http.routes['GET /api/v1/imports/files/f1/values'] = cityValues;
        await pump(tester, s, picked: _xlsx);
        await toColumns(tester);
        expect(find.text('Skip rows'), findsOneWidget);
        expect(
          find.text(
            'Rows where any condition holds are left out of the check and the import.',
          ),
          findsOneWidget,
        );

        await tester.tap(find.byKey(const ValueKey('imp-add-filter')));
        await tester.pumpAndSettle();
        await tester.tap(find.byKey(const ValueKey('imp-filter-column')));
        await tester.pumpAndSettle();
        await tapText(tester, 'city');
        // Nothing typed yet: no value, no condition.
        expect(
          tester
              .widget<FilledButton>(find.byKey(const ValueKey('imp-filter-ok')))
              .onPressed,
          isNull,
        );
        // The preview behind the dialog shows the cells too: count what the field adds.
        int shown(String v) => tester.widgetList(find.text(v)).length;
        final (gent, luik) = (shown('Gent'), shown('Luik'));
        await tester.tap(find.byKey(const ValueKey('imp-filter-value')));
        await tester.pumpAndSettle();
        // The values of the chosen column are offered.
        expect(shown('Gent'), gent + 1);
        expect(shown('Luik'), luik + 1);
        expect(s.http.queries.last['column'], 'city');
        await tester.enterText(
          find.byKey(const ValueKey('imp-filter-value')),
          'lu',
        );
        await tester.pumpAndSettle();
        expect(shown('Gent'), gent);
        expect(shown('Luik'), luik + 1);
        await tapText(tester, 'Luik');
        await tester.tap(find.byKey(const ValueKey('imp-filter-ok')));
        await tester.pumpAndSettle();
        expect(find.text('city is Luik'), findsOneWidget);

        // An empty check takes no value.
        await tester.tap(find.byKey(const ValueKey('imp-add-filter')));
        await tester.pumpAndSettle();
        await tester.tap(find.byKey(const ValueKey('imp-filter-op')));
        await tester.pumpAndSettle();
        await tapText(tester, 'is empty');
        expect(find.byKey(const ValueKey('imp-filter-value')), findsNothing);
        await tester.tap(find.byKey(const ValueKey('imp-filter-column')));
        await tester.pumpAndSettle();
        await tapText(tester, 'name');
        await tester.tap(find.byKey(const ValueKey('imp-filter-ok')));
        await tester.pumpAndSettle();
        expect(find.text('name is empty'), findsOneWidget);

        await tester.tap(find.byTooltip('Remove the condition on city'));
        await tester.pumpAndSettle();
        expect(find.text('city is Luik'), findsNothing);
        await chooseRule(tester, 'Use the last row');

        await tester.tap(checkButton());
        await tester.pumpAndSettle();
        expect(s.jobBody['filters'], [
          {'column': 'name', 'op': 'empty'},
        ]);
        expect(s.jobBody['on_duplicate'], 'last');
      },
    );

    testWidgets('a changed condition or rule makes the check outdated', (
      tester,
    ) async {
      final s = ImportsServer();
      s.http.routes['GET /api/v1/imports/files/f1/values'] = cityValues;
      await pump(tester, s, picked: _xlsx);
      await toColumns(tester);
      await tester.tap(checkButton());
      await tester.pumpAndSettle();
      expect(s.jobBody.containsKey('filters'), isFalse);
      expect(s.jobBody.containsKey('on_duplicate'), isFalse);
      expect(enabled(tester, applyButton()), isTrue);
      await addCondition(tester, column: 'city', typed: 'Ge', choose: 'Gent');
      expect(find.text('city is Gent'), findsOneWidget);
      expect(enabled(tester, applyButton()), isFalse);
      await tester.tap(find.byKey(const ValueKey('imp-filter-remove-0')));
      await tester.pumpAndSettle();
      expect(enabled(tester, applyButton()), isTrue);
      await chooseRule(tester, 'Use the first row');
      expect(enabled(tester, applyButton()), isFalse);
      await chooseRule(tester, 'Report as error');
      expect(enabled(tester, applyButton()), isTrue);
    });

    testWidgets('the value follows the condition as the op changes', (
      tester,
    ) async {
      final s = ImportsServer();
      s.http.routes['GET /api/v1/imports/files/f1/values'] = cityValues;
      await pump(tester, s, picked: _xlsx);
      await toColumns(tester);
      Future<void> chooseOp(String label) async {
        await tester.tap(find.byKey(const ValueKey('imp-filter-op')));
        await tester.pumpAndSettle();
        await tapText(tester, label);
      }

      String shownValue() => tester
          .widget<TextField>(find.byKey(const ValueKey('imp-filter-value')))
          .controller!
          .text;
      bool okEnabled() =>
          tester
              .widget<FilledButton>(find.byKey(const ValueKey('imp-filter-ok')))
              .onPressed !=
          null;

      await tester.tap(find.byKey(const ValueKey('imp-add-filter')));
      await tester.pumpAndSettle();
      await tester.tap(find.byKey(const ValueKey('imp-filter-column')));
      await tester.pumpAndSettle();
      await tapText(tester, 'city');
      await tester.enterText(
        find.byKey(const ValueKey('imp-filter-value')),
        'Gent',
      );
      await tester.pumpAndSettle();
      // Away to an op without a value and back: the field comes back empty, and so does the
      // value that would be saved.
      await chooseOp('is empty');
      expect(find.byKey(const ValueKey('imp-filter-value')), findsNothing);
      expect(okEnabled(), isTrue);
      await chooseOp('is not');
      expect(shownValue(), '');
      expect(okEnabled(), isFalse);
      // Between is and is not the typed value stays.
      await tester.enterText(
        find.byKey(const ValueKey('imp-filter-value')),
        'Luik',
      );
      await tester.pumpAndSettle();
      await chooseOp('is');
      expect(shownValue(), 'Luik');
      await chooseOp('is not');
      expect(shownValue(), 'Luik');
      await tester.tap(find.byKey(const ValueKey('imp-filter-ok')));
      await tester.pumpAndSettle();
      expect(find.text('city is not Luik'), findsOneWidget);
    });

    testWidgets(
      'a chosen condition on a column another sheet lacks blocks the check',
      (tester) async {
        var columns = ['code', 'name', 'city'];
        final s = ImportsServer(preview: () => previewJson(columns: columns));
        s.http.routes['GET /api/v1/imports/files/f1/values'] = cityValues;
        await pump(tester, s, picked: _xlsx);
        await toColumns(tester);
        await addCondition(tester, column: 'city', typed: 'Ge', choose: 'Gent');
        await addCondition(tester, column: 'name', op: 'is empty');
        expect(checkButton(), findsOneWidget);

        columns = ['code', 'name'];
        await tester.tap(
          find.widgetWithText(DropdownButtonFormField<String>, 'Sheet'),
        );
        await tester.pumpAndSettle();
        await tapText(tester, 'Data');
        // Both stay; the one on the missing column is marked and blocks the check.
        expect(find.text('city is Gent'), findsOneWidget);
        expect(find.text('name is empty'), findsOneWidget);
        expect(
          find.byKey(const ValueKey('imp-filter-stale-0')),
          findsOneWidget,
        );
        expect(find.byKey(const ValueKey('imp-filter-stale-1')), findsNothing);
        expect(
          find.text(
            'The file has no column city here: remove this condition before '
            'the check.',
          ),
          findsWidgets,
        );
        expect(checkButton(), findsNothing);

        await tester.tap(find.byKey(const ValueKey('imp-filter-remove-0')));
        await tester.pumpAndSettle();
        expect(find.text('name is empty'), findsOneWidget);
        await tester.tap(checkButton());
        await tester.pumpAndSettle();
        expect(s.jobBody['filters'], [
          {'column': 'name', 'op': 'empty'},
        ]);
      },
    );

    testWidgets('a mapping is saved with its conditions and restores them', (
      tester,
    ) async {
      final saved = {
        ...mappingJson('m1', 'Filtered', {
          'code': 'code',
          'name': 'name',
          'city': 'city',
        }),
        'filters': [
          {'column': 'City', 'op': 'equals', 'value': 'Gent'},
          // The file has no such column: not taken.
          {'column': 'gone', 'op': 'not_empty'},
        ],
        'on_duplicate': 'first',
      };
      final s = ImportsServer(saved: [saved]);
      s.http.routes['GET /api/v1/imports/files/f1/values'] = cityValues;
      await pump(tester, s, picked: _xlsx);
      await toColumns(tester);
      expect(find.text('City is Gent'), findsOneWidget);
      expect(find.textContaining('gone'), findsNothing);
      expect(
        find.byKey(const ValueKey('imp-on-duplicate-first')),
        findsOneWidget,
      );

      await addCondition(tester, column: 'name', op: 'is not empty');
      await chooseRule(tester, 'Use the last row');
      await tester.tap(find.byKey(const ValueKey('imp-save-mapping')));
      await tester.pumpAndSettle();
      await tester.enterText(
        find.byKey(const ValueKey('imp-mapping-name')),
        'Mine',
      );
      await tester.tap(find.byKey(const ValueKey('imp-mapping-name-ok')));
      await tester.pumpAndSettle();
      final body = s.http.bodies['PUT /api/v1/imports/mappings'] as Map;
      expect(body['filters'], [
        {'column': 'City', 'op': 'equals', 'value': 'Gent'},
        {'column': 'name', 'op': 'not_empty'},
      ]);
      expect(body['on_duplicate'], 'last');

      // Taking the saved mapping again brings its own conditions back.
      await tester.tap(find.byKey(const ValueKey('imp-saved-mappings')));
      await tester.pumpAndSettle();
      await tester.tap(find.byKey(const ValueKey('imp-mapping-Filtered')));
      await tester.pumpAndSettle();
      expect(find.text('City is Gent'), findsOneWidget);
      expect(find.text('name is not empty'), findsNothing);
      expect(
        find.byKey(const ValueKey('imp-on-duplicate-first')),
        findsOneWidget,
      );
    });

    testWidgets('skipped rows are counted in the result', (tester) async {
      await pump(
        tester,
        ImportsServer(
          dryRun: () => {...jobJson(created: 2, unchanged: 1), 'skipped': 7},
        ),
        picked: _xlsx,
      );
      await toColumns(tester);
      await tester.tap(checkButton());
      await tester.pumpAndSettle();
      expect(find.text('Rows skipped'), findsOneWidget);
      expect(find.text('7'), findsOneWidget);
    });

    testWidgets('without skipped rows there is no such line', (tester) async {
      await pump(tester, ImportsServer(), picked: _xlsx);
      await toColumns(tester);
      await tester.tap(checkButton());
      await tester.pumpAndSettle();
      expect(find.text('Rows skipped'), findsNothing);
    });
  });

  group('check and import', () {
    testWidgets('identity mapping sends no columns', (tester) async {
      final s = ImportsServer();
      await pump(tester, s, picked: _xlsx);
      await toColumns(tester);
      await tester.tap(checkButton());
      await tester.pumpAndSettle();
      expect(s.jobBody, {
        'file_id': 'f1',
        'entity': 'customers',
        'sheet': 'Sheet1',
        'dry_run': true,
      });
      expect(s.jobBody.containsKey('columns'), isFalse);
    });

    testWidgets('renamed or ignored columns are sent as pairs', (tester) async {
      final s = ImportsServer(
        preview: () => previewJson(columns: ['Kode', 'name', 'extra']),
      );
      await pump(tester, s, picked: _xlsx);
      await toColumns(tester);
      await setField(tester, 0, null, 'code (Key) *');
      await tester.tap(checkButton());
      await tester.pumpAndSettle();
      expect(s.jobBody['columns'], [
        {'column': 'Kode', 'field': 'code'},
        {'column': 'name', 'field': 'name'},
      ]);
    });

    testWidgets('a dry run with errors lists them and keeps Apply disabled', (
      tester,
    ) async {
      final s = ImportsServer(
        dryRun: () => jobJson(
          errorCount: 2,
          errors: [
            {'row': 3, 'column': 'name', 'message': 'Name is required'},
            {'row': 5, 'message': 'Duplicate code'},
          ],
        ),
      );
      await pump(tester, s, picked: _xlsx);
      await toColumns(tester);
      await tester.tap(checkButton());
      await tester.pumpAndSettle();
      expect(find.text('Done with 2 errors'), findsOneWidget);
      expect(
        find.text('2 problems found. Nothing has been imported.'),
        findsOneWidget,
      );
      expect(find.text('Name is required'), findsOneWidget);
      expect(find.text('Row 3, column name'), findsOneWidget);
      expect(find.text('Row 5'), findsOneWidget);
      expect(enabled(tester, applyButton()), isFalse);
    });

    testWidgets('a refused value can be left empty or its row left out', (
      tester,
    ) async {
      final s = ImportsServer(
        dryRun: () => jobJson(
          errorCount: 1,
          errors: [
            {
              'row': 3,
              'column': 'city',
              'message': 'bad',
              'file_column': 'city',
              'value': 'Gent',
            },
          ],
        ),
      );
      await pump(tester, s, picked: _xlsx);
      await toColumns(tester);
      await tester.tap(checkButton());
      await tester.pumpAndSettle();
      final blank = find.byKey(const ValueKey('imp-blank-value-3-city'));
      await tester.tap(blank);
      await tester.pumpAndSettle();
      expect(tester.widget<TextButton>(blank).onPressed, isNull);
      final leave = find.byKey(const ValueKey('imp-leave-row-3-city'));
      await tester.tap(leave);
      await tester.pumpAndSettle();
      expect(tester.widget<TextButton>(leave).onPressed, isNull);
      expect(find.text('city is Gent'), findsOneWidget);
      await tester.tap(checkButton());
      await tester.pumpAndSettle();
      expect(s.jobBody['filters'], [
        {'column': 'city', 'op': 'equals', 'value': 'Gent'},
      ]);
      final city = (s.jobBody['columns'] as List).firstWhere(
        (c) => (c as Map)['column'] == 'city',
      );
      expect((city as Map)['translate'], {
        'values': [
          {'from': 'Gent', 'to': ''},
        ],
        'otherwise': 'keep',
      });
    });

    testWidgets('the error report is downloaded through the saver', (
      tester,
    ) async {
      String? name;
      String? text;
      final s = ImportsServer(
        dryRun: () => jobJson(
          errorCount: 250,
          errors: [
            for (var i = 1; i <= 100; i++) {'row': i, 'message': 'Bad $i'},
          ],
        ),
      );
      await pump(
        tester,
        s,
        picked: _xlsx,
        saver: (n, b) async {
          name = n;
          text = utf8.decode(b);
          return true;
        },
      );
      await toColumns(tester);
      await tester.tap(checkButton());
      await tester.pumpAndSettle();
      expect(
        find.text(
          'Showing the first 100 of 250 problems. The error report lists the same problems. A file with very many problems lists only the first ones: fix these and check again.',
        ),
        findsOneWidget,
      );
      await tester.tap(find.byKey(const ValueKey('imp-download-errors')));
      await tester.pumpAndSettle();
      expect(s.count('GET /api/v1/imports/jobs/j1/errors'), 1);
      expect(name, 'import-errors-j1.csv');
      expect(text, contains('3,code,Bad'));
      expect(find.text('Saved import-errors-j1.csv'), findsOneWidget);
    });

    testWidgets('a clean check shows the counts and enables Apply', (
      tester,
    ) async {
      await pump(
        tester,
        ImportsServer(
          dryRun: () => jobJson(created: 40, updated: 50, unchanged: 60),
        ),
        picked: _xlsx,
      );
      await toColumns(tester);
      await tester.tap(checkButton());
      await tester.pumpAndSettle();
      expect(
        find.text('No problems found. Nothing has been imported yet.'),
        findsOneWidget,
      );
      expect(find.text('To create'), findsOneWidget);
      expect(find.text('40'), findsOneWidget);
      expect(find.text('50'), findsOneWidget);
      expect(find.text('60'), findsOneWidget);
      expect(enabled(tester, applyButton()), isTrue);
    });

    testWidgets('changing the mapping after a check disables Apply again', (
      tester,
    ) async {
      await pump(tester, ImportsServer(), picked: _xlsx);
      await toColumns(tester);
      await tester.tap(checkButton());
      await tester.pumpAndSettle();
      expect(enabled(tester, applyButton()), isTrue);
      await setField(tester, 2, 'city', 'Ignore');
      expect(enabled(tester, applyButton()), isFalse);
      expect(find.textContaining('changed after this check'), findsOneWidget);
      // Back to what was checked: the check holds again.
      await setField(tester, 2, null, 'city');
      expect(enabled(tester, applyButton()), isTrue);
      expect(find.textContaining('changed after this check'), findsNothing);
    });

    testWidgets('another sheet or entity invalidates the check too', (
      tester,
    ) async {
      await pump(tester, ImportsServer(), picked: _xlsx);
      await toColumns(tester);
      await tester.tap(checkButton());
      await tester.pumpAndSettle();
      await tester.tap(
        find.widgetWithText(DropdownButtonFormField<String>, 'Sheet'),
      );
      await tester.pumpAndSettle();
      await tapText(tester, 'Data');
      expect(find.byKey(const ValueKey('imp-apply')), findsNothing);
    });

    testWidgets('apply asks first, imports and shows the result', (
      tester,
    ) async {
      final s = ImportsServer();
      await pump(tester, s, picked: _xlsx);
      await toColumns(tester);
      await tester.tap(checkButton());
      await tester.pumpAndSettle();
      await tester.tap(applyButton());
      await tester.pumpAndSettle();
      expect(find.text('Import Customers?'), findsOneWidget);
      expect(
        find.text('2 will be created and 1 updated. This changes data.'),
        findsOneWidget,
      );
      await tester.tap(find.byKey(const ValueKey('imp-apply-confirm')));
      await tester.pumpAndSettle();
      expect(s.jobBody['dry_run'], false);
      expect(find.text('Import complete'), findsOneWidget);
      expect(find.text('Created'), findsOneWidget);
      expect(find.byKey(const ValueKey('imp-another')), findsOneWidget);
      // Import another file starts over.
      await tester.tap(find.byKey(const ValueKey('imp-another')));
      await tester.pumpAndSettle();
      expect(find.byKey(const ValueKey('imp-preview')), findsNothing);
      expect(find.byKey(const ValueKey('imp-choose-file')), findsOneWidget);
    });

    testWidgets('declining the question writes nothing', (tester) async {
      final s = ImportsServer();
      await pump(tester, s, picked: _xlsx);
      await toColumns(tester);
      await tester.tap(checkButton());
      await tester.pumpAndSettle();
      await tester.tap(applyButton());
      await tester.pumpAndSettle();
      await tapText(tester, 'Cancel');
      expect(
        s.http.bodies['POST /api/v1/imports/jobs'],
        containsPair('dry_run', true),
      );
      expect(enabled(tester, applyButton()), isTrue);
    });

    testWidgets('a failed request shows the server message', (tester) async {
      final s = ImportsServer(
        dryRun: () => const FakeStatus(422, {
          'error': 'invalid',
          'message': 'Unknown sheet "x". Sheets: A, B',
        }),
      );
      await pump(tester, s, picked: _xlsx);
      await toColumns(tester);
      await tester.tap(checkButton());
      await tester.pumpAndSettle();
      expect(find.textContaining('Unknown sheet'), findsOneWidget);
      expect(enabled(tester, checkButton()), isTrue);
    });

    testWidgets('a failed job shows its message', (tester) async {
      final s = ImportsServer(
        dryRun: () =>
            jobJson(status: 'failed', message: 'The file could not be read'),
      );
      await pump(tester, s, picked: _xlsx);
      await toColumns(tester);
      await tester.tap(checkButton());
      await tester.pumpAndSettle();
      expect(find.text('Failed'), findsOneWidget);
      expect(find.text('The file could not be read'), findsOneWidget);
      expect(enabled(tester, applyButton()), isFalse);
    });

    testWidgets('a background job is polled until it is done', (tester) async {
      var polls = 0;
      final s = ImportsServer(
        dryRun: () => const FakeStatus(202, {
          'id': 'j1',
          'status': 'queued',
          'dry_run': true,
          'entity': 'customers',
          'filename': 'big.xlsx',
          'format': 'xlsx',
          'created': 0,
          'updated': 0,
          'unchanged': 0,
          'error_count': 0,
          'errors': <Object?>[],
          'processed_rows': 0,
          'total_rows': 0,
          'created_at': '2026-11-10T09:30:00Z',
        }),
        jobGet: () {
          polls++;
          return switch (polls) {
            1 => jobJson(
              status: 'running',
              phase: 'validating',
              processed: 50,
              total: 100,
            ),
            2 => jobJson(
              status: 'running',
              phase: 'writing',
              processed: 90,
              total: 100,
            ),
            _ => jobJson(created: 7),
          };
        },
      );
      await pump(tester, s, picked: _xlsx);
      await toColumns(tester);
      await tester.tap(checkButton());
      await settle(tester);
      expect(find.text('Queued'), findsWidgets);
      expect(find.byKey(const ValueKey('imp-cancel-job')), findsOneWidget);
      expect(find.textContaining('leave this page'), findsOneWidget);
      expect(s.count('GET /api/v1/imports/jobs/j1'), 0);
      // Nothing is asked before the interval has passed.
      await tester.pump(const Duration(seconds: 1));
      expect(s.count('GET /api/v1/imports/jobs/j1'), 0);
      await tester.pump(const Duration(seconds: 1));
      await settle(tester);
      expect(s.count('GET /api/v1/imports/jobs/j1'), 1);
      expect(find.text('Validating the rows, 50 of 100 rows'), findsOneWidget);
      expect(find.byKey(const ValueKey('imp-cancel-job')), findsNothing);
      final bar = tester.widget<LinearProgressIndicator>(
        find.byType(LinearProgressIndicator).first,
      );
      expect(bar.value, 0.5);
      expect(enabled(tester, checkButton()), isFalse);
      await tester.pump(const Duration(seconds: 2));
      await settle(tester);
      expect(find.text('Writing the records, 90 of 100 rows'), findsOneWidget);
      await tester.pump(const Duration(seconds: 2));
      await settle(tester);
      expect(s.count('GET /api/v1/imports/jobs/j1'), 3);
      expect(find.text('Done'), findsOneWidget);
      expect(find.text('7'), findsOneWidget);
      expect(enabled(tester, applyButton()), isTrue);
      // Polling stopped.
      await tester.pump(const Duration(seconds: 10));
      expect(s.count('GET /api/v1/imports/jobs/j1'), 3);
    });

    testWidgets('leaving the page stops the polling', (tester) async {
      final s = ImportsServer(
        dryRun: () => const FakeStatus(202, {
          'id': 'j1',
          'status': 'queued',
          'dry_run': true,
          'entity': 'customers',
          'filename': 'big.xlsx',
          'format': 'xlsx',
          'created': 0,
          'updated': 0,
          'unchanged': 0,
          'error_count': 0,
          'errors': <Object?>[],
          'processed_rows': 0,
          'total_rows': 0,
          'created_at': '2026-11-10T09:30:00Z',
        }),
        jobGet: () => jobJson(status: 'running', phase: 'reading', total: 10),
      );
      await pump(tester, s, picked: _xlsx);
      await toColumns(tester);
      await tester.tap(checkButton());
      await settle(tester);
      await tester.pump(const Duration(seconds: 2));
      await settle(tester);
      expect(s.count('GET /api/v1/imports/jobs/j1'), 1);
      await tester.pumpWidget(const SizedBox());
      await tester.pump(const Duration(seconds: 10));
      expect(s.count('GET /api/v1/imports/jobs/j1'), 1);
    });

    testWidgets('a queued job warns when no worker has ever run', (
      tester,
    ) async {
      final s = ImportsServer(
        perms: ['imports.admin', 'users.admin'],
        dryRun: () => FakeStatus(202, jobJson(status: 'queued')),
      );
      s.http.routes['GET /api/v1/admin/worker'] = (_) => {
        'state': 'never_seen',
      };
      await pump(tester, s, picked: _xlsx, home: const ImportsPage());
      await toColumns(tester);
      await tester.tap(checkButton());
      await settle(tester);
      expect(
        find.textContaining(
          'No background worker is running, so this job will not start',
        ),
        findsOneWidget,
      );
    });

    testWidgets('a queued job can be cancelled', (tester) async {
      final s = ImportsServer(
        dryRun: () => const FakeStatus(202, {
          'id': 'j1',
          'status': 'queued',
          'dry_run': true,
          'entity': 'customers',
          'filename': 'big.xlsx',
          'format': 'xlsx',
          'created': 0,
          'updated': 0,
          'unchanged': 0,
          'error_count': 0,
          'errors': <Object?>[],
          'processed_rows': 0,
          'total_rows': 0,
          'created_at': '2026-11-10T09:30:00Z',
        }),
      );
      await pump(tester, s, picked: _xlsx);
      await toColumns(tester);
      await tester.tap(checkButton());
      await settle(tester);
      // It says what it waits for; without users.admin the worker's state is unknown.
      expect(
        tester.widget<Text>(find.byKey(const ValueKey('imp-queued-note'))).data,
        startsWith('Waiting for the background worker'),
      );
      expect(
        find.textContaining('No background worker is running'),
        findsNothing,
      );
      await tester.tap(find.byKey(const ValueKey('imp-cancel-job')));
      await settle(tester);
      expect(s.count('POST /api/v1/imports/jobs/j1/cancel'), 1);
      expect(find.text('Cancelled'), findsOneWidget);
      expect(find.byKey(const ValueKey('imp-cancel-job')), findsNothing);
      expect(enabled(tester, applyButton()), isFalse);
      // No more polling after the cancel.
      await tester.pump(const Duration(seconds: 10));
      expect(s.count('GET /api/v1/imports/jobs/j1'), 0);
      expect(enabled(tester, checkButton()), isTrue);
    });
  });

  group('history', () {
    Future<void> openHistory(WidgetTester tester) async {
      await tester.tap(find.text('History'));
      await tester.pumpAndSettle();
    }

    testWidgets('shows a loading state, then the empty state', (tester) async {
      final gate = Completer<void>();
      final s = ImportsServer();
      s.http.routes['GET /api/v1/imports/jobs'] = (_) async {
        await gate.future;
        return {'items': <Object?>[], 'total': 0};
      };
      await pump(tester, s);
      await tester.tap(find.text('History'));
      await tester.pump();
      await tester.pump();
      expect(find.byType(LinearProgressIndicator), findsOneWidget);
      gate.complete();
      await tester.pumpAndSettle();
      expect(find.text('No imports yet.'), findsOneWidget);
    });

    testWidgets('a failed load can be retried', (tester) async {
      var fail = true;
      final s = ImportsServer();
      s.http.routes['GET /api/v1/imports/jobs'] = (_) => fail
          ? const FakeStatus(500, {'error': 'x', 'message': 'Boom'})
          : {
              'items': [jobJson()],
              'total': 1,
            };
      await pump(tester, s);
      await openHistory(tester);
      expect(find.text('Boom'), findsOneWidget);
      fail = false;
      await tester.tap(find.byKey(const ValueKey('imp-history-retry')));
      await tester.pumpAndSettle();
      expect(find.text('Boom'), findsNothing);
      expect(find.text('klanten.xlsx'), findsOneWidget);
    });

    testWidgets('each status looks different and says what it is', (
      tester,
    ) async {
      final s = ImportsServer(
        history: () => {
          'total': 6,
          'items': [
            jobJson(id: 'a', status: 'queued', filename: 'a.xlsx'),
            jobJson(
              id: 'b',
              status: 'running',
              filename: 'b.xlsx',
              phase: 'writing',
              processed: 5,
              total: 10,
              dryRun: false,
            ),
            jobJson(
              id: 'c',
              filename: 'c.xlsx',
              created: 4,
              updated: 5,
              unchanged: 6,
            ),
            jobJson(id: 'd', filename: 'd.xlsx', errorCount: 2),
            jobJson(
              id: 'e',
              status: 'failed',
              filename: 'e.xlsx',
              message: 'Lost',
            ),
            jobJson(
              id: 'f',
              status: 'cancelled',
              filename: 'f.xlsx',
              by: null,
              dryRun: false,
            ),
          ],
        },
      );
      await pump(tester, s);
      await openHistory(tester);
      expect(find.text('Queued'), findsOneWidget);
      expect(find.text('Running'), findsOneWidget);
      expect(find.text('Done'), findsOneWidget);
      expect(find.text('Done with 2 errors'), findsOneWidget);
      expect(find.text('Failed'), findsOneWidget);
      expect(find.text('Cancelled'), findsOneWidget);
      expect(
        find.text('4 to create, 5 to update, 6 unchanged'),
        findsOneWidget,
      );
      expect(find.textContaining('Customers · Check only'), findsWidgets);
      expect(find.textContaining('By Ann Admin'), findsWidgets);
      expect(find.text('Writing the records, 5 of 10 rows'), findsOneWidget);
    });

    testWidgets('refreshes while a job is queued or running, then stops', (
      tester,
    ) async {
      var calls = 0;
      final s = ImportsServer(
        history: () {
          calls++;
          return {
            'total': 1,
            'items': [
              calls < 3
                  ? jobJson(status: 'running', phase: 'reading', total: 10)
                  : jobJson(),
            ],
          };
        },
      );
      await pump(tester, s);
      await openHistory(tester);
      expect(calls, 1);
      await tester.pump(const Duration(seconds: 3));
      await settle(tester);
      expect(calls, 2);
      await tester.pump(const Duration(seconds: 3));
      await settle(tester);
      expect(calls, 3);
      expect(find.text('Done'), findsOneWidget);
      await tester.pump(const Duration(seconds: 12));
      expect(calls, 3);
    });

    testWidgets('the detail shows the errors and downloads the report', (
      tester,
    ) async {
      String? name;
      final s = ImportsServer(
        history: () => {
          'total': 1,
          'items': [jobJson(errorCount: 1)],
        },
        jobGet: () => jobJson(
          errorCount: 1,
          errors: [
            {'row': 9, 'column': 'code', 'message': 'Code is empty'},
          ],
        ),
      );
      await pump(
        tester,
        s,
        saver: (n, b) async {
          name = n;
          return true;
        },
      );
      await openHistory(tester);
      await tester.tap(find.byKey(const ValueKey('imp-job-j1')));
      await tester.pumpAndSettle();
      expect(find.text('Import details'), findsOneWidget);
      expect(find.text('Code is empty'), findsOneWidget);
      expect(find.text('Row 9, column code'), findsOneWidget);
      await tester.tap(find.byKey(const ValueKey('imp-download-errors')));
      await tester.pumpAndSettle();
      expect(name, 'import-errors-j1.csv');
    });

    testWidgets(
      'the detail of a failed job shows why, a queued one can be cancelled',
      (tester) async {
        var status = 'failed';
        final s = ImportsServer(
          history: () => {
            'total': 1,
            'items': [jobJson(status: status)],
          },
          jobGet: () => jobJson(
            status: status,
            message: status == 'failed' ? 'Worker fault' : null,
          ),
        );
        await pump(tester, s);
        await openHistory(tester);
        await tester.tap(find.byKey(const ValueKey('imp-job-j1')));
        await tester.pumpAndSettle();
        expect(find.text('Worker fault'), findsOneWidget);
        await tapText(tester, 'Close');
        status = 'queued';
        await tester.tap(find.byKey(const ValueKey('imp-history-refresh')));
        await tester.pumpAndSettle();
        await tester.tap(find.byKey(const ValueKey('imp-job-j1')));
        await settle(tester);
        await tester.tap(find.byKey(const ValueKey('imp-cancel-job')));
        await settle(tester);
        expect(s.count('POST /api/v1/imports/jobs/j1/cancel'), 1);
        // Close the dialog: its own refresh timer ends with it.
        await tester.pumpWidget(const SizedBox());
        await tester.pump(const Duration(seconds: 10));
      },
    );

    testWidgets('long histories load successive pages, up to the last one', (
      tester,
    ) async {
      late ImportsServer s;
      s = ImportsServer(
        history: () {
          final offset = (s.http.queries.last['offset'] ?? 0) as int;
          // 251 jobs: five full pages, then the single remaining one.
          return {
            'total': 251,
            'items': offset >= 250
                ? [jobJson(id: 'h$offset')]
                : [for (var i = 0; i < 50; i++) jobJson(id: 'h${offset + i}')],
          };
        },
      );
      await pump(tester, s, picked: null);
      await openHistory(tester);
      expect(s.http.queries.last['limit'], 50);
      expect(s.http.queries.last['offset'], 0);
      final more = find.byKey(const ValueKey('imp-history-more'));
      // Past 200 jobs the button stays: the pages go on by offset.
      for (final offset in [50, 100, 150, 200, 250]) {
        // The list is lazy: scroll down to the button before tapping it.
        await tester.scrollUntilVisible(
          more,
          400,
          scrollable: find.byType(Scrollable).last,
        );
        await tester.tap(more);
        await tester.pumpAndSettle();
        expect(s.http.queries.last['offset'], offset);
        expect(s.http.queries.last['limit'], 50);
        expect(find.byKey(ValueKey('imp-job-h$offset')), findsOneWidget);
      }
      // The final page loaded.
      // At the very end of the (lazy) list, the button is gone: all 251 jobs are loaded.
      final list = tester.state<ScrollableState>(find.byType(Scrollable).last);
      list.position.jumpTo(list.position.maxScrollExtent);
      await tester.pumpAndSettle();
      expect(find.byKey(const ValueKey('imp-job-h250')), findsOneWidget);
      expect(more, findsNothing);
      // The earlier pages are still listed.
      list.position.jumpTo(0);
      await tester.pumpAndSettle();
      expect(find.byKey(const ValueKey('imp-job-h0')), findsOneWidget);
    });
  });

  group('races in the wizard', () {
    ({ProviderContainer container, FakeHttp http}) setup(
      Map<String, Object? Function(Object?)> routes,
    ) {
      final http = FakeHttp({
        'POST /api/v1/imports/files': (_) => fileJson(),
        'GET /api/v1/imports/files/f1/preview': (_) => previewJson(),
        'GET /api/v1/imports/mappings': (_) => <Object?>[],
        ...routes,
      });
      final container = ProviderContainer(
        overrides: [dioProvider.overrideWithValue(fakeDio(http))],
      );
      addTearDown(container.dispose);
      container.listen(importWizardProvider, (_, _) {});
      return (container: container, http: http);
    }

    final entity = ImportDescription.fromJson(_entityJson);
    Map<String, Object?> queued(String id, {bool dry = false}) => {
      ...jobJson(id: id, status: 'queued', dryRun: dry),
    };

    Future<void> ready(WidgetTester tester, ProviderContainer c) async {
      final w = c.read(importWizardProvider.notifier);
      unawaited(w.selectEntity(entity));
      await settle(tester);
      unawaited(w.upload(_xlsx));
      await settle(tester);
    }

    testWidgets('a check started during an import does not stop its polling', (
      tester,
    ) async {
      var polls = 0;
      final t = setup({
        'POST /api/v1/imports/jobs': (b) =>
            (b as Map)['dry_run'] == true ? jobJson(id: 'd1') : queued('a1'),
        'GET /api/v1/imports/jobs/a1': (_) {
          polls++;
          return jobJson(id: 'a1', dryRun: false, created: 2);
        },
      });
      final w = t.container.read(importWizardProvider.notifier);
      await ready(tester, t.container);
      unawaited(w.run(dryRun: true));
      await settle(tester);
      unawaited(w.run(dryRun: false));
      await settle(tester);
      expect(t.container.read(importWizardProvider).apply.job?.id, 'a1');
      // A new check while the import is queued.
      unawaited(w.run(dryRun: true));
      await settle(tester);
      await tester.pump(importPollInterval);
      await settle(tester);
      expect(polls, 1);
      expect(t.container.read(importWizardProvider).apply.job?.status, 'done');
    });

    testWidgets(
      'a poll that was on its way when the run was cleared is dropped',
      (tester) async {
        final gate = Completer<Object?>();
        final t = setup({
          'POST /api/v1/imports/jobs': (_) => queued('j1', dry: true),
          'GET /api/v1/imports/jobs/j1': (_) => gate.future,
        });
        final w = t.container.read(importWizardProvider.notifier);
        await ready(tester, t.container);
        unawaited(w.run(dryRun: true));
        await settle(tester);
        await tester.pump(importPollInterval);
        await settle(tester);
        expect(t.http.requests.last, 'GET /api/v1/imports/jobs/j1');
        w.reset();
        gate.complete(jobJson(created: 5));
        await settle(tester);
        expect(t.container.read(importWizardProvider).dry.job, isNull);
      },
    );

    testWidgets('a job created after the settings changed is not shown', (
      tester,
    ) async {
      final gate = Completer<Object?>();
      final t = setup({'POST /api/v1/imports/jobs': (_) => gate.future});
      final w = t.container.read(importWizardProvider.notifier);
      await ready(tester, t.container);
      unawaited(w.run(dryRun: true));
      await settle(tester);
      unawaited(w.selectSheet('Data'));
      await settle(tester);
      gate.complete(jobJson());
      await settle(tester);
      final s = t.container.read(importWizardProvider);
      expect(s.dry.job, isNull);
      expect(s.dry.starting, isFalse);
    });

    testWidgets('a cancel answer is not overwritten by a late poll', (
      tester,
    ) async {
      final gate = Completer<Object?>();
      final t = setup({
        'POST /api/v1/imports/jobs': (_) => queued('j1', dry: true),
        'GET /api/v1/imports/jobs/j1': (_) => gate.future,
        'POST /api/v1/imports/jobs/j1/cancel': (_) =>
            jobJson(status: 'cancelled'),
      });
      final w = t.container.read(importWizardProvider.notifier);
      await ready(tester, t.container);
      unawaited(w.run(dryRun: true));
      await settle(tester);
      await tester.pump(importPollInterval);
      await settle(tester);
      unawaited(w.cancel(dryRun: true));
      await settle(tester);
      gate.complete(queued('j1', dry: true));
      await settle(tester);
      expect(
        t.container.read(importWizardProvider).dry.job?.status,
        'cancelled',
      );
    });

    testWidgets(
      'saved mappings arriving late do not overwrite edited columns',
      (tester) async {
        final gate = Completer<Object?>();
        final t = setup({'GET /api/v1/imports/mappings': (_) => gate.future});
        final w = t.container.read(importWizardProvider.notifier);
        unawaited(w.selectEntity(entity));
        await settle(tester);
        unawaited(w.upload(_xlsx));
        await settle(tester);
        expect(t.container.read(importWizardProvider).fields, [
          'code',
          'name',
          'city',
        ]);
        w.setField(2, null);
        gate.complete([
          mappingJson('m1', 'Other', {'code': 'code', 'city': 'name'}),
        ]);
        await settle(tester);
        final s = t.container.read(importWizardProvider);
        expect(s.saved, hasLength(1));
        expect(s.fields, ['code', 'name', null]);
      },
    );

    testWidgets(
      'saved mappings arriving late keep the fixed values the person entered',
      (tester) async {
        final gate = Completer<Object?>();
        final t = setup({'GET /api/v1/imports/mappings': (_) => gate.future});
        final w = t.container.read(importWizardProvider.notifier);
        unawaited(w.selectEntity(entity));
        await settle(tester);
        unawaited(w.upload(_xlsx));
        await settle(tester);
        w.setFixed('city', 'Gent');
        gate.complete([
          {
            ...mappingJson('m1', 'Other', {'code': 'code'}),
            'columns': [
              {'column': 'code', 'field': 'code'},
              {'value': 'Brugge', 'field': 'city'},
            ],
          },
        ]);
        await settle(tester);
        final s = t.container.read(importWizardProvider);
        expect(s.saved, hasLength(1));
        expect(s.fixed, {'city': 'Gent'});
        expect(s.fields, ['code', 'name', 'city']);
      },
    );

    Map<String, Object?> matching(String matchOn) => {
      ...mappingJson('m1', 'Other', {'code': 'code', 'name': 'name'}),
      'match_on': matchOn,
    };

    testWidgets(
      'saved mappings arriving late keep the way to match the person chose',
      (tester) async {
        final gate = Completer<Object?>();
        final t = setup({'GET /api/v1/imports/mappings': (_) => gate.future});
        final w = t.container.read(importWizardProvider.notifier);
        unawaited(w.selectEntity(entity));
        await settle(tester);
        unawaited(w.upload(_xlsx));
        await settle(tester);
        w.setMatchOn(matchOnExternalId);
        gate.complete([matching('key')]);
        await settle(tester);
        final s = t.container.read(importWizardProvider);
        expect(s.saved, hasLength(1));
        expect(s.matchOn, matchOnExternalId);
      },
    );

    testWidgets('saved mappings arriving late bring their way to match', (
      tester,
    ) async {
      final gate = Completer<Object?>();
      final t = setup({'GET /api/v1/imports/mappings': (_) => gate.future});
      final w = t.container.read(importWizardProvider.notifier);
      unawaited(w.selectEntity(entity));
      await settle(tester);
      unawaited(w.upload(_xlsx));
      await settle(tester);
      gate.complete([matching('external_id')]);
      await settle(tester);
      final s = t.container.read(importWizardProvider);
      expect(s.proposedFrom, 'Other');
      expect(s.matchOn, matchOnExternalId);
    });

    testWidgets('a sheet no saved mapping fits matches on the key again', (
      tester,
    ) async {
      var columns = ['code', 'name', 'city'];
      final t = setup({
        'GET /api/v1/imports/mappings': (_) => [matching('external_id')],
        'GET /api/v1/imports/files/f1/preview': (_) =>
            previewJson(columns: columns),
      });
      final w = t.container.read(importWizardProvider.notifier);
      await ready(tester, t.container);
      expect(t.container.read(importWizardProvider).matchOn, matchOnExternalId);
      columns = ['nr', 'naam'];
      unawaited(w.selectSheet('Data'));
      await settle(tester);
      var s = t.container.read(importWizardProvider);
      expect(s.proposedFrom, isNull);
      expect(s.matchOn, matchOnKey);
      // Back on a sheet the mapping fits: its way to match comes back.
      columns = ['code', 'name', 'city'];
      unawaited(w.selectSheet('Sheet1'));
      await settle(tester);
      s = t.container.read(importWizardProvider);
      expect(s.proposedFrom, 'Other');
      expect(s.matchOn, matchOnExternalId);
    });

    testWidgets('a chosen way to match survives another sheet', (tester) async {
      var columns = ['code', 'name', 'city'];
      final t = setup({
        'GET /api/v1/imports/files/f1/preview': (_) =>
            previewJson(columns: columns),
      });
      final w = t.container.read(importWizardProvider.notifier);
      await ready(tester, t.container);
      w.setMatchOn(matchOnExternalId);
      columns = ['code', 'name'];
      unawaited(w.selectSheet('Data'));
      await settle(tester);
      expect(t.container.read(importWizardProvider).matchOn, matchOnExternalId);
    });

    testWidgets(
      'conditions the person chose stay on another sheet, marked when their column is gone',
      (tester) async {
        var columns = ['code', 'name', 'city'];
        final t = setup({
          'GET /api/v1/imports/files/f1/preview': (_) =>
              previewJson(columns: columns),
        });
        final w = t.container.read(importWizardProvider.notifier);
        await ready(tester, t.container);
        w.addFilter(rowFilter('city', FilterOp.equals, 'Gent'));
        w.addFilter(rowFilter('Name', FilterOp.empty));
        expect(t.container.read(importWizardProvider).mappingOk, isTrue);
        columns = ['code', 'name'];
        unawaited(w.selectSheet('Data'));
        await settle(tester);
        var s = t.container.read(importWizardProvider);
        expect(s.filters.map((f) => f.column), ['city', 'Name']);
        expect(s.staleFilters.map((f) => f.column), ['city']);
        expect(s.check!.blocked, isFalse);
        expect(s.mappingOk, isFalse);
        // A run is not started while it would be refused.
        await w.run(dryRun: true);
        expect(t.http.requests, isNot(contains('POST /api/v1/imports/jobs')));
        w.removeFilter(0);
        s = t.container.read(importWizardProvider);
        expect(s.staleFilters, isEmpty);
        expect(s.mappingOk, isTrue);
      },
    );

    testWidgets(
      'proposed conditions are replaced by those of the next proposal',
      (tester) async {
        var columns = ['code', 'name', 'city'];
        final t = setup({
          'GET /api/v1/imports/mappings': (_) => [
            {
              ...matching('key'),
              'filters': [
                {'column': 'city', 'op': 'not_empty'},
              ],
            },
          ],
          'GET /api/v1/imports/files/f1/preview': (_) =>
              previewJson(columns: columns),
        });
        final w = t.container.read(importWizardProvider.notifier);
        await ready(tester, t.container);
        expect(t.container.read(importWizardProvider).filters, hasLength(1));
        // The mapping still fits, but this sheet has no city: its condition is left out.
        columns = ['code', 'name'];
        unawaited(w.selectSheet('Data'));
        await settle(tester);
        final s = t.container.read(importWizardProvider);
        expect(s.proposedFrom, 'Other');
        expect(s.filters, isEmpty);
        expect(s.mappingOk, isTrue);
      },
    );

    testWidgets('saved mappings arriving after the screen is gone do nothing', (
      tester,
    ) async {
      final gate = Completer<Object?>();
      final t = setup({'GET /api/v1/imports/mappings': (_) => gate.future});
      final w = t.container.read(importWizardProvider.notifier);
      unawaited(w.selectEntity(entity));
      await settle(tester);
      t.container.dispose();
      gate.complete(<Object?>[]);
      await settle(tester);
      expect(tester.takeException(), isNull);
    });
  });

  testWidgets('no overflow at 360 px', (tester) async {
    final s = ImportsServer(
      saved: [
        mappingJson('m1', 'A mapping with a rather long name indeed', {
          'code': 'code',
        }),
      ],
      preview: () => previewJson(
        columns: [
          'A very long file column heading that goes on',
          'name',
          'city',
        ],
      ),
    );
    await pump(tester, s, picked: _xlsx, size: const Size(360, 640));
    await upload(tester);
    await chooseEntity(tester);
    final list = find
        .descendant(
          of: find.byType(ListView).first,
          matching: find.byType(Scrollable),
        )
        .first;
    await tester.scrollUntilVisible(
      find.byKey(const ValueKey('imp-save-mapping')),
      200,
      scrollable: list,
    );
    expect(tester.takeException(), isNull);
    await tester.scrollUntilVisible(
      find.byKey(const ValueKey('imp-row-2')),
      200,
      scrollable: list,
    );
    expect(tester.takeException(), isNull);
    await tester.scrollUntilVisible(
      find.byKey(const ValueKey('imp-saved-mappings')),
      -200,
      scrollable: list,
    );
    await tester.tap(find.byKey(const ValueKey('imp-saved-mappings')));
    await tester.pumpAndSettle();
    expect(tester.takeException(), isNull);
  });

  group('mapping rules', () {
    final entity = ImportDescription.fromJson(_entityJson);
    ImportMapping mapping(String name, Map<String, String> pairs) =>
        ImportMapping.fromJson(mappingJson('id-$name', name, pairs));

    test('the saved mapping covering most columns wins', () {
      final small = mapping('small', {'code': 'code'});
      final big = mapping('big', {'code': 'code', 'name': 'name'});
      final off = mapping('off', {'code': 'code', 'zip': 'city'});
      final best = bestSavedMapping(['Code', 'Name', 'x'], [small, big, off]);
      expect(best?.name, 'big');
      expect(bestSavedMapping(['x'], [small, big]), isNull);
      expect(bestSavedMapping(['code'], [mapping('empty', {})]), isNull);
    });

    test('a repeated header name is paired once', () {
      expect(sameNameFields(['code', 'Code', 'name'], entity), [
        'code',
        null,
        'name',
      ]);
    });

    test('columns are omitted only for an exact identity', () {
      expect(columnsToSend(['code', 'name'], ['code', 'name']), isNull);
      expect(
        columnsToSend(['code', 'name'], ['code', null])!.map((p) => p.field),
        ['code'],
      );
      expect(
        columnsToSend(['Code'], ['code'])!.single.column,
        'Code',
        reason: 'a differently written header is sent as a pair',
      );
    });

    test('the check finds a missing key and doubled fields', () {
      final c = checkMapping(['name', 'name'], entity);
      expect(c.keyMissing, isTrue);
      expect(c.missingKeys, ['code']);
      expect(c.duplicates, {'name'});
      expect(c.blocked, isTrue);
      expect(c.unmappedRequired, ['code']);
      expect(checkMapping(['code', 'name', 'city'], entity).blocked, isFalse);
    });

    test('a group of which one field is needed warns until one is given', () {
      final vat = ImportDescription.fromJson({
        ..._entityJson,
        'required_any': [
          ['name', 'city'],
        ],
      });
      expect(checkMapping(['code'], vat).unmetGroups, [
        ['name', 'city'],
      ]);
      expect(checkMapping(['code', 'city'], vat).unmetGroups, isEmpty);
      expect(
        checkMapping(['code'], vat, fixed: {'name': 'x'}).unmetGroups,
        isEmpty,
      );
      expect(checkMapping(['code'], vat).blocked, isFalse);
    });

    test('fixed values are sent, checked and taken from a saved mapping', () {
      final sent = columnsToSend(
        ['code', 'name'],
        ['code', 'name'],
        fixed: {'city': 'Gent'},
      )!;
      expect(sent.map((p) => (p.column, p.value, p.field)), [
        ('code', null, 'code'),
        ('name', null, 'name'),
        (null, 'Gent', 'city'),
      ]);
      // A fixed key counts as mapped; a field with a column and a fixed value is doubled.
      expect(
        checkMapping([null], entity, fixed: {'code': 'C1'}).keyMissing,
        isFalse,
      );
      expect(checkMapping(['code'], entity, fixed: {'code': 'C1'}).duplicates, {
        'code',
      });
      final saved = ImportMapping.fromJson({
        ...mappingJson('id-f', 'fixed', {'Nr': 'code'}),
        'columns': [
          {'column': 'Nr', 'field': 'code'},
          {'value': 'Gent', 'field': 'city'},
          {'value': 'x', 'field': 'gone'},
        ],
      });
      expect(fixedFromMapping(entity, saved), {'city': 'Gent'});
      expect(bestSavedMapping(['nr'], [saved])?.name, 'fixed');
      expect(fieldsFromMapping(['Nr', 'Gent'], entity, saved), ['code', null]);
    });

    test('a typed date is read as the importer reads it', () {
      expect(parseIsoDate('1999-12-31'), DateTime(1999, 12, 31));
      expect(parseIsoDate(' 2150-06-01 '), DateTime(2150, 6, 1));
      expect(parseIsoDate('2024-02-29'), DateTime(2024, 2, 29));
      expect(parseIsoDate('2025-02-29'), isNull);
      expect(parseIsoDate('2025-13-01'), isNull);
      expect(parseIsoDate('31-12-1999'), isNull);
      expect(parseIsoDate('1999-1-5'), isNull);
      expect(parseIsoDate(''), isNull);
      expect(isoDate(DateTime(1999, 1, 5)), '1999-01-05');
      expect(isoDate(DateTime(812, 3, 9)), '0812-03-09');
    });

    test('a keyed family offers its members and pairs technical columns', () {
      final products = ImportDescription.fromJson({
        ..._entityJson,
        'columns': [
          ...(_entityJson['columns'] as List),
          {
            'kind': 'text',
            'name': 'attr',
            'required': false,
            'per_language': false,
            'per_key': true,
          },
        ],
        'families': [
          {
            'prefix': 'attr',
            'members': [
              {'key': 'kw', 'label': 'Power', 'hint': 'number (kW)'},
              {'key': 'ip', 'label': 'IP rating', 'hint': 'text'},
            ],
          },
        ],
      });
      expect(keyedMembers(products), {
        'attr_kw': 'Power — number (kW)',
        'attr_ip': 'IP rating — text',
      });
      // By field name, by key and by label; an undefined key is not a field.
      expect(keyedField(products, 'attr_kw'), 'attr_kw');
      expect(keyedField(products, ' KW '), 'attr_kw');
      expect(keyedField(products, 'ip rating'), 'attr_ip');
      expect(keyedField(products, 'attr_volt'), isNull);
      expect(isEntityField(products, 'attr_kw'), isTrue);
      expect(isEntityField(products, 'attr_volt'), isFalse);
      expect(isEntityField(products, 'attr'), isFalse);
      // Every member is offered for any file column; the family itself never is.
      expect(columnFieldOptions(products, 'Leistung'), [
        'code',
        'name',
        'city',
        'attr_kw',
        'attr_ip',
      ]);
      expect(sameNameFields(['code', 'Power', 'attr_kw'], products), [
        'code',
        'attr_kw',
        null,
      ]);
      expect(fixableColumns(products).map((c) => c.name), [
        'code',
        'name',
        'city',
      ]);
      // An entity without families (an older server) has none.
      expect(keyedMembers(ImportDescription.fromJson(_entityJson)), isEmpty);
    });

    test('a per-language family takes the member a file column names', () {
      final products = ImportDescription.fromJson({
        ..._entityJson,
        'columns': [
          ...(_entityJson['columns'] as List),
          {
            'kind': 'text',
            'name': 'name',
            'required': false,
            'per_language': true,
          },
        ],
      });
      final family = products.columns.last;
      expect(familyField(family, ' Name_FR '), 'name_fr');
      expect(familyField(family, 'name'), isNull);
      expect(familyField(family, 'name_fra'), isNull);
      expect(sameNameFields(['code', 'name_it', 'name'], products), [
        'code',
        'name_it',
        'name',
      ]);
      expect(isEntityField(products, 'name_nl'), isTrue);
      // A column of another system that ends in a language offers that member, without
      // becoming a field itself.
      expect(familyOption(family, 'product_name_FR'), 'name_fr');
      expect(familyOption(family, 'title_pricelist_nl'), 'name_nl');
      expect(familyOption(family, 'product_name'), isNull);
      expect(familyOption(family, 'name_fra'), isNull);
      // Only an ISO 639-1 code names a language: `_xx` and `_zz` are not one.
      expect(familyOption(family, 'price_xx'), isNull);
      expect(familyOption(family, 'label_zz'), isNull);
      expect(familyOption(family, 'label_de'), 'name_de');
      expect(isEntityField(products, 'product_name_fr'), isFalse);
      expect(columnFieldOptions(products, 'product_name_de').last, 'name_de');
      expect(fixableColumns(products).map((c) => c.name), [
        'code',
        'name',
        'city',
      ]);
      expect(checkMapping(['code'], products).unmapped, ['name', 'city']);
      expect(columnFieldOptions(products, 'Name_FR'), [
        'code',
        'name',
        'city',
        'name_fr',
      ]);
      // A saved mapping may give a differently named column a language field.
      final saved = ImportMapping.fromJson({
        ...mappingJson('id-l', 'lang', {}),
        'columns': [
          {'column': 'Naam FR', 'field': 'name_fr'},
        ],
      });
      expect(fieldsFromMapping(['Naam FR'], products, saved), ['name_fr']);
    });

    test('conditions keep a value only where one is compared', () {
      expect(filterTakesValue(FilterOp.equals), isTrue);
      expect(filterTakesValue(FilterOp.notEquals), isTrue);
      expect(filterTakesValue(FilterOp.empty), isFalse);
      expect(filterTakesValue(FilterOp.notEmpty), isFalse);
      final f = rowFilter(' status ', FilterOp.empty, 'x');
      expect(f.column, 'status');
      expect(f.value, isNull);
      expect(
        rowFilter('status', FilterOp.equals, 'archived').value,
        'archived',
      );
    });

    test('conditions and the duplicate rule are part of the run signature', () {
      String sig({
        List<RowFilter> filters = const [],
        OnDuplicate rule = OnDuplicate.error,
      }) => runSignature(
        fileId: 'f1',
        entity: 'customers',
        sheet: null,
        columns: null,
        filters: filters,
        onDuplicate: rule,
      );
      final archived = rowFilter('status', FilterOp.equals, 'archived');
      expect(sig(), sig());
      expect(sig(filters: [archived]), isNot(sig()));
      expect(
        sig(filters: [archived]),
        sig(filters: [rowFilter('STATUS', FilterOp.equals, 'archived')]),
      );
      expect(
        sig(filters: [archived]),
        isNot(sig(filters: [rowFilter('status', FilterOp.equals, 'active')])),
      );
      expect(sig(rule: OnDuplicate.last), isNot(sig()));
      expect(sig(rule: OnDuplicate.last), isNot(sig(rule: OnDuplicate.first)));
    });

    test('a saved mapping gives back the conditions the file can take', () {
      final m = ImportMapping.fromJson({
        ...mappingJson('id-f', 'f', {'code': 'code'}),
        'filters': [
          {'column': 'Status', 'op': 'equals', 'value': 'archived'},
          {'column': 'other', 'op': 'empty'},
          {'column': 'status', 'op': 'contains', 'value': 'x'},
        ],
        'on_duplicate': 'last',
      });
      final got = filtersFromMapping(m, ['code', ' status ']);
      expect(got.map((f) => f.column), ['Status']);
      expect(onDuplicateFromMapping(m), OnDuplicate.last);
      // An old mapping has neither.
      final old = ImportMapping.fromJson(mappingJson('id-o', 'o', {}));
      expect(filtersFromMapping(old, ['code']), isEmpty);
      expect(onDuplicateFromMapping(old), OnDuplicate.error);
      final odd = ImportMapping.fromJson({
        ...mappingJson('id-x', 'x', {}),
        'on_duplicate': 'newest',
      });
      expect(onDuplicateFromMapping(odd), OnDuplicate.error);
    });
  });
}
