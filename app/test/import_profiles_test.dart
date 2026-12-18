import 'dart:convert';
import 'dart:typed_data';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:tradocraft_app/app/api.dart';
import 'package:tradocraft_app/features/admin/imports/profile_dialogs.dart';
import 'package:tradocraft_app/l10n/app_localizations.dart';
import 'package:tradocraft_app/shared/csv_transfer.dart';

import 'fake_http.dart';

Map<String, Object?> mappingJson(String id, String entity, String name) => {
  'id': id,
  'name': name,
  'entity': entity,
  'columns': [
    {'column': 'Number', 'field': 'code'},
  ],
  'created_at': '2026-11-01T10:00:00Z',
  'updated_at': '2026-11-01T10:00:00Z',
};

Map<String, Object?> profileJson({List<String> warnings = const []}) => {
  'format': 'tradocraft-import-profile',
  'version': 1,
  'name': 'Legacy 2027',
  'mappings': <Object?>[],
  'custom_fields': <Object?>[],
  if (warnings.isNotEmpty) 'warnings': warnings,
};

Map<String, Object?> reportJson({
  bool applied = false,
  List<Map<String, Object?>> fields = const [],
  List<Map<String, Object?>> mappings = const [],
  List<String> warnings = const [],
}) => {
  'name': 'Legacy 2027',
  'dry_run': !applied,
  'applied': applied,
  'conflicts':
      fields.where((f) => f['action'] == 'conflict').length +
      mappings.where((m) => m['action'] == 'conflict').length,
  'custom_fields': fields,
  'mappings': mappings,
  'warnings': warnings,
};

Map<String, Object?> fieldJson(String key, String action, [String? detail]) => {
  'entity': 'customer',
  'key': key,
  'action': action,
  'detail': detail,
};

Map<String, Object?> mappingReport(
  String name,
  String action, {
  bool exists = false,
  List<String> problems = const [],
}) => {
  'entity': 'customers',
  'name': name,
  'action': action,
  'exists': exists,
  'problems': problems,
};

PickedFile jsonFile(Object? document) => (
  name: 'legacy.import-profile.json',
  bytes: utf8.encode(jsonEncode(document)),
);

Future<void> pump(
  WidgetTester tester,
  FakeHttp http, {
  required Future<void> Function(BuildContext) open,
  PickedFile? picked,
  CsvPicker? picker,
  CsvSaver? saver,
}) async {
  tester.view.physicalSize = const Size(1000, 2400);
  tester.view.devicePixelRatio = 1;
  addTearDown(tester.view.reset);
  await tester.pumpWidget(
    ProviderScope(
      overrides: [
        dioProvider.overrideWithValue(fakeDio(http)),
        jsonPickerProvider.overrideWithValue(picker ?? () async => picked),
        if (saver != null) csvSaverProvider.overrideWithValue(saver),
      ],
      child: MaterialApp(
        locale: const Locale('en'),
        localizationsDelegates: [
          AppLocalizations.delegate,
          ...GlobalMaterialLocalizations.delegates,
        ],
        supportedLocales: AppLocalizations.supportedLocales,
        home: Scaffold(
          body: Builder(
            builder: (context) => TextButton(
              onPressed: () => open(context),
              child: const Text('open'),
            ),
          ),
        ),
      ),
    ),
  );
  await tester.tap(find.text('open'));
  await tester.pumpAndSettle();
}

bool enabled(WidgetTester tester, String key) =>
    tester.widget<FilledButton>(find.byKey(ValueKey(key))).onPressed != null;

void main() {
  group('pure helpers', () {
    test('a profile file is named after the profile', () {
      expect(
        profileFilename(' Legacy 2027 '),
        'Legacy-2027.import-profile.json',
      );
      expect(profileFilename('a/b'), 'a-b.import-profile.json');
      expect(profileFilename(''), 'profile.import-profile.json');
      expect(profileFilename('../'), 'profile.import-profile.json');
    });

    test('only JSON is decoded and warnings are read from the file', () {
      expect(decodeProfile(utf8.encode('code;name')), isNull);
      expect(decodeProfile(utf8.encode('[1]')), isA<List<Object?>>());
      expect(
        profileWarnings(utf8.encode(jsonEncode(profileJson(warnings: ['a'])))),
        ['a'],
      );
      expect(profileWarnings(utf8.encode(jsonEncode(profileJson()))), isEmpty);
      expect(profileWarnings(utf8.encode('nope')), isEmpty);
    });
  });

  group('export dialog', () {
    testWidgets('chosen mappings of any entity are saved as one file', (
      tester,
    ) async {
      final saved = <String, Uint8List>{};
      final http = FakeHttp({
        'GET /api/v1/imports/mappings': (_) => [
          mappingJson('m2', 'products', 'Legacy products'),
          mappingJson('m1', 'customers', 'Legacy customers'),
          mappingJson('m3', 'customers', 'Another'),
        ],
        'POST /api/v1/imports/profiles/export': (_) => profileJson(),
      });
      await pump(
        tester,
        http,
        open: showExportProfileDialog,
        saver: (name, bytes) async {
          saved[name] = bytes;
          return true;
        },
      );
      // Every saved mapping is offered, whatever its entity: no entity filter is sent.
      expect(
        http.queries[http.requests.indexOf('GET /api/v1/imports/mappings')],
        isEmpty,
      );
      final tiles = tester
          .widgetList<CheckboxListTile>(find.byType(CheckboxListTile))
          .map((t) => (t.title as Text).data)
          .toList();
      expect(tiles, [
        'Customers · Another',
        'Customers · Legacy customers',
        'Products · Legacy products',
      ]);
      // Nothing is chosen yet.
      expect(enabled(tester, 'imp-profile-export'), isFalse);
      await tester.tap(
        find.byKey(
          const ValueKey('imp-profile-pick-customers-Legacy customers'),
        ),
      );
      await tester.tap(
        find.byKey(const ValueKey('imp-profile-pick-products-Legacy products')),
      );
      await tester.enterText(
        find.byKey(const ValueKey('imp-profile-name')),
        'Legacy 2027',
      );
      await tester.pumpAndSettle();
      expect(enabled(tester, 'imp-profile-export'), isTrue);
      await tester.tap(find.byKey(const ValueKey('imp-profile-export')));
      await tester.pumpAndSettle();
      final body = http.bodies['POST /api/v1/imports/profiles/export'] as Map;
      expect(body['mapping_ids'], unorderedEquals(['m1', 'm2']));
      expect(body['name'], 'Legacy 2027');
      // The file holds what the server wrote, under the name of the profile.
      expect(saved.keys, ['Legacy-2027.import-profile.json']);
      expect(jsonDecode(utf8.decode(saved.values.single)), profileJson());
      // The dialog is closed and says the file was saved; the saver may have picked another
      // name, so none is named.
      expect(find.byType(ExportProfileDialog), findsNothing);
      expect(find.text('Profile saved.'), findsOneWidget);
    });

    testWidgets('what the export noticed is shown before the dialog closes', (
      tester,
    ) async {
      final http = FakeHttp({
        'GET /api/v1/imports/mappings': (_) => [
          mappingJson('m1', 'customers', 'Stale'),
        ],
        'POST /api/v1/imports/profiles/export': (_) => profileJson(
          warnings: [
            'the mapping "Stale" of customers uses the column cf_ghost',
          ],
        ),
      });
      await pump(
        tester,
        http,
        open: showExportProfileDialog,
        saver: (_, _) async => true,
      );
      await tester.tap(
        find.byKey(const ValueKey('imp-profile-pick-customers-Stale')),
      );
      await tester.pumpAndSettle();
      await tester.tap(find.byKey(const ValueKey('imp-profile-export')));
      await tester.pumpAndSettle();
      // Without a name the server names the profile; the file gets the default name.
      final body = http.bodies['POST /api/v1/imports/profiles/export'] as Map;
      expect(body.containsKey('name'), isFalse);
      expect(find.byType(ExportProfileDialog), findsOneWidget);
      expect(find.text('Profile saved.'), findsOneWidget);
      expect(find.text('Worth knowing:'), findsOneWidget);
      expect(find.textContaining('cf_ghost'), findsOneWidget);
    });

    testWidgets('a refused export shows the reason of the server', (
      tester,
    ) async {
      final http = FakeHttp({
        'GET /api/v1/imports/mappings': (_) => [
          mappingJson('m1', 'customers', 'Legacy customers'),
        ],
        'POST /api/v1/imports/profiles/export': (_) => const FakeStatus(403, {
          'error': 'forbidden',
          'message': 'missing permission customers.read',
        }),
      });
      var saves = 0;
      await pump(
        tester,
        http,
        open: showExportProfileDialog,
        saver: (_, _) async {
          saves++;
          return true;
        },
      );
      await tester.tap(
        find.byKey(
          const ValueKey('imp-profile-pick-customers-Legacy customers'),
        ),
      );
      await tester.pumpAndSettle();
      await tester.tap(find.byKey(const ValueKey('imp-profile-export')));
      await tester.pumpAndSettle();
      expect(
        find.byKey(const ValueKey('imp-profile-export-error')),
        findsOneWidget,
      );
      expect(saves, 0);
      expect(find.byType(ExportProfileDialog), findsOneWidget);
    });

    testWidgets('without saved mappings there is nothing to export', (
      tester,
    ) async {
      final http = FakeHttp({
        'GET /api/v1/imports/mappings': (_) => <Object?>[],
      });
      await pump(tester, http, open: showExportProfileDialog);
      expect(find.textContaining('no saved mappings yet'), findsOneWidget);
      expect(enabled(tester, 'imp-profile-export'), isFalse);
    });
  });

  group('import dialog', () {
    testWidgets('a file is checked first, then imported with the choice made', (
      tester,
    ) async {
      final sent = <Map<String, dynamic>>[];
      final http = FakeHttp({
        'POST /api/v1/imports/profiles/import': (b) {
          final body = Map<String, dynamic>.from(b as Map);
          sent.add(body);
          final replace = body['on_existing_mapping'] == 'replace';
          final applied = body['dry_run'] == false;
          return reportJson(
            applied: applied,
            fields: [
              fieldJson('service_region', applied ? 'created' : 'would_create'),
              fieldJson(
                'vip',
                'unchanged',
                'kept as it is; differs from the profile in: labels',
              ),
            ],
            mappings: [
              mappingReport('New one', applied ? 'created' : 'would_create'),
              mappingReport(
                'Legacy customers',
                !replace
                    ? 'skipped'
                    : applied
                    ? 'replaced'
                    : 'would_replace',
                exists: true,
              ),
            ],
            warnings: ['the custom field vip of customer lacks options'],
          );
        },
      });
      final document = profileJson();
      await pump(
        tester,
        http,
        open: showImportProfileDialog,
        picked: jsonFile(document),
      );
      // Nothing is asked of the server before a file is chosen.
      expect(sent, isEmpty);
      expect(find.byKey(const ValueKey('imp-profile-apply')), findsNothing);
      await tester.tap(find.byKey(const ValueKey('imp-profile-choose')));
      await tester.pumpAndSettle();
      // The check stores nothing and keeps the mappings of the company by default.
      expect(sent.single['dry_run'], true);
      expect(sent.single['on_existing_mapping'], 'skip');
      expect(sent.single['profile'], document);
      expect(find.text('Legacy 2027'), findsOneWidget);
      expect(find.text('legacy.import-profile.json'), findsOneWidget);
      expect(
        find.text('The profile can be imported. Nothing is stored yet.'),
        findsOneWidget,
      );
      expect(
        find.text('customer · service_region: Will be created'),
        findsOneWidget,
      );
      expect(
        find.text('customer · vip: Exists already, kept as it is'),
        findsOneWidget,
      );
      expect(
        find.textContaining('differs from the profile in: labels'),
        findsOneWidget,
      );
      expect(find.text('Customers · New one: Will be created'), findsOneWidget);
      expect(
        find.text(
          'Customers · Legacy customers: Kept (differs from the profile)',
        ),
        findsOneWidget,
      );
      expect(find.textContaining('lacks options'), findsOneWidget);

      // A stored mapping differs: the person chooses, and the check runs again.
      await tester.tap(find.byKey(const ValueKey('imp-profile-existing')));
      await tester.pumpAndSettle();
      await tester.tap(
        find.text('Replace them with the mappings of the profile').last,
      );
      await tester.pumpAndSettle();
      expect(sent.length, 2);
      expect(sent.last['dry_run'], true);
      expect(sent.last['on_existing_mapping'], 'replace');
      expect(
        find.text('Customers · Legacy customers: Will be replaced'),
        findsOneWidget,
      );

      await tester.tap(find.byKey(const ValueKey('imp-profile-apply')));
      await tester.pumpAndSettle();
      expect(sent.length, 3);
      expect(sent.last['dry_run'], false);
      expect(sent.last['on_existing_mapping'], 'replace');
      expect(find.text('The profile was imported.'), findsOneWidget);
      expect(
        find.text('Customers · Legacy customers: Replaced'),
        findsOneWidget,
      );
      expect(find.text('customer · service_region: Created'), findsOneWidget);
      // It is done: no second import, no choice left.
      expect(find.byKey(const ValueKey('imp-profile-apply')), findsNothing);
      expect(find.byKey(const ValueKey('imp-profile-existing')), findsNothing);
    });

    testWidgets('a profile with problems cannot be imported', (tester) async {
      final http = FakeHttp({
        'POST /api/v1/imports/profiles/import': (_) => reportJson(
          fields: [
            fieldJson(
              'vip',
              'conflict',
              'the custom field vip of customer exists with the kind text',
            ),
          ],
          mappings: [
            mappingReport(
              'Legacy customers',
              'conflict',
              problems: ["'nope' is not a field of customers"],
            ),
            mappingReport('Fine', 'would_create'),
          ],
        ),
      });
      await pump(
        tester,
        http,
        open: showImportProfileDialog,
        picked: jsonFile(profileJson()),
      );
      await tester.tap(find.byKey(const ValueKey('imp-profile-choose')));
      await tester.pumpAndSettle();
      expect(
        find.text(
          'The profile has problems and cannot be imported. Nothing was stored.',
        ),
        findsOneWidget,
      );
      expect(find.text('customer · vip: Problem'), findsOneWidget);
      expect(find.textContaining('exists with the kind text'), findsOneWidget);
      expect(
        find.text('Customers · Legacy customers: Problem'),
        findsOneWidget,
      );
      expect(find.textContaining("'nope' is not a field"), findsOneWidget);
      expect(enabled(tester, 'imp-profile-apply'), isFalse);
      // The problems are not about a stored mapping: there is nothing to choose.
      expect(find.byKey(const ValueKey('imp-profile-existing')), findsNothing);
    });

    testWidgets('a file that is not a profile never reaches the server', (
      tester,
    ) async {
      final http = FakeHttp({});
      await pump(
        tester,
        http,
        open: showImportProfileDialog,
        picked: (
          name: 'customers.csv',
          bytes: Uint8List.fromList(utf8.encode('code;name')),
        ),
      );
      await tester.tap(find.byKey(const ValueKey('imp-profile-choose')));
      await tester.pumpAndSettle();
      expect(
        find.text('customers.csv: This file is not a JSON document.'),
        findsOneWidget,
      );
      expect(http.requests, isEmpty);
      expect(find.byKey(const ValueKey('imp-profile-apply')), findsNothing);
    });

    testWidgets('a file that cannot be read is an error, not a check', (
      tester,
    ) async {
      final http = FakeHttp({});
      await pump(
        tester,
        http,
        open: showImportProfileDialog,
        picker: () async => throw Exception('the file is gone'),
      );
      await tester.tap(find.byKey(const ValueKey('imp-profile-choose')));
      await tester.pumpAndSettle();
      expect(find.byKey(const ValueKey('imp-profile-error')), findsOneWidget);
      expect(http.requests, isEmpty);
      expect(find.byKey(const ValueKey('imp-profile-apply')), findsNothing);
    });

    testWidgets('a refusal of the server is shown in its words', (
      tester,
    ) async {
      final http = FakeHttp({
        'POST /api/v1/imports/profiles/import': (_) => const FakeStatus(422, {
          'error': 'validation',
          'message': 'this profile has version 2, which is newer',
        }),
      });
      await pump(
        tester,
        http,
        open: showImportProfileDialog,
        picked: jsonFile(profileJson()),
      );
      await tester.tap(find.byKey(const ValueKey('imp-profile-choose')));
      await tester.pumpAndSettle();
      expect(find.textContaining('version 2, which is newer'), findsOneWidget);
      expect(find.byKey(const ValueKey('imp-profile-apply')), findsNothing);
    });
  });
}
