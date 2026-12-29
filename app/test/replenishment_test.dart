import 'dart:async';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';
import 'package:tradocraft_app/app/api.dart';
import 'package:tradocraft_app/app/session.dart';
import 'package:tradocraft_app/features/field/offline/kv_store.dart';
import 'package:tradocraft_app/features/inventory/replenishment_levels_page.dart';
import 'package:tradocraft_app/features/inventory/replenishment_page.dart';
import 'package:tradocraft_app/l10n/app_localizations.dart';
import 'package:tradocraft_app/shared/scan/scan_service.dart';

import 'fake_http.dart';

typedef Json = Map<String, Object?>;

Json _location(String id, String purpose) => {
  'id': id,
  'warehouse_id': 'w1',
  'code': id.toUpperCase(),
  'name': '',
  'barcode': id,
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

final _warehouse = {
  'id': 'w1',
  'code': 'WH1',
  'name': 'Main',
  'kind': 'warehouse',
  'assigned_user_id': null,
  'assigned_user_name': null,
  'active': true,
  'locations': [
    _location('s1', 'storage'),
    _location('s2', 'storage'),
    _location('p1', 'picking'),
    _location('p2', 'picking'),
  ],
};

Json _from(String id, String quantity, {List<Object?> units = const []}) => {
  'location_id': id,
  'location': 'WH1/${id.toUpperCase()}',
  'lot_id': null,
  'lot_number': null,
  'expiry_date': null,
  'quantity': quantity,
  'serial_units': units,
};

Json _line(
  String level, {
  String product = 'f',
  String to = 'p1',
  String tracking = 'none',
  List<Json> from = const [],
  bool noRoom = false,
}) => {
  'level_id': level,
  'product_id': product,
  'product_code': product == 'f' ? 'FRAME' : 'PUMP',
  'product_name': 'Something',
  'unit': 'pcs',
  'tracking': tracking,
  'location_id': to,
  'location': 'WH1/${to.toUpperCase()}',
  'on_hand': '1.0000',
  'min_quantity': '4.0000',
  'max_quantity': '12.0000',
  'quantity': '11.0000',
  'proposals': from,
  'no_room': noRoom,
};

Json _place(String id) => {
  'code': id,
  'matches': [
    {'kind': 'location', 'id': id, 'label': id, 'location_id': id},
  ],
};

Json _goods(String product, {String? unit}) => {
  'code': product,
  'matches': [
    {
      'kind': unit == null ? 'product' : 'serial_unit',
      'id': unit ?? product,
      'label': product,
      'product_id': product,
      'serial_unit_id': unit,
    },
  ],
};

const _move = {
  'id': 'm1',
  'seq': 1,
  'kind': 'transfer',
  'occurred_at': '2026-12-01T10:00:00Z',
  'product_id': 'f',
  'product_code': 'FRAME',
  'product_name': 'Something',
  'unit': 'pcs',
  'quantity': '5',
  'from_location_id': 's1',
  'from_location': 'WH1/S1',
  'from_kind': 'internal',
  'to_location_id': 'p1',
  'to_location': 'WH1/P1',
  'to_kind': 'internal',
  'reason': 'replenishment',
  'note': '',
  'created_at': '2026-12-01T10:00:00Z',
  'created_by_name': 'Ann',
};

const _level = {
  'id': 'v1',
  'warehouse_id': 'w1',
  'location_id': 'p1',
  'location': 'WH1/P1',
  'product_id': 'f',
  'product_code': 'FRAME',
  'product_name': 'Something',
  'unit': 'pcs',
  'min_quantity': '4.0000',
  'max_quantity': '12.0000',
};

void main() {
  late Json match;
  late List<Json> lines;
  late List<Map<Object?, Object?>> sent;
  late Json me;
  late Object? Function() answer;
  late FutureOr<Object?> Function() list;
  late ProviderContainer container;
  late FutureOr<Object?> warehouses;

  setUp(() {
    match = {'code': 'x', 'matches': <Object?>[]};
    lines = [
      _line('v1', from: [_from('s1', '5.0000'), _from('s2', '6.0000')]),
    ];
    sent = [];
    warehouses = [_warehouse];
    answer = () => _move;
    list = () => {'warehouse_id': 'w1', 'has_levels': true, 'lines': lines};
  });

  FakeHttp server({
    List<String> rights = const [
      'inventory.read',
      'inventory.write',
      'inventory.admin',
    ],
    bool hasLevels = true,
  }) {
    me = meJson(rights);
    return FakeHttp({
      'GET /api/v1/me': (_) => me,
      'GET /api/v1/inventory/warehouses': (_) => warehouses,
      'GET /api/v1/inventory/scan': (_) => match,
      'GET /api/v1/inventory/replenishment': (_) => hasLevels
          ? list()
          : {'warehouse_id': 'w1', 'has_levels': false, 'lines': lines},
      'POST /api/v1/inventory/replenishment': (b) {
        sent.add(b! as Map<Object?, Object?>);
        return answer();
      },
      'GET /api/v1/inventory/replenishment/levels': (_) => [_level],
      'PUT /api/v1/inventory/replenishment/levels/v1': (b) {
        sent.add(b! as Map<Object?, Object?>);
        return _level;
      },
      'DELETE /api/v1/inventory/replenishment/levels/v1': (_) {
        sent.add({'deleted': 'v1'});
        return null;
      },
    });
  }

  Future<void> pump(
    WidgetTester tester,
    FakeHttp http,
    Widget home, {
    bool settle = true,
  }) async {
    tester.view.physicalSize = const Size(420, 1800);
    tester.view.devicePixelRatio = 1;
    addTearDown(tester.view.reset);
    await tester.pumpWidget(
      ProviderScope(
        overrides: [
          dioProvider.overrideWithValue(fakeDio(http)),
          kvStoreProvider.overrideWithValue(MemoryKvStore()),
        ],
        child: MaterialApp.router(
          localizationsDelegates: AppLocalizations.localizationsDelegates,
          supportedLocales: AppLocalizations.supportedLocales,
          routerConfig: GoRouter(
            routes: [
              GoRoute(
                path: '/',
                builder: (_, _) => Scaffold(body: home),
              ),
            ],
          ),
        ),
      ),
    );
    settle ? await tester.pumpAndSettle() : await tester.pump();
    container = ProviderScope.containerOf(tester.element(find.byWidget(home)));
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

  testWidgets('says there are no warehouses only once that is known', (
    tester,
  ) async {
    warehouses = Completer<Object?>().future;
    final none = find.textContaining('No warehouses yet');
    await pump(tester, server(), const ReplenishmentPage(), settle: false);
    await tester.pump(const Duration(seconds: 1));
    expect(none, findsNothing);
    expect(find.byType(CircularProgressIndicator), findsOneWidget);

    await tester.pumpWidget(const SizedBox());
    warehouses = <Object?>[];
    await pump(tester, server(), const ReplenishmentPage());
    expect(none, findsOneWidget);
  });

  testWidgets('scanning the goods and the picking location moves them', (
    tester,
  ) async {
    await pump(tester, server(), const ReplenishmentPage());
    await scan(tester, _place('p1'));
    expect(find.text('Scan or choose the goods first.'), findsOneWidget);
    await scan(tester, _goods('zzz'));
    expect(find.text('CODE is not on this list.'), findsOneWidget);

    await scan(tester, _goods('f'));
    expect(find.text('FRAME: take it from WH1/S1 to WH1/P1'), findsOneWidget);
    // Not there, but here.
    await scan(tester, _place('p2'));
    expect(sent, isEmpty);
    lines = [
      _line('v1', from: [_from('s2', '6.0000')]),
    ];
    await scan(tester, _place('p1'));
    expect(sent.single['from_location_id'], 's1');
    expect(sent.single['to_location_id'], 'p1');
    expect(sent.single['quantity'], '5');
    expect(find.text('5 pcs FRAME moved to WH1/P1'), findsOneWidget);

    // Standing at the storage location, its code shows what to take there.
    await scan(tester, _place('s2'));
    lines = [];
    await scan(tester, _place('p1'));
    expect(sent.last['from_location_id'], 's2');
    expect(sent.last['id'], isNot(sent.first['id']));
    expect(
      find.text('No location with a minimum needs filling.'),
      findsOneWidget,
    );
  });

  testWidgets('without an answer the same move is sent again first', (
    tester,
  ) async {
    await pump(tester, server(), const ReplenishmentPage());
    await scan(tester, _goods('f'));
    answer = () => const FakeStatus(502, 'no answer');
    await scan(tester, _place('p1'));
    await tester.enterText(
      find.byKey(const ValueKey('replenish-quantity')),
      '3',
    );
    // Neither a scan nor the button books anything else.
    await scan(tester, _place('p1'));
    expect(find.textContaining('That scan was not used'), findsOneWidget);
    await tap(tester, 'replenish-confirm');
    expect(sent, hasLength(1));
    answer = () => _move;
    await tap(tester, 'replenish-retry');
    expect(sent, hasLength(2));
    expect(sent.last, sent.first);
    expect(find.byKey(const ValueKey('replenish-retry')), findsNothing);

    // A refusal is an answer: the next one is a new move.
    answer = () =>
        const FakeStatus(409, {'error': 'conflict', 'message': 'No room.'});
    await tap(tester, 'replenish-confirm');
    expect(find.text('No room.'), findsOneWidget);
    expect(find.byKey(const ValueKey('replenish-retry')), findsNothing);
    answer = () => _move;
    await tap(tester, 'replenish-confirm');
    expect(sent[3]['id'], isNot(sent[2]['id']));
  });

  testWidgets('a scan while a move is booked is refused, not lost silently', (
    tester,
  ) async {
    await pump(tester, server(), const ReplenishmentPage());
    await scan(tester, _goods('f'));
    final hold = Completer<Object?>();
    answer = () => hold.future;
    await tester.tap(find.byKey(const ValueKey('replenish-confirm')));
    await tester.pump(const Duration(milliseconds: 50));
    container.read(scanServiceProvider).add('CODE', ScanSource.intent);
    await tester.pump(const Duration(milliseconds: 50));
    expect(find.textContaining('That scan was not used'), findsOneWidget);
    hold.complete(_move);
    await tester.pumpAndSettle();
    expect(sent, hasLength(1));
  });

  testWidgets('goods for two locations go to the one that is scanned', (
    tester,
  ) async {
    lines = [
      _line('v1', from: [_from('s1', '5.0000')]),
      _line('v2', to: 'p2', from: [_from('s1', '2.0000')]),
    ];
    await pump(tester, server(), const ReplenishmentPage());
    await scan(tester, _goods('f'));
    await scan(tester, _place('p2'));
    // The quantity is another one, so it is shown before anything is booked.
    expect(sent, isEmpty);
    expect(find.text('FRAME: take it from WH1/S1 to WH1/P2'), findsOneWidget);
    await scan(tester, _place('p2'));
    expect(sent.single['to_location_id'], 'p2');
    expect(sent.single['quantity'], '2');
  });

  testWidgets('leaving the page does not forget a move without an answer', (
    tester,
  ) async {
    final open = ValueNotifier(true);
    addTearDown(open.dispose);
    await pump(
      tester,
      server(),
      ValueListenableBuilder(
        valueListenable: open,
        builder: (_, on, _) =>
            on ? const ReplenishmentPage() : const SizedBox(),
      ),
    );
    await scan(tester, _goods('f'));
    final hold = Completer<Object?>();
    answer = () => hold.future;
    await tester.tap(find.byKey(const ValueKey('replenish-confirm')));
    await tester.pump(const Duration(milliseconds: 50));
    open.value = false;
    await tester.pumpAndSettle();
    open.value = true;
    await tester.pumpAndSettle();
    // Still under way: nothing else is booked, and trying again sends the same move.
    await scan(tester, _goods('f'));
    expect(find.byKey(const ValueKey('replenish-current')), findsNothing);
    answer = () => const FakeStatus(502, 'no answer');
    await tap(tester, 'replenish-retry');
    expect(sent, hasLength(2));
    expect(sent.last, sent.first);
    // The list on the screen is from before the move: nothing is booked with it.
    final good = list;
    final fresh = Completer<Object?>();
    list = () => fresh.future;
    hold.complete(_move);
    await tester.pump(const Duration(milliseconds: 50));
    expect(find.byKey(const ValueKey('replenish-retry')), findsNothing);
    await tester.tap(find.byKey(const ValueKey('replenish-v1|s1|')));
    await tester.pump(const Duration(milliseconds: 50));
    expect(find.byKey(const ValueKey('replenish-current')), findsNothing);
    lines = [];
    fresh.complete(await good());
    await tester.pumpAndSettle();
    expect(find.byKey(const ValueKey('replenish-empty')), findsOneWidget);
  });

  testWidgets('signing in again keeps the move, another company does not', (
    tester,
  ) async {
    await pump(tester, server(), const ReplenishmentPage());
    final session = container.read(sessionProvider.notifier);
    Future<void> signIn(String token, String company) async {
      await session.signIn(
        Session(
          serverUrl: 'http://localhost:8080',
          accessToken: token,
          companyId: company,
        ),
      );
      // As the app does through its client, which the test replaces.
      container.invalidate(meProvider);
      await tester.pumpAndSettle();
    }

    await signIn('one', 'co');
    await scan(tester, _goods('f'));
    answer = () => const FakeStatus(502, 'no answer');
    await scan(tester, _place('p1'));
    final retry = find.byKey(const ValueKey('replenish-retry'));
    // Neither a login that ended nor a right that was withdrawn says whether it was booked.
    for (final status in [401, 403]) {
      answer = () =>
          FakeStatus(status, const {'error': 'no', 'message': 'No.'});
      await tap(tester, 'replenish-retry');
      expect(retry, findsOneWidget);
    }
    await signIn('two', 'co');
    expect(retry, findsOneWidget);
    // The goods that were chosen are not, any more.
    expect(find.byKey(const ValueKey('replenish-current')), findsNothing);
    me = {
      ...me,
      'company': {
        ...(me['company']! as Map).cast<String, Object?>(),
        'id': 'co2',
      },
    };
    await signIn('two', 'co2');
    expect(retry, findsNothing);
  });

  testWidgets('a second scan during a scanned move books nothing', (
    tester,
  ) async {
    await pump(tester, server(), const ReplenishmentPage());
    await scan(tester, _goods('f'));
    match = _place('p1');
    final scans = container.read(scanServiceProvider);
    final hold = Completer<Object?>();
    answer = () => hold.future;
    // One right behind it, before the first is looked up, and one during the move.
    scans.add('CODE', ScanSource.intent);
    scans.add('CODE', ScanSource.intent);
    await tester.pump(const Duration(milliseconds: 50));
    expect(sent, hasLength(1));
    scans.add('CODE', ScanSource.intent);
    await tester.pump(const Duration(milliseconds: 50));
    hold.complete(_move);
    await tester.pumpAndSettle();
    expect(sent, hasLength(1));
    expect(find.textContaining('That scan was not used'), findsOneWidget);
  });

  testWidgets('nothing is booked from a list that could not be refreshed', (
    tester,
  ) async {
    await pump(tester, server(), const ReplenishmentPage());
    await scan(tester, _goods('f'));
    final good = list;
    list = () => const FakeStatus(500, 'broken');
    await scan(tester, _place('p1'));
    expect(sent, hasLength(1));
    await scan(tester, _place('p1'));
    expect(sent, hasLength(1));
    list = good;
    await tester.tap(find.byTooltip('Reload'));
    await tester.pumpAndSettle();
    await scan(tester, _goods('f'));
    await scan(tester, _place('p1'));
    expect(sent, hasLength(2));
  });

  testWidgets('an old list does not replace a newer one', (tester) async {
    await pump(tester, server(), const ReplenishmentPage());
    final good = list;
    final old = Completer<Object?>();
    final before = await good();
    list = () => old.future;
    await tester.tap(find.byTooltip('Reload'));
    await tester.pump(const Duration(milliseconds: 50));
    list = good;
    lines = [];
    await tester.tap(find.byTooltip('Reload'));
    await tester.pumpAndSettle();
    expect(find.byKey(const ValueKey('replenish-empty')), findsOneWidget);
    old.complete(before);
    await tester.pumpAndSettle();
    expect(find.byKey(const ValueKey('replenish-empty')), findsOneWidget);
  });

  testWidgets('a serial product goes unit by unit', (tester) async {
    lines = [
      _line(
        'v2',
        product: 'p',
        tracking: 'serial',
        from: [
          _from(
            's1',
            '2.0000',
            units: [
              {'id': 'u1', 'serial_number': 'S-1'},
              {'id': 'u2', 'serial_number': 'S-2'},
            ],
          ),
        ],
      ),
    ];
    await pump(tester, server(), const ReplenishmentPage());
    await scan(tester, _goods('p'));
    await scan(tester, _place('p1'));
    expect(sent, isEmpty);
    await scan(tester, _goods('p', unit: 'u9'));
    expect(find.text('CODE is not on this list.'), findsOneWidget);
    await scan(tester, _goods('p', unit: 'u2'));
    await scan(tester, _place('p1'));
    expect(sent.single['serial_unit_id'], 'u2');
    expect(sent.single['quantity'], '1');
  });

  testWidgets('what storage cannot bring is shown, with the reason', (
    tester,
  ) async {
    lines = [
      // Partly.
      _line('v1', from: [_from('s1', '5.0000')]),
      _line('v2', product: 'p', to: 'p2', noRoom: true),
    ];
    await pump(
      tester,
      server(rights: const ['inventory.read']),
      const ReplenishmentPage(),
    );
    expect(
      find.textContaining('storage does not have enough free'),
      findsOneWidget,
    );
    expect(find.textContaining('does not fit here'), findsOneWidget);
    lines = [];
    await tester.pumpWidget(const SizedBox());
    await pump(tester, server(hasLevels: false), const ReplenishmentPage());
    expect(find.text('No minimum or maximum is set yet.'), findsOneWidget);
  });

  testWidgets('an administrator changes and deletes levels', (tester) async {
    await pump(
      tester,
      server(),
      const ReplenishmentLevelsPage(warehouse: 'w1'),
    );
    expect(find.text('WH1/P1 · 4 – 12 pcs'), findsOneWidget);
    await tap(tester, 'level-v1');
    await tester.enterText(find.byKey(const ValueKey('level-max')), '3');
    await tap(tester, 'level-save');
    expect(find.textContaining('a maximum that is not lower'), findsOneWidget);
    expect(sent, isEmpty);
    await tester.enterText(find.byKey(const ValueKey('level-max')), '20');
    await tap(tester, 'level-save');
    expect(sent.single, {
      'location_id': 'p1',
      'product_id': 'f',
      'min_quantity': '4',
      'max_quantity': '20',
    });
    await tap(tester, 'level-delete-v1');
    expect(sent.last, {'deleted': 'v1'});

    await tester.pumpWidget(const SizedBox());
    await pump(
      tester,
      server(rights: const ['inventory.read']),
      const ReplenishmentLevelsPage(),
    );
    expect(find.byKey(const ValueKey('level-new')), findsNothing);
    expect(find.byKey(const ValueKey('level-delete-v1')), findsNothing);
  });
}
