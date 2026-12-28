import 'dart:async';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';
import 'package:tradocraft_app/app/api.dart';
import 'package:tradocraft_app/features/inventory/transfers_page.dart';
import 'package:tradocraft_app/l10n/app_localizations.dart';
import 'package:tradocraft_app/shared/scan/scan_service.dart';

import 'fake_http.dart';

typedef Json = Map<String, Object?>;

Json _location(String warehouse, String code, String purpose) => {
  'id': '$warehouse-$code',
  'warehouse_id': warehouse,
  'code': code,
  'name': '',
  'barcode': '$warehouse-$code',
  'pick_sequence': 0,
  'zone': '',
  'purpose': purpose,
  'max_quantity': null,
  'max_weight_kg': null,
  'max_volume_m3': null,
  'mixed_products': true,
  'mixed_lots': true,
  'active': true,
};

Json _warehouse(String id, List<Json> locations) => {
  'id': id,
  'code': id.toUpperCase(),
  'name': 'Hall $id',
  'kind': 'warehouse',
  'assigned_user_id': null,
  'assigned_user_name': null,
  'active': true,
  'locations': locations,
};

final _warehouses = [
  _warehouse('wa', [
    _location('wa', 'A1', 'storage'),
    _location('wa', 'A2', 'storage'),
  ]),
  _warehouse('wb', [
    _location('wb', 'B1', 'storage'),
    _location('wb', 'DOCK', 'receiving'),
  ]),
];

Json _transfer(String status, {String? expected, int lines = 1}) => {
  'id': 't1',
  'number': 'TR-2027-00001',
  'from_warehouse_id': 'wa',
  'from_warehouse_code': 'WA',
  'from_warehouse_name': 'Hall wa',
  'to_warehouse_id': 'wb',
  'to_warehouse_code': 'WB',
  'to_warehouse_name': 'Hall wb',
  'status': status,
  'expected_on': expected,
  'note': '',
  'created_by_name': 'Ann',
  'created_at': '2026-12-01T10:00:00Z',
  'sent_by_name': status == 'draft' ? null : 'Ann',
  'sent_at': status == 'draft' ? null : '2026-12-01T11:00:00Z',
  'closed_at': null,
  'version': 1,
  'line_count': lines,
  'open_line_count': status == 'in_transit' ? lines : 0,
};

Json _line(
  String id, {
  String product = 'p1',
  String tracking = 'none',
  String quantity = '10.0000',
  String open = '0',
  String from = 'wa-A1',
  String? unit,
}) => {
  'id': id,
  'product_id': product,
  'product_code': product == 'p1' ? 'FRAME' : 'PUMP',
  'product_name': 'Something',
  'unit': 'pcs',
  'tracking': tracking,
  'from_location_id': from,
  'from_location': 'WA/${from.split('-').last}',
  'lot_id': null,
  'lot_number': null,
  'expiry_date': null,
  'serial_unit_id': unit,
  'serial_number': unit,
  'quantity': quantity,
  'received_quantity': '0',
  'returned_quantity': '0',
  'lost_quantity': '0',
  'open_quantity': open,
};

Json _place(String id) => {
  'code': id,
  'matches': [
    {'kind': 'location', 'id': id, 'label': id, 'location_id': id},
  ],
};

Json _goods(String product, {String? unit, String? at, String? quantity}) => {
  'code': product,
  'matches': [
    {
      'kind': unit == null ? 'product' : 'serial_unit',
      'id': unit ?? product,
      'label': unit ?? product,
      'product_id': product,
      'tracking': product == 'p1' ? 'none' : 'serial',
      'serial_unit_id': unit,
      'serial_number': unit,
      'location_id': at,
      'quantity': quantity,
    },
  ],
};

void main() {
  late Json match;
  late Json transfer;
  late List<Json> lines;
  late List<(String, Map<Object?, Object?>)> sent;
  late bool fail;
  late bool silent;
  Completer<void>? hold;
  late int gets;
  late ProviderContainer container;

  setUp(() {
    match = {'code': 'x', 'matches': <Object?>[]};
    transfer = _transfer('draft');
    lines = [];
    sent = [];
    fail = false;
    silent = false;
    hold = null;
    gets = 0;
  });

  Json detail() => {'transfer': transfer, 'lines': lines};

  Object? Function(Object?) step(String name) => (b) async {
    sent.add((name, (b as Map<Object?, Object?>?) ?? {}));
    await hold?.future;
    if (silent) return const FakeStatus(502, 'no answer');
    return fail
        ? const FakeStatus(409, {'error': 'conflict', 'message': 'Not now.'})
        : detail();
  };

  FakeHttp server({
    List<String> rights = const [
      'inventory.read',
      'inventory.write',
      'inventory.admin',
    ],
  }) {
    const base = '/api/v1/inventory/warehouse-transfers';
    return FakeHttp({
      'GET /api/v1/me': (_) => meJson(rights),
      'GET /api/v1/inventory/warehouses': (_) => _warehouses,
      'GET /api/v1/inventory/scan': (_) => match,
      'GET $base': (_) => {
        'items': [transfer],
        'total': 1,
      },
      'POST $base': step('create'),
      'GET $base/t1': (_) {
        gets++;
        return detail();
      },
      'PUT $base/t1': (b) {
        final body = b! as Map<Object?, Object?>;
        sent.add(('save', body));
        if (fail) {
          return const FakeStatus(409, {
            'error': 'conflict',
            'message': 'Not now.',
          });
        }
        lines = [
          for (final (i, x) in (body['lines']! as List).indexed)
            _line(
              'l$i',
              product: (x as Map)['product_id'] as String,
              quantity: x['quantity'] as String,
              from: x['from_location_id'] as String,
              unit: x['serial_unit_id'] as String?,
            ),
        ];
        return detail();
      },
      for (final s in ['send', 'cancel', 'receive', 'return', 'write-off'])
        'POST $base/t1/$s': step(s),
    });
  }

  Future<FakeHttp> pump(
    WidgetTester tester, {
    FakeHttp? http,
    Widget home = const WarehouseTransferScreen(id: 't1'),
    Size size = const Size(420, 1800),
  }) async {
    final server_ = http ?? server();
    tester.view.physicalSize = size;
    tester.view.devicePixelRatio = 1;
    addTearDown(tester.view.reset);
    await tester.pumpWidget(
      ProviderScope(
        overrides: [dioProvider.overrideWithValue(fakeDio(server_))],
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
                path: '/stock/transfers/:id',
                builder: (_, s) =>
                    Scaffold(body: Text('TRANSFER ${s.pathParameters['id']}')),
              ),
            ],
          ),
        ),
      ),
    );
    await tester.pumpAndSettle();
    container = ProviderScope.containerOf(tester.element(find.byWidget(home)));
    return server_;
  }

  Future<void> scan(WidgetTester tester, Json what) async {
    match = what;
    container.read(scanServiceProvider).add('CODE', ScanSource.intent);
    await tester.pumpAndSettle();
  }

  Future<void> tap(WidgetTester tester, String key) async {
    await tester.tap(find.byKey(ValueKey(key)));
    await tester.pumpAndSettle();
  }

  String arrived(WidgetTester tester, String line) => tester
      .widget<TextField>(find.byKey(ValueKey('transfer-quantity-$line')))
      .controller!
      .text;

  List<Object?> entries(Map<Object?, Object?> body) => body['entries']! as List;

  testWidgets('the list starts with what is on its way', (tester) async {
    transfer = _transfer('in_transit', expected: '2026-12-02', lines: 3);
    final http = await pump(
      tester,
      home: const WarehouseTransfersPage(),
      size: const Size(1400, 900),
    );
    final asked = http.requests.indexOf(
      'GET /api/v1/inventory/warehouse-transfers',
    );
    expect(http.queries[asked]['status'], 'in_transit');
    expect(find.text('WA → WB'), findsOneWidget);
    expect(find.text('0 / 3'), findsOneWidget);
  });

  test('goods are late the day after they were expected', () {
    WarehouseTransfer t(String status, String? expected) =>
        WarehouseTransfer.fromJson(_transfer(status, expected: expected));
    final now = DateTime(2027, 1, 5, 9);
    expect(transferIsLate(t('in_transit', '2027-01-04'), now: now), isTrue);
    expect(transferIsLate(t('in_transit', '2027-01-05'), now: now), isFalse);
    expect(transferIsLate(t('in_transit', null), now: now), isFalse);
    expect(transferIsLate(t('done', '2027-01-04'), now: now), isFalse);
  });

  testWidgets('a new transfer goes to another warehouse, and is made once', (
    tester,
  ) async {
    final http = await pump(
      tester,
      home: const WarehouseTransfersPage(),
      size: const Size(1400, 900),
    );
    Future<void> choose(String field, String warehouse) async {
      await tap(tester, field);
      await tester.tap(find.text(warehouse).last);
      await tester.pumpAndSettle();
    }

    await tester.tap(find.text('New transfer'));
    await tester.pumpAndSettle();
    await choose('transfer-from', 'WA · Hall wa');
    await choose('transfer-to', 'WA · Hall wa');
    await tap(tester, 'transfer-create');
    expect(find.text('Choose two different warehouses.'), findsOneWidget);
    expect(sent, isEmpty);

    await choose('transfer-to', 'WB · Hall wb');
    fail = true;
    await tap(tester, 'transfer-create');
    expect(find.text('Not now.'), findsOneWidget);
    fail = false;
    await tap(tester, 'transfer-create');
    expect(sent, hasLength(2));
    expect(sent.last.$2['id'], sent.first.$2['id']);
    expect(sent.last.$2['to_warehouse_id'], 'wb');
    expect(find.text('TRANSFER t1'), findsOneWidget);

    // Back on the list the new draft shows.
    GoRouter.of(tester.element(find.text('TRANSFER t1'))).pop();
    await tester.pumpAndSettle();
    final last = http.requests.lastIndexOf(
      'GET /api/v1/inventory/warehouse-transfers',
    );
    expect(http.queries[last]['status'], isNull);
  });

  testWidgets('goods are scanned on a draft, which is then sent', (
    tester,
  ) async {
    await pump(tester);
    expect(find.byKey(const ValueKey('transfer-no-goods')), findsOneWidget);
    // Where from is not clear yet: the warehouse has two locations.
    await scan(tester, _goods('p1'));
    expect(find.textContaining('are taken from first'), findsOneWidget);
    await scan(tester, _place('wb-B1'));
    expect(find.text('wb-B1 does not fit here.'), findsOneWidget);
    await scan(tester, _place('wa-A2'));
    expect(sent, isEmpty);

    await scan(tester, _goods('p1', quantity: '12'));
    await scan(tester, _goods('p1'));
    expect(sent, hasLength(2));
    expect(sent.last.$2['lines'], [
      {'from_location_id': 'wa-A2', 'product_id': 'p1', 'quantity': '13'},
    ]);

    // A serial unit is taken from where it is, once, and only out of this warehouse.
    await scan(tester, _goods('p2'));
    expect(find.text('Scan the serial number'), findsOneWidget);
    await scan(tester, _goods('p2', unit: 'S-1', at: 'wb-B1'));
    expect(find.textContaining('CODE is not in stock'), findsOneWidget);
    await scan(tester, _goods('p2', unit: 'S-1', at: 'wa-A1'));
    expect((sent.last.$2['lines']! as List).last, {
      'from_location_id': 'wa-A1',
      'product_id': 'p2',
      'serial_unit_id': 'S-1',
      'quantity': '1',
    });
    await scan(tester, _goods('p2', unit: 'S-1', at: 'wa-A1'));
    expect(find.text('CODE is already on this transfer.'), findsOneWidget);
    expect(sent, hasLength(3));

    await tester.tap(find.byTooltip('Remove').first);
    await tester.pumpAndSettle();
    expect(sent.last.$2['lines'], hasLength(1));

    // Refused, and then sent.
    fail = true;
    await tap(tester, 'transfer-send');
    expect(find.textContaining('The goods leave WA now'), findsOneWidget);
    await tap(tester, 'transfer-confirm');
    expect(find.text('Not now.'), findsOneWidget);
    fail = false;
    transfer = _transfer('in_transit');
    await tap(tester, 'transfer-send');
    await tap(tester, 'transfer-confirm');
    expect(sent.last.$1, 'send');
    expect(sent.last.$2['version'], 1);
    expect(find.byKey(const ValueKey('transfer-receive')), findsOneWidget);
  });

  testWidgets('what arrives is counted by scanning and received', (
    tester,
  ) async {
    transfer = _transfer('in_transit');
    lines = [
      _line('l1', quantity: '10', open: '3'),
      _line('l2', open: '4', from: 'wa-A2'),
      _line(
        'l3',
        product: 'p2',
        tracking: 'serial',
        quantity: '1',
        open: '1',
        unit: 'S-1',
      ),
    ];
    await pump(tester);
    await tap(tester, 'transfer-receive');
    expect(find.textContaining('of at least one line'), findsOneWidget);
    await scan(tester, _goods('p9'));
    expect(find.text('CODE is not on this transfer.'), findsOneWidget);
    await scan(tester, _goods('p2', unit: 'S-2'));
    expect(find.text('CODE is not on this transfer.'), findsOneWidget);
    await scan(tester, _goods('p2', unit: 'S-1'));
    expect(arrived(tester, 'l3'), '1');

    // A box that does not fit on the first line goes on the second.
    await scan(tester, _goods('p1', quantity: '2'));
    await scan(tester, _goods('p1', quantity: '2'));
    expect((arrived(tester, 'l1'), arrived(tester, 'l2')), ('2', '2'));
    await scan(tester, _goods('p1', quantity: '5'));
    expect(
      find.text('Only 7 pcs of FRAME is still on its way.'),
      findsOneWidget,
    );

    // It goes to the receiving location. Without a clear answer the same moves are sent again
    // first, and what was counted in the meantime is left for the next time.
    silent = true;
    await tap(tester, 'transfer-receive');
    silent = false;
    expect(find.byKey(const ValueKey('transfer-receive')), findsNothing);
    expect(find.byKey(const ValueKey('transfer-return')), findsNothing);
    await tester.tap(find.byTooltip('Reload'));
    await tester.pumpAndSettle();
    await scan(tester, _goods('p1'));
    expect(arrived(tester, 'l1'), '3');
    await tap(tester, 'transfer-retry');
    expect(sent.map((s) => s.$1), ['receive', 'receive']);
    expect(sent.last.$2, sent.first.$2);
    final first = entries(sent.last.$2).first! as Map;
    expect(first['location_id'], 'wb-DOCK');
    expect((first['line_id'], first['quantity']), ('l1', '2'));
    expect(entries(sent.last.$2), hasLength(3));
    expect((arrived(tester, 'l1'), arrived(tester, 'l2')), ('1', ''));

    // The same quantity later is another arrival.
    await scan(tester, _place('wb-B1'));
    await scan(tester, _goods('p1'));
    await tap(tester, 'transfer-receive');
    final later = entries(sent.last.$2).single! as Map;
    expect(later['location_id'], 'wb-B1');
    expect(later['id'], isNot(first['id']));
  });

  testWidgets('too much is refused; the rest is sent back or written off', (
    tester,
  ) async {
    transfer = _transfer('in_transit', expected: '2026-12-02');
    lines = [_line('l1', open: '3')];
    await pump(tester);
    expect(find.byKey(const ValueKey('transfer-late')), findsOneWidget);
    await tester.enterText(
      find.byKey(const ValueKey('transfer-quantity-l1')),
      '4',
    );
    await tap(tester, 'transfer-return');
    expect(find.textContaining('Only 3 pcs of FRAME'), findsOneWidget);

    await tap(tester, 'transfer-all');
    expect(arrived(tester, 'l1'), '3');
    await tap(tester, 'transfer-return');
    await tap(tester, 'transfer-confirm');
    expect(sent.single.$1, 'return');
    expect((entries(sent.single.$2).single! as Map)['location_id'], 'wa-A1');

    await tap(tester, 'transfer-all');
    await tap(tester, 'transfer-write-off');
    // Not without saying what happened.
    await tap(tester, 'transfer-loss-confirm');
    expect(sent, hasLength(1));
    await tester.enterText(
      find.byKey(const ValueKey('transfer-loss-note')),
      'Stolen',
    );
    await tester.pumpAndSettle();
    await tap(tester, 'transfer-loss-confirm');
    expect(sent.last.$1, 'write-off');
    expect(sent.last.$2['note'], 'Stolen');
  });

  testWidgets(
    'a scan while goods are booked waits; behind a dialog it is refused',
    (tester) async {
      transfer = _transfer('in_transit');
      lines = [_line('l1', open: '5')];
      await pump(tester);
      await scan(tester, _goods('p1', quantity: '2'));
      final answer = hold = Completer<void>();
      await tester.tap(find.byKey(const ValueKey('transfer-receive')));
      await tester.pump(const Duration(milliseconds: 50));
      container.read(scanServiceProvider).add('CODE', ScanSource.intent);
      await tester.pump(const Duration(milliseconds: 50));
      expect(arrived(tester, 'l1'), '2');
      answer.complete();
      hold = null;
      await tester.pumpAndSettle();
      expect(sent, hasLength(1));
      expect(arrived(tester, 'l1'), '2', reason: 'the scan made meanwhile');

      await tap(tester, 'transfer-return');
      await scan(tester, _goods('p1', quantity: '2'));
      expect(find.textContaining('That scan was not used'), findsOneWidget);
      expect(arrived(tester, 'l1'), '2');
    },
  );

  testWidgets('a line that somebody else finished does not block the others', (
    tester,
  ) async {
    transfer = _transfer('in_transit');
    lines = [_line('l1', open: '3'), _line('l2', product: 'p2', open: '4')];
    await pump(tester);
    for (final id in ['l1', 'l2']) {
      await tester.enterText(
        find.byKey(ValueKey('transfer-quantity-$id')),
        '2',
      );
    }
    lines = [_line('l1'), _line('l2', product: 'p2', open: '4')];
    await tester.tap(find.byTooltip('Reload'));
    await tester.pumpAndSettle();
    await tap(tester, 'transfer-receive');
    expect((entries(sent.single.$2).single! as Map)['line_id'], 'l2');
  });

  testWidgets('leaving while goods are booked ends the scans that wait', (
    tester,
  ) async {
    transfer = _transfer('in_transit');
    lines = [_line('l1', open: '5')];
    await pump(tester);
    await scan(tester, _goods('p1'));
    final answer = hold = Completer<void>();
    await tester.tap(find.byKey(const ValueKey('transfer-receive')));
    await tester.pump(const Duration(milliseconds: 50));
    container.read(scanServiceProvider).add('CODE', ScanSource.intent);
    await tester.pump(const Duration(milliseconds: 50));
    await tester.pumpWidget(const SizedBox());
    answer.complete();
    await tester.pumpAndSettle();
    expect(sent, hasLength(1));
  });

  testWidgets('the list follows changes made in another tab', (tester) async {
    final http = await pump(
      tester,
      home: const WarehouseTransfersPage(),
      size: const Size(1400, 900),
    );
    int loads() => http.requests
        .where((r) => r == 'GET /api/v1/inventory/warehouse-transfers')
        .length;
    final before = loads();
    container.read(transferChangesProvider.notifier).add();
    await tester.pumpAndSettle();
    expect(loads(), before + 1);
  });

  testWidgets('a draft that somebody else changed is shown again', (
    tester,
  ) async {
    lines = [_line('l1', quantity: '3')];
    await pump(tester);
    await scan(tester, _place('wa-A1'));
    lines = [_line('l1', quantity: '3'), _line('l2', product: 'p2')];
    transfer = {..._transfer('draft', lines: 2), 'version': 2};
    fail = true;
    final before = gets;
    await scan(tester, _goods('p1'));
    expect(sent.single.$2['version'], 1);
    expect(gets, before + 1);
    expect(find.text('Not now.'), findsOneWidget);
    expect(find.byKey(const ValueKey('transfer-line-l2')), findsOneWidget);
    fail = false;
    await scan(tester, _goods('p1'));
    expect(sent.last.$2['version'], 2);
    expect(sent.last.$2['lines'], hasLength(2));
  });

  testWidgets('rights decide what can be done', (tester) async {
    transfer = _transfer('in_transit');
    lines = [_line('l1', open: '3')];
    await pump(
      tester,
      http: server(rights: const ['inventory.read', 'inventory.write']),
    );
    expect(find.byKey(const ValueKey('transfer-receive')), findsOneWidget);
    expect(find.byKey(const ValueKey('transfer-write-off')), findsNothing);
    await tester.pumpWidget(const SizedBox());
    await pump(tester, http: server(rights: const ['inventory.read']));
    expect(find.byKey(const ValueKey('transfer-receive')), findsNothing);
    expect(find.byKey(const ValueKey('transfer-quantity-l1')), findsNothing);
    expect(find.byKey(const ValueKey('transfer-line-l1')), findsOneWidget);
  });
}
