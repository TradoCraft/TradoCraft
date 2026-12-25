import 'dart:async';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';
import 'package:tradocraft_app/app/api.dart';
import 'package:tradocraft_app/features/delivery/pack_screen.dart';
import 'package:tradocraft_app/features/delivery/pick_lists_page.dart';
import 'package:tradocraft_app/features/delivery/pick_screen.dart';
import 'package:tradocraft_app/features/delivery/wave_page.dart';
import 'package:tradocraft_app/features/tutorial/targets.dart';
import 'package:tradocraft_app/l10n/app_localizations.dart';
import 'package:tradocraft_app/shared/scan/scan_service.dart';

import 'fake_http.dart';

const _pickRights = ['delivery.read', 'delivery.write', 'delivery.ship'];

Map<String, Object?> _summary({String status = 'open', int open = 2}) => {
  'id': 'pl1',
  'number': 'PL2099-00001',
  'wave_number': null,
  'status': status,
  'warehouse_id': 'w1',
  'warehouse_code': 'WH1',
  'zone': '',
  'assigned_to': null,
  'assigned_to_name': null,
  'notes': '',
  'note_count': 1,
  'line_count': 2,
  'open_count': open,
  'created_at': '2099-01-01T10:00:00Z',
  'closed_at': null,
};

Map<String, Object?> _line(
  String id, {
  String product = 'p1',
  String quantity = '6',
  String location = 'l1',
  String tracking = 'none',
  String? lotId,
  String? serialId,
  String status = 'open',
  String? picked,
  String? reason,
  String reallocated = '0',
}) => {
  'id': id,
  'delivery_note_id': 'n1',
  'delivery_note_number': 'DN2099-00001',
  'customer_name': 'Alpha',
  'product_id': product,
  'product_code': product == 'p1' ? 'FRAME' : 'BOLT',
  'product_name': 'Something',
  'tracking': tracking,
  'unit': 'pcs',
  'quantity': quantity,
  'location_id': location,
  'location': location == 'l1' ? 'WH1/A-01' : 'WH1/B-02',
  'zone': '',
  'lot_id': lotId,
  'lot_number': lotId == null ? null : 'L-$lotId',
  'serial_unit_id': serialId,
  'serial_number': serialId == null ? null : 'SN-$serialId',
  'status': status,
  'picked_quantity': picked,
  'short_reason': reason,
  'short_note': '',
  'reallocated_quantity': reallocated,
  'picked_at': null,
};

Map<String, Object?> _list(List<Map<String, Object?>> lines) {
  final open = lines.where((l) => l['status'] == 'open').length;
  return {
    ..._summary(status: open == 0 ? 'completed' : 'open', open: open),
    'line_count': lines.length,
    'lines': lines,
  };
}

Map<String, Object?> _location(String id, String code) => {
  'code': code,
  'matches': [
    {'kind': 'location', 'id': id, 'label': code, 'location_id': id},
  ],
};

Map<String, Object?> _product(
  String id, {
  String quantity = '1',
  String? lotId,
  String? serialId,
}) => {
  'code': 'x',
  'matches': [
    {
      'kind': lotId == null ? 'product' : 'lot',
      'id': lotId ?? id,
      'label': id,
      'product_id': id,
      'product_code': id,
      'quantity': quantity,
      'lot_id': lotId,
      'lot_number': lotId == null ? null : 'L-$lotId',
      'serial_unit_id': serialId,
      'serial_number': serialId == null ? null : 'SN-$serialId',
    },
  ],
};

const _shippedNote = {
  'id': 'n1',
  'number': 'DN2099-00001',
  'order_id': 'o1',
  'order_number': 'ORD-1',
  'order_revision': 0,
  'customer_id': 'c1',
  'customer_name': 'Alpha',
  'status': 'shipped',
  'planned_date': null,
  'ship_to': {
    'name': 'Alpha',
    'street': '',
    'postal_code': '',
    'city': '',
    'country_code': 'BE',
  },
  'carrier': 'DHL',
  'tracking_number': 'JJBE01',
  'notes': '',
  'planned_on_closure': false,
  'closure_override_reason': null,
  'closure_warning': null,
  'shipped_at': '2099-01-02T10:00:00Z',
  'created_at': '2099-01-01T10:00:00Z',
  'updated_at': '2099-01-02T10:00:00Z',
  'open_picks': 0,
  'package_count': 1,
  'lines': <Object?>[],
};

const _nothing = {'code': 'x', 'matches': <Object?>[]};

/// A phone or handheld, unless [size] says otherwise.
Future<ProviderContainer> _pump(
  WidgetTester tester,
  FakeHttp http,
  Widget home, {
  Size size = const Size(400, 1600),
}) async {
  tester.view.physicalSize = size;
  tester.view.devicePixelRatio = 1;
  addTearDown(tester.view.reset);
  final router = GoRouter(
    routes: [
      GoRoute(
        path: '/',
        builder: (_, _) => Scaffold(body: home),
      ),
      GoRoute(
        path: '/delivery/pick-lists',
        builder: (_, _) => const Scaffold(body: Text('the lists')),
      ),
      GoRoute(
        path: '/delivery/:id/pack',
        builder: (_, s) =>
            Scaffold(body: Text('pack ${s.pathParameters['id']}')),
      ),
    ],
  );
  await tester.pumpWidget(
    ProviderScope(
      overrides: [dioProvider.overrideWithValue(fakeDio(http))],
      child: MaterialApp.router(
        localizationsDelegates: AppLocalizations.localizationsDelegates,
        supportedLocales: AppLocalizations.supportedLocales,
        routerConfig: router,
      ),
    ),
  );
  await tester.pumpAndSettle();
  return ProviderScope.containerOf(tester.element(find.byWidget(home)));
}

void main() {
  /// What the next scan is.
  late Map<String, Object?> match;
  late ProviderContainer container;

  /// A scan of a handheld, whatever has the focus.
  Future<void> scan(WidgetTester tester, Map<String, Object?> what) async {
    match = what;
    container.read(scanServiceProvider).add('CODE', ScanSource.intent);
    await tester.pumpAndSettle();
  }

  setUp(() => match = _nothing);

  group('picking', () {
    late List<Map<String, Object?>> lines;
    FakeHttp server({List<String> rights = _pickRights}) => FakeHttp({
      'GET /api/v1/me': (_) => meJson(rights),
      'GET /api/v1/inventory/scan': (_) => match,
      'GET /api/v1/pick-lists/pl1': (_) => _list(lines),
      for (final id in ['a', 'b'])
        'POST /api/v1/pick-lists/pl1/lines/$id/confirm': (b) {
          final body = b! as Map;
          lines = [
            for (final l in lines)
              if (l['id'] == id)
                {
                  ...l,
                  'status': body['short_reason'] == null ? 'picked' : 'short',
                  'picked_quantity': body['quantity'],
                  'short_reason': body['short_reason'],
                }
              else
                l,
          ];
          return _list(lines);
        },
      'POST /api/v1/pick-lists/pl1/close': (_) => _list([
        for (final l in lines) {...l, 'status': 'released'},
      ]),
    });
    Map<Object?, Object?> sent(FakeHttp http, String line) =>
        http.bodies['POST /api/v1/pick-lists/pl1/lines/$line/confirm']!
            as Map<Object?, Object?>;

    setUp(
      () => lines = [
        _line('a', quantity: '6.0000'),
        _line(
          'b',
          product: 'p2',
          quantity: '2',
          location: 'l2',
          tracking: 'lot',
          lotId: 'x',
        ),
      ],
    );

    testWidgets('location, then product, until the quantity is there', (
      tester,
    ) async {
      final http = server();
      container = await _pump(tester, http, const PickScreen(id: 'pl1'));
      expect(find.text('Scan location WH1/A-01'), findsOneWidget);

      // The product comes after the location, and another place is refused.
      await scan(tester, _product('p1'));
      expect(find.text('First scan the location WH1/A-01.'), findsOneWidget);
      await scan(tester, _location('l9', 'WH1-Q'));
      expect(
        find.text('Wrong place: this pick is at WH1/A-01.'),
        findsOneWidget,
      );
      await scan(tester, _location('l1', 'WH1-A-01'));
      expect(find.text('Scan FRAME'), findsOneWidget);

      await scan(tester, _product('p2'));
      expect(find.text('Wrong product: take FRAME.'), findsOneWidget);
      // A box of four, another one is too many, then two loose pieces.
      await scan(tester, _product('p1', quantity: '4'));
      expect(find.text('4 of 6 pcs scanned'), findsWidgets);
      await scan(tester, _product('p1', quantity: '4'));
      expect(find.text('More than asked: only 6 pcs to pick.'), findsOneWidget);
      await scan(tester, _product('p1'));
      expect(
        http.requests.where((r) => r.endsWith('/confirm')),
        isEmpty,
        reason: 'five of six',
      );
      await scan(tester, _product('p1'));
      expect(sent(http, 'a'), {'quantity': '6', 'location_id': 'l1'});

      // The next pick: another place, and a lot that has to be the right one.
      expect(find.text('Scan location WH1/B-02'), findsOneWidget);
      await scan(tester, _location('l2', 'WH1-B-02'));
      expect(find.text('Scan lot L-x'), findsOneWidget);
      await scan(tester, _product('p2'));
      expect(find.text('Scan lot L-x'), findsWidgets);
      await scan(tester, _product('p2', lotId: 'y'));
      expect(find.text('Wrong lot: take lot L-x.'), findsOneWidget);
      await scan(tester, _product('p2', lotId: 'x', quantity: '2'));
      expect(sent(http, 'b'), {
        'quantity': '2',
        'location_id': 'l2',
        'lot_id': 'x',
      });

      expect(find.byKey(const ValueKey('pick-done')), findsOneWidget);
      await tester.tap(find.byKey(const ValueKey('pack-n1')));
      await tester.pumpAndSettle();
      expect(find.text('pack n1'), findsOneWidget);
    });

    testWidgets('a GS1 code of the product with its serial number', (
      tester,
    ) async {
      lines = [_line('a', quantity: '1', tracking: 'serial')];
      final http = server();
      container = await _pump(tester, http, const PickScreen(id: 'pl1'));
      await scan(tester, _location('l1', 'WH1-A-01'));
      await scan(tester, _product('p1'));
      expect(http.requests.where((r) => r.endsWith('/confirm')), isEmpty);
      await scan(tester, _product('p1', serialId: 's2'));
      expect(sent(http, 'a'), {
        'quantity': '1',
        'location_id': 'l1',
        'serial_unit_id': 's2',
      });
    });

    testWidgets('a GS1 code with another serial number is refused', (
      tester,
    ) async {
      lines = [_line('a', quantity: '1', tracking: 'serial', serialId: 's1')];
      final http = server();
      container = await _pump(tester, http, const PickScreen(id: 'pl1'));
      await scan(tester, _location('l1', 'WH1-A-01'));
      await scan(tester, _product('p1', serialId: 's2'));
      expect(http.requests.where((r) => r.endsWith('/confirm')), isEmpty);
      await scan(tester, _product('p1', serialId: 's1'));
      expect(sent(http, 'a')['serial_unit_id'], 's1');
    });

    testWidgets('a scan is for the pick it was made at', (tester) async {
      lines = [_line('a', quantity: '1'), _line('b', quantity: '2')];
      final http = server();
      container = await _pump(tester, http, const PickScreen(id: 'pl1'));
      await scan(tester, _location('l1', 'WH1-A-01'));
      final slow = Completer<void>();
      http.routes['GET /api/v1/inventory/scan'] = (_) =>
          slow.future.then((_) => match);
      match = _product('p1');
      container.read(scanServiceProvider).add('CODE', ScanSource.intent);
      await tester.pump();
      await tester.pump();
      await tester.tap(find.byKey(const ValueKey('pick-skip')));
      await tester.pump();
      slow.complete();
      await tester.pumpAndSettle();
      expect(sent(http, 'a'), {'quantity': '1', 'location_id': 'l1'});
    });

    testWidgets('a pick somebody else confirmed is shown as it is', (
      tester,
    ) async {
      lines = [lines.first];
      final http = server();
      http.routes['POST /api/v1/pick-lists/pl1/lines/a/confirm'] = (_) =>
          const FakeStatus(409, {
            'error': 'conflict',
            'code': 'pick_already_confirmed',
            'message': 'this pick was already confirmed in another way',
          });
      container = await _pump(tester, http, const PickScreen(id: 'pl1'));
      lines = [_line('a', status: 'short', picked: '4', reason: 'too_few')];
      await tester.tap(find.byKey(const ValueKey('pick-all')));
      await tester.pumpAndSettle();
      expect(find.byKey(const ValueKey('pick-done')), findsOneWidget);
      expect(find.byKey(const ValueKey('pick-all')), findsNothing);
    });

    testWidgets('works by hand, with buttons a thumb can hit', (tester) async {
      final http = server();
      container = await _pump(tester, http, const PickScreen(id: 'pl1'));
      expect(
        find.byKey(const ValueKey('scan-camera')),
        findsOneWidget,
        reason: 'tests run as an Android phone, which has a camera',
      );
      for (final key in ['pick-all', 'pick-less', 'pick-skip']) {
        expect(
          tester.getSize(find.byKey(ValueKey(key))).height,
          greaterThanOrEqualTo(56),
          reason: key,
        );
      }
      // Skipping goes to the next pick, and after the last one back to the first.
      await tester.tap(find.byKey(const ValueKey('pick-skip')));
      await tester.pumpAndSettle();
      expect(find.byKey(const ValueKey('pick-b')), findsOneWidget);
      await tester.tap(find.byKey(const ValueKey('pick-skip')));
      await tester.pumpAndSettle();
      await tester.tap(find.byKey(const ValueKey('pick-all')));
      await tester.pumpAndSettle();
      expect(sent(http, 'a'), {'quantity': '6'}, reason: 'nothing scanned');
      expect(find.byKey(const ValueKey('pick-b')), findsOneWidget);
    });

    testWidgets('a short pick needs a quantity and says what to do with the '
        'rest', (tester) async {
      final http = server();
      container = await _pump(tester, http, const PickScreen(id: 'pl1'));
      await tester.tap(find.byKey(const ValueKey('pick-less')));
      await tester.pumpAndSettle();
      final quantity = find.byKey(const ValueKey('short-quantity'));
      await tester.enterText(quantity, '7');
      await tester.tap(find.byKey(const ValueKey('short-save')));
      await tester.pumpAndSettle();
      expect(find.text('More than asked: only 6 pcs to pick.'), findsOneWidget);
      await tester.enterText(quantity, '1,5');
      await tester.tap(find.byKey(const ValueKey('reason-damaged')));
      await tester.enterText(find.byKey(const ValueKey('short-note')), 'wet');
      await tester.ensureVisible(
        find.byKey(const ValueKey('action-reallocate')),
      );
      await tester.tap(find.byKey(const ValueKey('action-reallocate')));
      await tester.pumpAndSettle();
      // A scan now is not for the pick under the dialog.
      await scan(tester, _location('l1', 'WH1-A-01'));
      await tester.tap(find.byKey(const ValueKey('short-save')));
      await tester.pumpAndSettle();
      expect(sent(http, 'a'), {
        'quantity': '1.5',
        'short_reason': 'damaged',
        'short_note': 'wet',
        'short_action': 'reallocate',
      });
      expect(
        find.textContaining('short: 1,5 of 6 picked · Damaged'),
        findsOneWidget,
      );
    });

    testWidgets('a lot that is not known yet has to be scanned', (
      tester,
    ) async {
      lines = [_line('a', quantity: '2', tracking: 'lot')];
      final http = server();
      container = await _pump(tester, http, const PickScreen(id: 'pl1'));
      await tester.tap(find.byKey(const ValueKey('pick-all')));
      await tester.pumpAndSettle();
      expect(find.text('Scan the lot'), findsOneWidget);
      expect(http.requests.where((r) => r.endsWith('/confirm')), isEmpty);
      await scan(tester, _location('l1', 'WH1-A-01'));
      await scan(tester, _product('p1', lotId: 'z'));
      await tester.tap(find.byKey(const ValueKey('pick-all')));
      await tester.pumpAndSettle();
      expect(sent(http, 'a'), {
        'quantity': '2',
        'location_id': 'l1',
        'lot_id': 'z',
      });
    });

    testWidgets('closing asks first; a reader only looks', (tester) async {
      var http = server();
      container = await _pump(tester, http, const PickScreen(id: 'pl1'));
      await tester.tap(find.byKey(const ValueKey('pick-close')));
      await tester.pumpAndSettle();
      expect(http.requests.last, isNot(endsWith('/close')));
      await tester.tap(find.byKey(const ValueKey('close-confirm')));
      await tester.pumpAndSettle();
      expect(http.requests, contains('POST /api/v1/pick-lists/pl1/close'));

      await tester.pumpWidget(const SizedBox());
      http = server(rights: ['delivery.read']);
      container = await _pump(tester, http, const PickScreen(id: 'pl1'));
      expect(find.textContaining('PL2099-00001'), findsOneWidget);
      for (final key in ['pick-all', 'pick-less', 'pick-close', 'scan-field']) {
        expect(find.byKey(ValueKey(key)), findsNothing, reason: key);
      }
    });
  });

  group('packing', () {
    late List<Map<String, Object?>> packages;
    late num packed;
    late String status;
    late String tracking;

    Map<String, Object?> packing() => {
      'delivery_note_id': 'n1',
      'delivery_note_number': 'DN2099-00001',
      'status': status,
      'customer_name': 'Alpha',
      'carrier': 'DHL',
      'tracking_number': '',
      'complete': packed == 5,
      'packages': [
        for (final (i, p) in packages.indexed)
          {
            'package_type': 'box',
            'weight_kg': null,
            'length_cm': null,
            'width_cm': null,
            'height_cm': null,
            'sscc': null,
            ...p,
            'position': i + 1,
            'contents': [
              if (i == 0 && packed > 0)
                {'delivery_note_line_id': 'x', 'quantity': '$packed'},
            ],
          },
      ],
      'lines': [
        {
          'delivery_note_line_id': 'x',
          'order_position': 1,
          'product_id': 'p1',
          'product_code': 'FRAME',
          'product_name': 'Frame',
          'tracking': tracking,
          'unit': 'pcs',
          'quantity': '5',
          'packed': '$packed',
          'lot_id': null,
          'lot_number': null,
          'serial_unit_id': null,
          'serial_number': null,
          'to_pick': false,
        },
      ],
    };

    FakeHttp server() => FakeHttp({
      'GET /api/v1/me': (_) => meJson(_pickRights),
      'GET /api/v1/inventory/scan': (_) => match,
      'GET /api/v1/deliveries/n1/packing': (_) => packing(),
      'POST /api/v1/deliveries/n1/packages': (b) {
        packages = [
          ...packages,
          {'id': (b! as Map)['id']},
        ];
        return packing();
      },
      'PUT /api/v1/deliveries/n1/packages/k1': (b) {
        packages = [
          {'id': 'k1', ...(b! as Map).cast<String, Object?>()},
        ];
        return packing();
      },
      'PUT /api/v1/deliveries/n1/packages/k1/lines/x': (b) {
        packed = num.parse((b! as Map)['quantity'] as String);
        return packing();
      },
      'POST /api/v1/deliveries/n1/ship': (_) {
        status = 'shipped';
        return _shippedNote;
      },
    });

    setUp(() {
      packages = [
        {'id': 'k1'},
      ];
      packed = 0;
      status = 'planned';
      tracking = 'none';
    });

    testWidgets('scans go into the package, together with what is in it', (
      tester,
    ) async {
      final http = server();
      container = await _pump(tester, http, const PackScreen(id: 'n1'));
      const uri = 'PUT /api/v1/deliveries/n1/packages/k1/lines/x';
      await scan(tester, _product('p1'));
      expect(http.bodies[uri], {'quantity': '1', 'expected_quantity': '0'});
      await scan(tester, _product('p1', quantity: '2'));
      expect(http.bodies[uri], {'quantity': '3', 'expected_quantity': '1'});
      await scan(tester, _product('p1', quantity: '3'));
      expect(find.text('More than asked: only 2 pcs to pick.'), findsOneWidget);
      final ship = find.byKey(const ValueKey('pack-ship'));
      expect(tester.widget<FilledButton>(ship).onPressed, isNull);
      await tester.tap(find.byKey(const ValueKey('pack-rest-x')));
      await tester.pumpAndSettle();
      expect(http.bodies[uri], {'quantity': '5', 'expected_quantity': '3'});
      expect(find.text('Everything is packed.'), findsOneWidget);
      expect(tester.widget<FilledButton>(ship).onPressed, isNotNull);
      await scan(tester, _product('p1'));
      expect(find.text('FRAME is packed completely.'), findsOneWidget);
    });

    testWidgets('the first scan makes the first package', (tester) async {
      packages = [];
      final http = server();
      const k1 = 'PUT /api/v1/deliveries/n1/packages/k1/lines/x';
      final create = http.routes['POST /api/v1/deliveries/n1/packages']!;
      http.routes['POST /api/v1/deliveries/n1/packages'] = (b) {
        final id = (b! as Map)['id'];
        http.routes['PUT /api/v1/deliveries/n1/packages/$id/lines/x'] =
            http.routes[k1]!;
        return create(b);
      };
      container = await _pump(tester, http, const PackScreen(id: 'n1'));
      await scan(tester, _product('p1'));
      final id =
          (http.bodies['POST /api/v1/deliveries/n1/packages']! as Map)['id'];
      expect(id, matches(RegExp(r'^[0-9a-f-]{36}$')));
      expect(http.bodies['PUT /api/v1/deliveries/n1/packages/$id/lines/x'], {
        'quantity': '1',
        'expected_quantity': '0',
      });
      expect(packed, 1);
      expect(find.textContaining('1 of 5 pcs packed'), findsOneWidget);
      expect(find.textContaining('not_found'), findsNothing);
    });

    testWidgets('goods without their lot or serial number are not packed by '
        'hand', (tester) async {
      for (tracking in ['lot', 'serial']) {
        await _pump(tester, server(), PackScreen(key: UniqueKey(), id: 'n1'));
        expect(find.textContaining('0 of 5 pcs packed'), findsOneWidget);
        expect(find.byKey(const ValueKey('pack-rest-x')), findsNothing);
      }
    });

    testWidgets('the tutorial points at the first of two packages', (
      tester,
    ) async {
      packages = [
        ...packages,
        {...packages.first, 'id': 'k2', 'position': 2, 'contents': <Object>[]},
      ];
      await _pump(tester, server(), const PackScreen(id: 'n1'));
      expect(find.byKey(const ValueKey('package-edit-k2')), findsOneWidget);
      expect(
        find.descendant(
          of: find.byWidgetPredicate(
            (w) => w is TutorialTarget && w.id == 'package-edit',
          ),
          matching: find.byType(IconButton),
        ),
        findsOneWidget,
      );
      expect(
        find.ancestor(
          of: find.byKey(const ValueKey('package-edit-k1')),
          matching: find.byWidgetPredicate(
            (w) => w is TutorialTarget && w.id == 'package-edit',
          ),
        ),
        findsOneWidget,
      );
    });

    testWidgets('weight, size and a scanned SSCC', (tester) async {
      final http = server();
      container = await _pump(tester, http, const PackScreen(id: 'n1'));
      await tester.tap(find.byKey(const ValueKey('package-edit-k1')));
      await tester.pumpAndSettle();
      await tester.enterText(
        find.byKey(const ValueKey('package-weight')),
        '12,5',
      );
      container
          .read(scanServiceProvider)
          .add('00054123456700000018', ScanSource.intent);
      await tester.pumpAndSettle();
      expect(find.byKey(const ValueKey('package-generate')), findsNothing);
      await tester.tap(find.byKey(const ValueKey('package-save')));
      await tester.pumpAndSettle();
      expect(http.bodies['PUT /api/v1/deliveries/n1/packages/k1'], {
        'package_type': 'box',
        'weight_kg': '12.5',
        'sscc': '00054123456700000018',
        'generate_sscc': false,
      });
      expect(find.textContaining('12,5 kg'), findsOneWidget);
    });

    testWidgets('ships with the scanned tracking number', (tester) async {
      packed = 5;
      final http = server();
      container = await _pump(
        tester,
        http,
        const PackScreen(id: 'n1'),
        size: const Size(1200, 900),
      );
      await tester.tap(find.byKey(const ValueKey('pack-ship')));
      await tester.pumpAndSettle();
      container.read(scanServiceProvider).add('JJBE01', ScanSource.intent);
      await tester.pumpAndSettle();
      await tester.tap(find.byKey(const ValueKey('ship-confirm')));
      await tester.pumpAndSettle();
      expect(http.bodies['POST /api/v1/deliveries/n1/ship'], {
        'carrier': 'DHL',
        'tracking_number': 'JJBE01',
      });
      expect(find.text('Delivery shipped'), findsOneWidget);
      expect(find.textContaining('DN2099-00001 · shipped'), findsOneWidget);
      expect(find.byKey(const ValueKey('pack-ship')), findsNothing);
      expect(find.byKey(const ValueKey('package-new')), findsNothing);
    });

    testWidgets('it is shipped, also when the packages cannot be read again', (
      tester,
    ) async {
      packed = 5;
      final http = server();
      final read = http.routes['GET /api/v1/deliveries/n1/packing']!;
      http.routes['GET /api/v1/deliveries/n1/packing'] = (b) =>
          status == 'shipped'
          ? const FakeStatus(500, {'error': 'x', 'message': 'no database'})
          : read(b);
      container = await _pump(tester, http, const PackScreen(id: 'n1'));
      await tester.tap(find.byKey(const ValueKey('pack-ship')));
      await tester.pumpAndSettle();
      await tester.tap(find.byKey(const ValueKey('ship-confirm')));
      await tester.pumpAndSettle();
      expect(find.text('Delivery shipped'), findsOneWidget);
      expect(find.byKey(const ValueKey('pack-ship')), findsNothing);
      http.routes['GET /api/v1/deliveries/n1/packing'] = read;
      await tester.tap(find.text('Retry'));
      await tester.pumpAndSettle();
      expect(find.textContaining('DN2099-00001 · shipped'), findsOneWidget);
    });

    testWidgets('what somebody else packed is shown and not overwritten', (
      tester,
    ) async {
      final http = server();
      const uri = 'PUT /api/v1/deliveries/n1/packages/k1/lines/x';
      final write = http.routes[uri]!;
      http.routes[uri] = (b) =>
          num.parse((b! as Map)['expected_quantity'] as String) == packed
          ? write(b)
          : const FakeStatus(409, {
              'error': 'conflict',
              'code': 'package_changed',
              'message': 'the package holds 2 pcs by now',
            });
      container = await _pump(tester, http, const PackScreen(id: 'n1'));
      packed = 2; // on another device
      await scan(tester, _product('p1'));
      expect(packed, 2);
      expect(find.textContaining('2 of 5 pcs packed'), findsOneWidget);
      await scan(tester, _product('p1'));
      expect(packed, 3);
    });

    testWidgets('a scan during a request waits for it', (tester) async {
      final http = server();
      const uri = 'PUT /api/v1/deliveries/n1/packages/k1/lines/x';
      final write = http.routes[uri]!;
      container = await _pump(tester, http, const PackScreen(id: 'n1'));
      await scan(tester, _product('p1', quantity: '3'));
      final slow = Completer<void>();
      http.routes[uri] = (b) => slow.future.then((_) => write(b));
      // Taking the goods out again, by hand.
      await tester.tap(find.byTooltip('Remove'));
      await tester.pump();
      match = _product('p1');
      container.read(scanServiceProvider).add('CODE', ScanSource.intent);
      await tester.pump();
      expect(packed, 3);
      slow.complete();
      await tester.pumpAndSettle();
      expect(packed, 1, reason: 'emptied, then one scanned in');
    });

    testWidgets('a package is not removed while a scan is looked up', (
      tester,
    ) async {
      final http = server();
      final slow = Completer<void>();
      http.routes['GET /api/v1/inventory/scan'] = (_) =>
          slow.future.then((_) => match);
      container = await _pump(tester, http, const PackScreen(id: 'n1'));
      match = _product('p1');
      container.read(scanServiceProvider).add('CODE', ScanSource.intent);
      await tester.pump();
      await tester.pump();
      final rest = find.byKey(const ValueKey('pack-rest-x'));
      expect(tester.widget<FilledButton>(rest).onPressed, isNull);
      slow.complete();
      await tester.pumpAndSettle();
      expect(packed, 1);
      expect(tester.widget<FilledButton>(rest).onPressed, isNotNull);
    });

    testWidgets('after a lost answer the packages are read before the next '
        'scan', (tester) async {
      final http = server();
      const read = 'GET /api/v1/deliveries/n1/packing';
      const uri = 'PUT /api/v1/deliveries/n1/packages/k1/lines/x';
      final (reads, write) = (http.routes[read]!, http.routes[uri]!);
      container = await _pump(tester, http, const PackScreen(id: 'n1'));
      const down = FakeStatus(500, {'error': 'x', 'message': 'no connection'});
      http.routes[read] = (_) => down;
      http.routes[uri] = (b) {
        write(b);
        return down;
      };
      await scan(tester, _product('p1'));
      expect(packed, 1, reason: 'it did arrive');
      http.routes[uri] = write;
      await scan(tester, _product('p1'));
      expect(packed, 1, reason: 'still unknown what is packed');
      http.routes[read] = reads;
      await scan(tester, _product('p1'));
      expect(http.bodies[uri], {'quantity': '2', 'expected_quantity': '1'});
      expect(packed, 2);
    });
  });

  testWidgets('a wave is made of the chosen notes', (tester) async {
    Map<String, Object?> candidate(String id, String carrier) => {
      'delivery_note_id': id,
      'delivery_note_number': 'DN-$id',
      'order_number': 'SO-$id',
      'customer_name': 'Alpha',
      'planned_date': '2099-01-02',
      'carrier': carrier,
      'line_count': 2,
      'zones': ['', 'BACK'],
      'warehouses': ['WH1'],
    };
    final http = FakeHttp({
      'GET /api/v1/me': (_) => meJson(_pickRights),
      'GET /api/v1/users': (_) => <Object?>[],
      'GET /api/v1/inventory/warehouses': (_) => <Object?>[],
      'GET /api/v1/pick-lists/candidates': (_) => [
        candidate('n1', 'DHL'),
        candidate('n2', 'Post'),
      ],
      'POST /api/v1/pick-lists': (_) => [_summary()],
    });
    await _pump(tester, http, const WavePage(), size: const Size(1400, 900));
    final make = find.byKey(const ValueKey('wave-make'));
    expect(tester.widget<FilledButton>(make).onPressed, isNull);
    await tester.enterText(find.byKey(const ValueKey('wave-carrier')), 'dhl');
    await tester.testTextInput.receiveAction(TextInputAction.done);
    await tester.pumpAndSettle();
    expect(http.queries.last['carrier'], 'dhl');
    final boxes = find.byType(Checkbox);
    await tester.tap(boxes.at(1));
    await tester.pumpAndSettle();
    await tester.tap(make);
    await tester.pumpAndSettle();
    await tester.tap(find.byKey(const ValueKey('wave-split')));
    await tester.pumpAndSettle();
    await tester.tap(find.byKey(const ValueKey('wave-create')));
    await tester.pumpAndSettle();
    expect(http.bodies['POST /api/v1/pick-lists'], {
      'delivery_note_ids': ['n1'],
      'split_by_zone': true,
      'notes': '',
    });
    expect(find.text('the lists'), findsOneWidget);
  });

  testWidgets('the pick lists start with the open ones', (tester) async {
    final http = FakeHttp({
      'GET /api/v1/me': (_) => meJson(['delivery.read']),
      'GET /api/v1/pick-lists': (_) => {
        'items': [_summary(open: 1)],
        'total': 1,
      },
    });
    await _pump(
      tester,
      http,
      const PickListsPage(),
      size: const Size(1400, 900),
    );
    expect(http.queries.last['status'], 'open');
    expect(find.text('PL2099-00001'), findsOneWidget);
    expect(find.text('1 / 2'), findsOneWidget);
    expect(find.text('Plan picking'), findsNothing, reason: 'only a reader');
    // Also on a phone, where the picker opens it.
    tester.view.physicalSize = const Size(360, 740);
    await tester.pumpAndSettle();
    await tester.tap(find.byKey(const ValueKey('pick-lists-mine')));
    await tester.pumpAndSettle();
    expect(http.queries.last['mine'], true);
  });
}
