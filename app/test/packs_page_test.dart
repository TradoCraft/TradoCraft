import 'dart:convert';
import 'dart:typed_data';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:tradocraft_app/app/api.dart';
import 'package:tradocraft_app/features/admin/packs_page.dart';
import 'package:tradocraft_app/l10n/app_localizations.dart';
import 'package:tradocraft_app/shared/csv_transfer.dart';

import 'fake_http.dart';

const _info = {'code': 'acme-drives', 'name': 'Acme drives', 'version': '2'};

Map<String, Object?> _item(String kind, String key, String outcome) => {
  'kind': kind,
  'key': key,
  'outcome': outcome,
  if (outcome == 'error') 'message': 'unknown field `colour`',
};

Map<String, Object?> _report(List<Map<String, Object?>> items, bool applied) {
  int count(String o) => items.where((i) => i['outcome'] == o).length;
  return {
    'pack': _info,
    'dry_run': !applied,
    'applied': applied,
    'created': count('created'),
    'updated': count('updated'),
    'unchanged': count('unchanged'),
    'errors': count('error'),
    'items': items,
  };
}

const _pack = {
  'format': 'tradocraft.pack',
  'format_version': 1,
  'pack': _info,
  // A part this app has no model for must reach the server as it is.
  'future_part': [1],
};

/// What the app saved: file name and text.
final _saved = <String, String>{};

Future<void> _pump(
  WidgetTester tester,
  FakeHttp http,
  Object? file, {
  String name = 'acme.json',
}) async {
  _saved.clear();
  tester.view.physicalSize = const Size(1400, 2000);
  tester.view.devicePixelRatio = 1;
  addTearDown(tester.view.reset);
  final bytes = file is String
      ? Uint8List.fromList(utf8.encode(file))
      : Uint8List.fromList(utf8.encode(jsonEncode(file)));
  await tester.pumpWidget(
    ProviderScope(
      overrides: [
        dioProvider.overrideWithValue(fakeDio(http)),
        jsonPickerProvider.overrideWithValue(
          () async => (name: name, bytes: bytes),
        ),
        csvSaverProvider.overrideWithValue((filename, bytes) async {
          _saved[filename] = utf8.decode(bytes);
          return true;
        }),
      ],
      child: MaterialApp(
        locale: const Locale('en'),
        localizationsDelegates: [
          AppLocalizations.delegate,
          ...GlobalMaterialLocalizations.delegates,
        ],
        supportedLocales: AppLocalizations.supportedLocales,
        home: const Scaffold(body: PacksPage()),
      ),
    ),
  );
  await tester.pumpAndSettle();
}

/// The `dry_run` of the last load the app asked for.
Object? _lastDryRun(FakeHttp http) =>
    http.queries[http.requests.lastIndexOf(
      'POST /api/v1/packs/load',
    )]['dry_run'];

FilledButton _load(WidgetTester tester) =>
    tester.widget<FilledButton>(find.byKey(const ValueKey('pack-load')));

void main() {
  test('problems are listed first and unchanged items not at all', () {
    final r = PackReport.fromJson(
      _report([
        _item('product_family', 'FAM', 'unchanged'),
        _item('attribute_definition', 'shaft', 'created'),
        _item('import_mapping', 'products/Acme', 'error'),
        _item('configurator', 'FRAME', 'updated'),
      ], false),
    );
    expect(listedPackItems(r).map((i) => i.key), [
      'products/Acme',
      'shaft',
      'FRAME',
    ]);
  });

  testWidgets('a pack is checked when chosen and loaded on request', (
    tester,
  ) async {
    var loaded = <Object?>[];
    final items = [
      _item('product_family', 'ACME', 'unchanged'),
      _item('attribute_definition', 'acme_shaft_mm', 'created'),
      _item('configurator', 'ACME-FRAME', 'updated'),
    ];
    final http = FakeHttp({
      'GET /api/v1/packs': (_) => loaded,
      'POST /api/v1/packs/load': (_) => null,
    });
    http.routes['POST /api/v1/packs/load'] = (_) {
      final dry = http.queries.last['dry_run'] == true;
      if (!dry) {
        loaded = [
          {
            'id': 'p1',
            ..._info,
            'created': 1,
            'updated': 1,
            'unchanged': 1,
            'loaded_at': '2027-03-24T10:00:00Z',
          },
        ];
      }
      return _report(items, !dry);
    };
    await _pump(tester, http, _pack);
    expect(find.text('No pack has been loaded yet.'), findsOneWidget);
    expect(find.byKey(const ValueKey('pack-load')), findsNothing);

    await tester.tap(find.byKey(const ValueKey('pack-choose')));
    await tester.pumpAndSettle();
    // Choosing the file only checks it, with the document exactly as it was written.
    expect(_lastDryRun(http), true);
    expect(http.bodies['POST /api/v1/packs/load'], _pack);
    expect(
      find.text('The pack can be loaded. Nothing is stored yet.'),
      findsOneWidget,
    );
    expect(
      find.text('New: 1 · Changed: 1 · Unchanged: 1 · Problems: 0'),
      findsOneWidget,
    );
    expect(find.text('acme-drives · version 2 · acme.json'), findsOneWidget);
    expect(find.text('Attribute: acme_shaft_mm'), findsOneWidget);
    expect(find.text('Configurator: ACME-FRAME'), findsOneWidget);
    expect(find.text('Product family: ACME'), findsNothing);
    expect(find.text('Unchanged items are not listed (1).'), findsOneWidget);
    expect(find.text('No pack has been loaded yet.'), findsOneWidget);

    await tester.tap(find.byKey(const ValueKey('pack-load')));
    await tester.pumpAndSettle();
    expect(_lastDryRun(http), false);
    expect(find.text('The pack was loaded.'), findsOneWidget);
    expect(find.byKey(const ValueKey('pack-load')), findsNothing);
    expect(
      find.text(
        'acme-drives · version 2 · loaded 24/03/2027\n'
        'Last load: 1 new, 1 changed, 1 unchanged',
      ),
      findsOneWidget,
    );
  });

  testWidgets('a pack with a problem cannot be loaded', (tester) async {
    final http = FakeHttp({
      'GET /api/v1/packs': (_) => <Object?>[],
      'POST /api/v1/packs/load': (_) => _report([
        _item('attribute_definition', 'acme_shaft_mm', 'created'),
        _item('import_mapping', 'products/Acme', 'error'),
      ], false),
    });
    await _pump(tester, http, _pack);
    await tester.tap(find.byKey(const ValueKey('pack-choose')));
    await tester.pumpAndSettle();
    expect(
      find.text(
        'The pack has problems and cannot be loaded. Nothing was stored.',
      ),
      findsOneWidget,
    );
    expect(find.text('Problem: unknown field `colour`'), findsOneWidget);
    expect(_load(tester).onPressed, isNull);
  });

  testWidgets('a file that is not a pack never becomes a load', (tester) async {
    final http = FakeHttp({'GET /api/v1/packs': (_) => <Object?>[]});
    await _pump(tester, http, 'code;name', name: 'products.csv');
    await tester.tap(find.byKey(const ValueKey('pack-choose')));
    await tester.pumpAndSettle();
    expect(
      find.text('products.csv: This file is not a JSON document.'),
      findsOneWidget,
    );
    expect(http.requests, isNot(contains('POST /api/v1/packs/load')));
    expect(find.byKey(const ValueKey('pack-load')), findsNothing);
  });

  testWidgets('what the server refuses is shown in its own words', (
    tester,
  ) async {
    final http = FakeHttp({
      'GET /api/v1/packs': (_) => <Object?>[],
      'POST /api/v1/packs/load': (_) => const FakeStatus(422, {
        'error': 'validation',
        'message': 'this is not a pack: unknown field `future_part`',
      }),
    });
    await _pump(tester, http, _pack);
    await tester.tap(find.byKey(const ValueKey('pack-choose')));
    await tester.pumpAndSettle();
    expect(
      find.text('acme.json: this is not a pack: unknown field `future_part`'),
      findsOneWidget,
    );
    expect(find.byKey(const ValueKey('pack-report')), findsNothing);
    expect(find.byKey(const ValueKey('pack-load')), findsNothing);
  });

  test('an exported file is named after the pack', () {
    expect(packFilename('site', '7'), 'site-7.json');
    expect(packFilename(' site ', ''), 'site.json');
    expect(packFilename('site', '2027/03 a'), 'site-2027-03-a.json');
  });

  testWidgets(
    'the configuration is exported to a file as the server wrote it',
    (tester) async {
      const text = '{\n  "format": "tradocraft.pack"\n}\n';
      var refuse = true;
      final http = FakeHttp({
        'GET /api/v1/packs': (_) => <Object?>[],
        'GET /api/v1/packs/export': (_) => refuse
            ? const FakeStatus(422, {
                'error': 'validation',
                'message': 'pack.code must be lowercase letters',
              })
            : Uint8List.fromList(utf8.encode(text)),
      });
      await _pump(tester, http, _pack);
      FilledButton export() => tester.widget<FilledButton>(
        find.byKey(const ValueKey('pack-export')),
      );
      expect(export().onPressed, isNull);

      await tester.enterText(
        find.byKey(const ValueKey('pack-export-code')),
        'Site',
      );
      await tester.pumpAndSettle();
      await tester.tap(find.byKey(const ValueKey('pack-export')));
      await tester.pumpAndSettle();
      expect(find.text('pack.code must be lowercase letters'), findsOneWidget);
      expect(_saved, isEmpty);

      refuse = false;
      await tester.enterText(
        find.byKey(const ValueKey('pack-export-code')),
        'site',
      );
      await tester.enterText(
        find.byKey(const ValueKey('pack-export-version')),
        '7',
      );
      await tester.pumpAndSettle();
      await tester.tap(find.byKey(const ValueKey('pack-export')));
      await tester.pumpAndSettle();
      // An empty name is left to the server's default.
      expect(http.queries.last, {'code': 'site', 'version': '7'});
      expect(_saved, {'site-7.json': text});
      expect(find.text('Saved as site-7.json'), findsOneWidget);
      expect(find.byKey(const ValueKey('pack-export-error')), findsNothing);
    },
  );
}
