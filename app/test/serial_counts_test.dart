import 'dart:async';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';
import 'package:tradocraft_app/app/api.dart';
import 'package:tradocraft_app/features/inventory/serial_counts_page.dart';
import 'package:tradocraft_app/l10n/app_localizations.dart';
import 'package:tradocraft_app/shared/scan/scan_service.dart';

import 'fake_http.dart';

typedef Json = Map<String, Object?>;

const _base = '/api/v1/inventory/serial-counts';

Json _unit(
  String id,
  String result, {
  bool found = false,
  String? location,
  String status = 'in_stock',
  String? action,
  String? movedTo,
}) => {
  'serial_unit_id': id,
  'serial_number': 'SN-$id',
  'product_id': 'p1',
  'product_code': 'PUMP',
  'product_name': 'Pump',
  'found_at': found ? '2026-12-28T10:00:00Z' : null,
  'found_by_name': found ? 'Ann' : null,
  'result': result,
  'unit_status': status,
  'location': location,
  'action': action,
  'moved_to': movedTo,
};

Json _place(String id, String code) => {
  'id': id,
  'warehouse_id': 'wa',
  'code': code,
  'name': '',
  'barcode': code,
  'pick_sequence': 0,
  'zone': '',
  'purpose': 'storage',
  'max_quantity': null,
  'max_weight_kg': null,
  'max_volume_m3': null,
  'mixed_products': true,
  'mixed_lots': true,
  'active': true,
};

void main() {
  late List<Json> units;
  late bool blind;
  late String status;
  late Json match;
  late List<(String, Object?)> sent;
  late ProviderContainer container;
  FakeStatus? refuse;

  /// Holds the answer to reading the count, or to taking a scan back.
  Future<Object?>? slowGet;
  Future<Object?>? slowUndo;

  setUp(() {
    units = [];
    blind = false;
    status = 'counting';
    sent = [];
    refuse = null;
    slowGet = null;
    slowUndo = null;
  });

  Json count() => {
    'id': 's1',
    'number': 'SNC-2026-00001',
    'location_id': 'a1',
    'location': 'WA/A1',
    'product_id': null,
    'product_code': null,
    'status': status,
    'note': '',
    'created_by_name': 'Ann',
    'created_at': '2026-12-28T09:00:00Z',
    'closed_at': null,
    'found_count': units.where((u) => u['found_at'] != null).length,
    'expected_count': blind ? null : 3,
  };
  Json detail() => {'count': count(), 'units': units, 'blind': blind};

  Future<FakeHttp> pump(
    WidgetTester tester, {
    List<String> rights = const [
      'inventory.read',
      'inventory.write',
      'inventory.admin',
    ],
    Widget home = const SerialCountScreen(id: 's1'),
    Size size = const Size(1000, 1800),
  }) async {
    final http = FakeHttp({
      'GET /api/v1/me': (_) => meJson(rights),
      'GET /api/v1/inventory/warehouses': (_) => [
        {
          'id': 'wa',
          'code': 'WA',
          'name': 'Hall',
          'kind': 'warehouse',
          'assigned_user_id': null,
          'assigned_user_name': null,
          'active': true,
          'locations': [_place('a1', 'A1'), _place('a2', 'A2')],
        },
      ],
      'GET /api/v1/inventory/scan': (_) => match,
      'GET $_base': (_) => {
        'items': [count()],
        'total': 1,
      },
      'POST $_base': (b) {
        sent.add(('create', b));
        return detail();
      },
      'GET $_base/s1': (_) {
        final slow = slowGet;
        slowGet = null;
        return slow ?? detail();
      },
      'POST $_base/s1/units': (b) {
        sent.add(('scan', b));
        final u = _unit('u9', 'elsewhere', found: true, location: 'WA/A2');
        units = [u, ...units.where((x) => x['serial_unit_id'] != 'u9')];
        return u;
      },
      'DELETE $_base/s1/units/u9': (_) {
        units = [];
        return slowUndo ?? detail();
      },
      'POST $_base/s1/post': (b) {
        sent.add(('post', b));
        if (refuse != null) return refuse;
        status = 'posted';
        return detail();
      },
      'POST $_base/s1/cancel': (_) {
        status = 'cancelled';
        return detail();
      },
    });
    tester.view.physicalSize = size;
    tester.view.devicePixelRatio = 1;
    addTearDown(tester.view.reset);
    await tester.pumpWidget(
      ProviderScope(
        overrides: [dioProvider.overrideWithValue(fakeDio(http))],
        child: MaterialApp.router(
          localizationsDelegates: AppLocalizations.localizationsDelegates,
          supportedLocales: AppLocalizations.supportedLocales,
          routerConfig: GoRouter(
            routes: [
              GoRoute(
                path: '/',
                builder: (_, _) => Scaffold(body: home),
              ),
              GoRoute(
                path: '/stock/serial-counts/:id',
                builder: (_, s) =>
                    Scaffold(body: Text('COUNT ${s.pathParameters['id']}')),
              ),
            ],
          ),
        ),
      ),
    );
    await tester.pumpAndSettle();
    container = ProviderScope.containerOf(tester.element(find.byWidget(home)));
    return http;
  }

  Future<void> tap(WidgetTester tester, String key) async {
    await tester.tap(find.byKey(ValueKey(key)));
    await tester.pumpAndSettle();
  }

  Future<void> choose(WidgetTester tester, String key, String text) async {
    await tap(tester, key);
    await tester.tap(find.text(text).last);
    await tester.pumpAndSettle();
  }

  Future<void> scan(WidgetTester tester, List<Json> matches) async {
    match = {'code': 'CODE', 'matches': matches};
    container.read(scanServiceProvider).add('CODE', ScanSource.intent);
    await tester.pumpAndSettle();
  }

  Json serial(String id, String product) => {
    'kind': 'serial_unit',
    'id': id,
    'label': 'SN',
    'product_id': product,
    'product_code': product,
    'serial_unit_id': id,
    'serial_number': 'SN',
  };

  testWidgets('who counts scans units and does not see what is missing', (
    tester,
  ) async {
    blind = true;
    await pump(
      tester,
      rights: const ['inventory.read', 'inventory.write'],
      size: const Size(420, 1200),
    );
    expect(find.byKey(const ValueKey('serial-count-blind')), findsOneWidget);
    expect(find.byKey(const ValueKey('serial-count-post')), findsNothing);
    expect(find.text('Expected'), findsNothing);

    await scan(tester, [serial('u9', 'p1')]);
    expect(sent.single.$2, {'serial_unit_id': 'u9'});
    expect(
      find.textContaining('At WA/A2 according to the system'),
      findsOneWidget,
    );
    await scan(tester, [serial('u9', 'p1')]);
    expect(find.textContaining('was already scanned'), findsOneWidget);

    await tap(tester, 'unscan-u9');
    expect(find.byKey(const ValueKey('u9')), findsNothing);
  });

  testWidgets('a GS1 label is a product with its unit', (tester) async {
    await pump(tester);
    await scan(tester, [
      {...serial('u9', 'PUMP'), 'kind': 'product', 'id': 'PUMP'},
    ]);
    expect(sent.single.$2, {'serial_unit_id': 'u9'});
  });

  testWidgets('a scan that is no unit records nothing', (tester) async {
    await pump(tester);
    await scan(tester, [
      {'kind': 'location', 'id': 'a2', 'label': 'WA/A2', 'location_id': 'a2'},
    ]);
    expect(find.text('This is WA/A2. The count is for WA/A1.'), findsOneWidget);
    await scan(tester, [
      {'kind': 'product', 'id': 'p1', 'label': 'PUMP', 'product_id': 'p1'},
    ]);
    expect(find.text('CODE does not fit here.'), findsOneWidget);
    expect(sent, isEmpty);
  });

  testWidgets('the same serial number on two products asks which one', (
    tester,
  ) async {
    await pump(tester);
    await scan(tester, [serial('u8', 'VALVE'), serial('u9', 'PUMP')]);
    expect(sent, isEmpty);
    await tester.tap(find.text('SN · PUMP'));
    await tester.pumpAndSettle();
    expect(sent.single.$2, {'serial_unit_id': 'u9'});
  });

  testWidgets('a refresh from before a scan does not hide it', (tester) async {
    await pump(tester);
    final before = Completer<Object?>();
    final old = detail();
    slowGet = before.future;
    await tester.tap(find.byKey(const ValueKey('serial-count-refresh')));
    await scan(tester, [serial('u9', 'p1')]);
    expect(find.text('SN-u9 · PUMP'), findsWidgets);
    before.complete(old);
    await tester.pumpAndSettle();
    expect(find.byKey(const ValueKey('unscan-u9')), findsOneWidget);
  });

  testWidgets('a scan while another is taken back is refused aloud', (
    tester,
  ) async {
    units = [_unit('u9', 'here', found: true, location: 'WA/A1')];
    await pump(tester);
    final undo = Completer<Object?>();
    slowUndo = undo.future;
    await tester.tap(find.byKey(const ValueKey('unscan-u9')));
    await tester.pump();
    // The spinner turns until the answer is there, so nothing settles.
    container.read(scanServiceProvider).add('CODE', ScanSource.intent);
    await tester.pump(const Duration(milliseconds: 100));
    expect(find.textContaining('That scan was not used'), findsOneWidget);
    expect(sent, isEmpty);
    undo.complete(detail());
    await tester.pumpAndSettle();
  });

  testWidgets('the admin decides per missing unit and posts what is shown', (
    tester,
  ) async {
    units = [
      _unit('m1', 'missing', location: 'WA/A1'),
      _unit('m2', 'missing', location: 'WA/A1'),
      _unit('m3', 'missing', location: 'WA/A1'),
      _unit('f1', 'elsewhere', found: true, location: 'WA/A2'),
      _unit('d1', 'unavailable', found: true, status: 'delivered'),
      _unit('h1', 'here', found: true, location: 'WA/A1'),
    ];
    await pump(tester);
    expect(find.text('Missing (3)'), findsOneWidget);
    expect(
      find.textContaining('delivered according to the system'),
      findsOneWidget,
    );
    await choose(tester, 'decide-m1', 'Write off');
    await choose(tester, 'decide-m2', 'It is at another location');

    // Where it is has to be known first.
    await tap(tester, 'serial-count-post');
    expect(find.text('Choose where SN-m2 is.'), findsOneWidget);
    expect(sent, isEmpty);
    await tap(tester, 'where-m2');
    expect(find.textContaining('A1'), findsWidgets);
    await tester.tap(find.textContaining('A2').last);
    await tester.pumpAndSettle();

    await tap(tester, 'serial-count-post');
    expect(
      find.text(
        'Found and booked at this location: 1. '
        'Missing: 1 written off, 1 moved, 1 left as they are.',
      ),
      findsOneWidget,
    );
    await tap(tester, 'serial-count-confirm');
    final body = sent.single.$2! as Map<Object?, Object?>;
    expect(body['found'], ['f1']);
    final missing = [
      for (final m in body['missing']! as List)
        (m['serial_unit_id'], m['action'], m['location_id']),
    ];
    expect(missing, [
      ('m1', 'scrap', null),
      ('m2', 'move', 'a2'),
      ('m3', 'keep', null),
    ]);
    expect(find.text('Posted'), findsOneWidget);
    expect(find.byKey(const ValueKey('serial-count-post')), findsNothing);
  });

  testWidgets('one choice sets every missing unit', (tester) async {
    units = [_unit('m1', 'missing'), _unit('m2', 'missing')];
    await pump(tester, size: const Size(420, 1200));
    await choose(tester, 'decide-all', 'Write off');
    await tap(tester, 'serial-count-post');
    expect(find.textContaining('2 written off'), findsOneWidget);
  });

  testWidgets('a count that changed meanwhile is shown again', (tester) async {
    units = [_unit('m1', 'missing')];
    await pump(tester);
    await tap(tester, 'serial-count-post');
    refuse = const FakeStatus(409, {
      'error': 'conflict',
      'message': 'the count changed meanwhile',
    });
    units = [_unit('m1', 'here', found: true)];
    await tap(tester, 'serial-count-confirm');
    expect(find.textContaining('the count changed meanwhile'), findsOneWidget);
    expect(find.text('In their place (1)'), findsOneWidget);
    expect(find.textContaining('Missing ('), findsNothing);
  });

  testWidgets('a closed count says what happened and takes no scans', (
    tester,
  ) async {
    status = 'posted';
    units = [
      _unit(
        'm1',
        'missing',
        action: 'move',
        location: 'WA/A1',
        movedTo: 'WA/A2',
      ),
      _unit('m2', 'missing', action: 'scrap', location: 'WA/A1'),
    ];
    await pump(tester);
    expect(find.textContaining('Moved to WA/A2'), findsOneWidget);
    expect(find.textContaining('Written off'), findsOneWidget);
    expect(find.byKey(const ValueKey('decide-m1')), findsNothing);
    await scan(tester, [serial('u9', 'p1')]);
    expect(sent, isEmpty);
  });

  testWidgets('a new count needs a location', (tester) async {
    await pump(
      tester,
      home: const SerialCountsPage(),
      size: const Size(1400, 900),
    );
    expect(find.text('WA/A1'), findsOneWidget);
    await tester.tap(find.text('New serial number count'));
    await tester.pumpAndSettle();
    await tap(tester, 'serial-count-start');
    expect(find.text('Choose a location.'), findsOneWidget);
    expect(sent, isEmpty);
    await tester.tap(find.byType(DropdownButtonFormField<String>));
    await tester.pumpAndSettle();
    await tester.tap(find.textContaining('A2').last);
    await tester.pumpAndSettle();
    await tap(tester, 'serial-count-start');
    expect((sent.single.$2! as Map)['location_id'], 'a2');
    expect(find.text('COUNT s1'), findsOneWidget);
  });
}
