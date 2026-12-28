import 'dart:async';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';
import 'package:tradocraft_app/app/api.dart';
import 'package:tradocraft_app/features/inventory/put_away_page.dart';
import 'package:tradocraft_app/features/inventory/put_away_rules_page.dart';
import 'package:tradocraft_app/features/inventory/warehouses_page.dart';
import 'package:tradocraft_app/l10n/app_localizations.dart';
import 'package:tradocraft_app/shared/scan/scan_service.dart';

import 'fake_http.dart';

Map<String, Object?> _location(
  String id,
  String code, {
  String purpose = 'storage',
  String zone = '',
}) => {
  'id': id,
  'warehouse_id': 'w1',
  'code': code,
  'name': '',
  'barcode': 'WH1-$code',
  'pick_sequence': 0,
  'zone': zone,
  'purpose': purpose,
  'max_quantity': null,
  'max_weight_kg': '50.000',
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
    _location('dock', 'DOCK', purpose: 'receiving'),
    _location('a1', 'A1', zone: 'A'),
    _location('a2', 'A2', zone: 'A', purpose: 'picking'),
    _location('gate', 'GATE', purpose: 'shipping'),
  ],
};

Map<String, Object?> _line({
  String product = 'p1',
  String tracking = 'none',
  String quantity = '10.0000',
  String reserved = '0',
  List<Object?> units = const [],
  List<(String, String)> to = const [('a1', '4.0000'), ('a2', '6.0000')],
}) => {
  'product_id': product,
  'product_code': product == 'p1' ? 'FRAME' : 'PUMP',
  'product_name': 'Something',
  'unit': 'pcs',
  'tracking': tracking,
  'location_id': 'dock',
  'location': 'WH1/DOCK',
  'lot_id': null,
  'lot_number': null,
  'serial_units': units,
  'reserved': reserved,
  'quantity': quantity,
  'proposals': [
    for (final (id, quantity) in to)
      {
        'location_id': id,
        'location': 'WH1/${id.toUpperCase()}',
        'quantity': quantity,
      },
  ],
};

const _nothing = {'code': 'x', 'matches': <Object?>[]};

Map<String, Object?> _place(String id) => {
  'code': id,
  'matches': [
    {'kind': 'location', 'id': id, 'label': id, 'location_id': id},
  ],
};

Map<String, Object?> _goods(String product, {String? unit}) => {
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

void main() {
  late Map<String, Object?> match;
  late List<Map<String, Object?>> lines;
  late List<Map<Object?, Object?>> sent;
  late bool fail;
  // What the server answers instead, when a test says so.
  late Object? Function()? answer;
  late ProviderContainer container;

  setUp(() {
    match = _nothing;
    lines = [_line()];
    sent = [];
    fail = false;
    answer = null;
  });

  FakeHttp server({
    List<String> rights = const [
      'inventory.read',
      'inventory.write',
      'inventory.admin',
    ],
    Map<String, Object? Function(Object?)> more = const {},
  }) => FakeHttp({
    'GET /api/v1/me': (_) => meJson(rights),
    'GET /api/v1/inventory/warehouses': (_) => [_warehouse],
    'GET /api/v1/inventory/scan': (_) => match,
    'GET /api/v1/inventory/put-away': (_) => {
      'warehouse_id': 'w1',
      'has_receiving': true,
      'lines': lines,
    },
    'POST /api/v1/inventory/put-away': (b) {
      sent.add(b! as Map<Object?, Object?>);
      if (answer != null) return answer!();
      return fail
          ? const FakeStatus(409, {'error': 'conflict', 'message': 'No room.'})
          : _move;
    },
    ...more,
  });

  Future<void> pump(WidgetTester tester, FakeHttp http, Widget home) async {
    tester.view.physicalSize = const Size(420, 1800);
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
            ],
          ),
        ),
      ),
    );
    await tester.pumpAndSettle();
    container = ProviderScope.containerOf(tester.element(find.byWidget(home)));
  }

  Future<void> scan(WidgetTester tester, Map<String, Object?> what) async {
    match = what;
    container.read(scanServiceProvider).add('CODE', ScanSource.intent);
    await tester.pumpAndSettle();
  }

  testWidgets('scanning the goods and the proposed place puts them away', (
    tester,
  ) async {
    await pump(tester, server(), const PutAwayPage());
    expect(find.textContaining('WH1/A1 (4 pcs), WH1/A2'), findsOneWidget);
    await scan(tester, _place('a1'));
    expect(find.text('Scan or choose the goods first.'), findsOneWidget);
    await scan(tester, _goods('p9'));
    expect(
      find.text('CODE is not waiting to be put away here.'),
      findsOneWidget,
    );

    await scan(tester, _goods('p1'));
    expect(find.byKey(const ValueKey('put-away-current')), findsOneWidget);
    await scan(tester, _place('gate'));
    expect(sent, isEmpty);
    lines = [
      _line(quantity: '6.0000', to: [('a2', '6.0000')]),
    ];
    await scan(tester, _place('a1'));
    expect(sent.single['to_location_id'], 'a1');
    expect(sent.single['from_location_id'], 'dock');
    expect(sent.single['quantity'], '4');
    expect(find.text('4 pcs FRAME put away at WH1/A1'), findsOneWidget);
    // The rest is next, with its own place.
    await scan(tester, _place('a2'));
    expect(sent.last['quantity'], '6');
    expect(sent.last['id'], isNot(sent.first['id']));
  });

  testWidgets('another place than proposed is asked about first', (
    tester,
  ) async {
    await pump(tester, server(), const PutAwayPage());
    await scan(tester, _goods('p1'));
    await scan(tester, _place('a2'));
    expect(sent, isEmpty);
    expect(find.textContaining('is not the place that was'), findsOneWidget);

    // A refusal is shown and is an answer: nothing was booked, so the next one is a new move.
    fail = true;
    await scan(tester, _place('a2'));
    expect(find.text('No room.'), findsOneWidget);
    fail = false;
    await tester.tap(find.byKey(const ValueKey('put-away-confirm')));
    await tester.pumpAndSettle();
    expect(sent, hasLength(2));
    expect(sent.last['id'], isNot(sent.first['id']));
    expect(find.textContaining('put away at WH1/A2'), findsOneWidget);
  });

  testWidgets('a serial product goes unit by unit', (tester) async {
    lines = [
      _line(
        product: 'p2',
        tracking: 'serial',
        quantity: '2',
        to: [('a1', '2')],
        units: [
          {'id': 'u1', 'serial_number': 'S-1'},
          {'id': 'u2', 'serial_number': 'S-2'},
        ],
      ),
    ];
    await pump(tester, server(), const PutAwayPage());
    await scan(tester, _goods('p2'));
    await scan(tester, _place('a1'));
    expect(sent, isEmpty);
    await scan(tester, _goods('p2', unit: 'u2'));
    await scan(tester, _place('a1'));
    expect(sent.single['serial_unit_id'], 'u2');
    expect(sent.single['quantity'], '1');
  });

  testWidgets('without an answer the same move is sent again first', (
    tester,
  ) async {
    lines = [
      _line(quantity: '4', to: [('a1', '4')]),
      _line(product: 'p2', quantity: '2', to: [('a2', '2')]),
    ];
    final open = ValueNotifier(true);
    addTearDown(open.dispose);
    await pump(
      tester,
      server(),
      ValueListenableBuilder(
        valueListenable: open,
        builder: (_, on, _) => on ? const PutAwayPage() : const SizedBox(),
      ),
    );
    await scan(tester, _goods('p1'));
    answer = () => const FakeStatus(502, 'no answer');
    await scan(tester, _place('a1'));
    // Nothing else goes first, also after leaving the page.
    await scan(tester, _goods('p2'));
    expect(find.textContaining('That scan was not used'), findsOneWidget);
    open.value = false;
    await tester.pumpAndSettle();
    open.value = true;
    await tester.pumpAndSettle();
    await scan(tester, _goods('p2'));
    await scan(tester, _place('a2'));
    expect(sent, hasLength(1));
    answer = null;
    final retry = find.byKey(const ValueKey('put-away-retry'));
    await tester.tap(retry);
    await tester.pumpAndSettle();
    expect(sent, hasLength(2));
    expect(sent.last, sent.first);
    expect(retry, findsNothing);
    await scan(tester, _goods('p2'));
    await scan(tester, _place('a2'));
    expect(sent.last['product_id'], 'p2');
    expect(sent.last['id'], isNot(sent.first['id']));
  });

  testWidgets('scanning the place twice puts the goods away once', (
    tester,
  ) async {
    await pump(tester, server(), const PutAwayPage());
    await scan(tester, _goods('p1'));
    await tester.enterText(
      find.byKey(const ValueKey('put-away-quantity')),
      '1',
    );
    match = _place('a1');
    final hold = Completer<Object?>();
    answer = () => hold.future;
    final scans = container.read(scanServiceProvider)
      ..add('CODE', ScanSource.intent)
      ..add('CODE', ScanSource.intent);
    await tester.pump(const Duration(milliseconds: 50));
    scans.add('CODE', ScanSource.intent);
    await tester.pump(const Duration(milliseconds: 50));
    hold.complete(_move);
    await tester.pumpAndSettle();
    expect(sent.single['quantity'], '1');
    expect(find.textContaining('That scan was not used'), findsOneWidget);
  });

  testWidgets('a code that is both goods and a place books nothing', (
    tester,
  ) async {
    await pump(tester, server(), const PutAwayPage());
    await scan(tester, _goods('p1'));
    await scan(tester, {
      'code': 'a1',
      'matches': [
        ...(_goods('p2')['matches']! as List<Object?>),
        ...(_place('a1')['matches']! as List<Object?>),
      ],
    });
    expect(sent, isEmpty);
    // The next scan is handled as usual.
    await scan(tester, _place('a1'));
    expect(sent, hasLength(1));
  });

  testWidgets('a serial number that is not known does not pass for another', (
    tester,
  ) async {
    lines = [
      _line(
        product: 'p2',
        tracking: 'serial',
        quantity: '1',
        to: [('a1', '1')],
        units: [
          {'id': 'u1', 'serial_number': 'S-1'},
        ],
      ),
    ];
    await pump(tester, server(), const PutAwayPage());
    await scan(tester, _goods('p2', unit: 'u1'));
    await scan(tester, {
      'code': 'x',
      'matches': [
        {
          'kind': 'product',
          'id': 'p2',
          'label': 'p2',
          'product_id': 'p2',
          'serial_number': 'UNKNOWN',
        },
      ],
    });
    expect(
      find.text('CODE is not waiting to be put away here.'),
      findsOneWidget,
    );
    expect(sent, isEmpty);
  });

  testWidgets('reserved goods stay, and a reader only looks', (tester) async {
    lines = [_line(quantity: '0', reserved: '3', to: [])];
    await pump(
      tester,
      server(rights: const ['inventory.read']),
      const PutAwayPage(),
    );
    expect(
      find.textContaining('3 pcs reserved for orders stays here'),
      findsOneWidget,
    );
    expect(find.byType(TextField), findsNothing);
  });

  testWidgets('a rule names goods and a place', (tester) async {
    Map<Object?, Object?>? created;
    final http = server(
      more: {
        'GET /api/v1/product-families': (_) => <Object?>[],
        'GET /api/v1/inventory/put-away/rules': (_) => [
          if (created != null)
            {
              'id': 'r1',
              'warehouse_id': 'w1',
              'product_id': null,
              'product_code': null,
              'product_name': null,
              'family_id': null,
              'family_name': null,
              'location_id': null,
              'location': null,
              'zone': 'A',
              'position': 0,
            },
        ],
        'POST /api/v1/inventory/put-away/rules': (b) {
          created = b! as Map<Object?, Object?>;
          return {'id': 'r1', 'warehouse_id': 'w1', 'position': 0};
        },
      },
    );
    await pump(tester, http, const PutAwayRulesPage());
    expect(find.text('There are no rules yet.'), findsOneWidget);
    await tester.tap(find.byKey(const ValueKey('rule-new')));
    await tester.pumpAndSettle();
    await tester.tap(find.byKey(const ValueKey('rule-save')));
    await tester.pumpAndSettle();
    expect(created, isNull);
    await tester.tap(find.byKey(const ValueKey('rule-place')));
    await tester.pumpAndSettle();
    // No goods are kept at the gate or the dock.
    expect(find.text('GATE'), findsNothing);
    expect(find.text('DOCK'), findsNothing);
    await tester.tap(find.text('Any place in zone A').last);
    await tester.pumpAndSettle();
    await tester.tap(find.byKey(const ValueKey('rule-save')));
    await tester.pumpAndSettle();
    expect(created!['zone'], 'A');
    expect(created!['location_id'], isNull);
    expect(find.byKey(const ValueKey('rule-r1')), findsOneWidget);
    expect(find.text('Everything'), findsOneWidget);
  });

  testWidgets('a location gets a type and limits', (tester) async {
    Map<Object?, Object?>? saved;
    final http = server(
      more: {
        'PUT /api/v1/inventory/locations/a1': (b) {
          saved = b! as Map<Object?, Object?>;
          return _location('a1', 'A1');
        },
      },
    );
    await pump(tester, http, const WarehousesPage());
    expect(find.textContaining('Receiving'), findsOneWidget);
    await tester.tap(find.text('A1'));
    await tester.pumpAndSettle();
    await tester.tap(find.byKey(const ValueKey('location-purpose')));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Quarantine').last);
    await tester.pumpAndSettle();
    expect(find.textContaining('cannot be reserved'), findsOneWidget);
    await tester.enterText(
      find.byKey(const ValueKey('location-max-quantity')),
      '12.5',
    );
    await tester.enterText(
      find.byKey(const ValueKey('location-max-weight')),
      '',
    );
    await tester.tap(find.byKey(const ValueKey('location-mixed-products')));
    await tester.tap(find.byKey(const ValueKey('location-save')));
    await tester.pumpAndSettle();
    expect(saved!['purpose'], 'quarantine');
    expect(saved!['max_quantity'], '12.5');
    expect(saved!['max_weight_kg'], '0');
    expect(saved!['mixed_products'], false);
  });
}

const _move = {
  'id': 'm1',
  'seq': 1,
  'product_id': 'p1',
  'product_code': 'FRAME',
  'product_name': 'Something',
  'unit': 'pcs',
  'quantity': '4',
  'from_location_id': 'dock',
  'from_location': 'WH1/DOCK',
  'from_kind': 'internal',
  'to_location_id': 'a1',
  'to_location': 'WH1/A1',
  'to_kind': 'internal',
  'kind': 'transfer',
  'reason': 'put_away',
  'note': '',
  'occurred_at': '2099-01-01T10:00:00Z',
  'created_by_name': 'Sam',
  'created_at': '2099-01-01T10:00:00Z',
};
