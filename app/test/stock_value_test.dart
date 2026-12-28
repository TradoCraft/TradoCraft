import 'dart:async';
import 'dart:typed_data';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';
import 'package:tradocraft_app/app/api.dart';
import 'package:tradocraft_app/app/workspace.dart';
import 'package:tradocraft_app/features/inventory/product_cost_section.dart';
import 'package:tradocraft_app/features/inventory/product_stock_screen.dart';
import 'package:tradocraft_app/features/inventory/stock_page.dart';
import 'package:tradocraft_app/features/inventory/stock_value_page.dart';
import 'package:tradocraft_app/l10n/app_localizations.dart';
import 'package:tradocraft_app/shared/csv_transfer.dart';
import 'package:tradocraft_app/shared/file_export.dart';
import 'package:tradocraft_app/shared/format.dart';

import 'fake_http.dart';

const _path = 'GET /api/v1/inventory/valuation';
const _costPath = 'GET /api/v1/inventory/products/p1/cost';

Map<String, Object?> _line(
  String code,
  String name,
  String quantity,
  String value,
  String? average,
) => {
  'product_id': code,
  'product_code': code,
  'product_name': name,
  'unit': 'pcs',
  'quantity': quantity,
  'value': value,
  'average_cost': average,
};

Map<String, Object?> _valuation(String total) => {
  'date': null,
  'currency': 'EUR',
  'total_value': total,
  'lines': [
    _line('BOLT', 'Bolt M8', '1000.0000', '12.5000', '0.0125'),
    _line('MOTOR', 'Motor', '15.0000', '1830.0000', '122.0000'),
    _line('PUMP', 'Pump', '1.0000', '0', '0'),
  ],
};

Map<String, Object?> _change(
  int seq,
  String reason, {
  String quantity = '0',
  String amount = '0',
  String difference = '0',
  String? before,
  String? after,
  String? document,
  String? number,
}) => {
  'seq': seq,
  'occurred_at': '2026-11-06T09:00:00Z',
  'reason': reason,
  'quantity': quantity,
  'amount': amount,
  'price_difference': difference,
  'average_before': before,
  'average_after': after,
  'document_type': document,
  'document_id': document == null ? null : 'd1',
  'document_number': number,
  'note': '',
  'created_by_name': 'Anna',
};

Map<String, Object?> _move(int i) => {
  'id': 'm$i',
  'seq': 1000 - i,
  'product_id': 'p1',
  'product_code': 'MOTOR',
  'product_name': 'Motor',
  'unit': 'pcs',
  'quantity': '1.0000',
  'from_location_id': 'v1',
  'from_location': 'supplier',
  'to_location_id': 'l1',
  'to_location': 'WH1/MAIN',
  'kind': 'receipt',
  'reason': 'manual_receipt',
  'note': '',
  'occurred_at': '2026-11-06T09:00:00Z',
  'created_by_name': 'Stores',
  'created_at': '2026-11-06T09:00:00Z',
};

Map<String, Object?> _cost(List<Map<String, Object?>> items, int total) => {
  'currency': 'EUR',
  'quantity': '15.0000',
  'value': '1830.0000',
  'average_cost': '122.0000',
  'items': items,
  'total': total,
};

Future<ProviderContainer> _pump(
  WidgetTester tester,
  FakeHttp http,
  Widget home, {
  CsvSaver? saver,
}) async {
  tester.view.physicalSize = const Size(1400, 1200);
  tester.view.devicePixelRatio = 1;
  addTearDown(tester.view.reset);
  final container = ProviderContainer(
    overrides: [
      dioProvider.overrideWithValue(fakeDio(http)),
      if (saver != null) ...[
        downloadsFolderProvider.overrideWithValue(() async => null),
        csvSaverProvider.overrideWithValue(saver),
      ],
    ],
  );
  addTearDown(container.dispose);
  Widget text(BuildContext _, GoRouterState s) => Text('AT ${s.uri}');
  await tester.pumpWidget(
    UncontrolledProviderScope(
      container: container,
      child: MaterialApp.router(
        routerConfig: GoRouter(
          routes: [
            GoRoute(
              path: '/',
              builder: (_, _) => Scaffold(body: home),
            ),
            GoRoute(path: '/stock/value', builder: text),
            GoRoute(path: '/stock/products/:id', builder: text),
            GoRoute(path: '/supplier-invoices/:id', builder: text),
          ],
        ),
        locale: const Locale('en'),
        localizationsDelegates: [
          AppLocalizations.delegate,
          ...GlobalMaterialLocalizations.delegates,
        ],
        supportedLocales: AppLocalizations.supportedLocales,
      ),
    ),
  );
  await tester.pumpAndSettle();
  return container;
}

/// Lets requests go out and come back while something on the screen keeps moving.
Future<void> _wait(WidgetTester tester) async {
  for (var i = 0; i < 10; i++) {
    await tester.pump(const Duration(milliseconds: 10));
  }
}

/// Waits for requests that follow each other, of which nothing on the screen tells.
Future<void> _answers(WidgetTester tester) async {
  for (var i = 0; i < 10; i++) {
    await tester.pump(const Duration(milliseconds: 10));
  }
  await tester.pumpAndSettle();
}

int _reads(FakeHttp http, String path) =>
    http.requests.where((r) => r == path).length;

double _top(WidgetTester tester, String text) =>
    tester.getTopLeft(find.text(text)).dy;

void main() {
  test('the cost of one piece shows cents, or more when it has them', () {
    expect(unitCost('122.0000'), '€ 122,00');
    expect(unitCost('0.0125'), '€ 0,0125');
    expect(unitCost('1234.5', currency: 'USD'), 'USD 1.234,50');
    expect(unitCost(null), '');
  });

  testWidgets('the total and the products, the highest value first', (
    tester,
  ) async {
    final http = FakeHttp({
      'GET /api/v1/me': (_) => meJson(['inventory.read', 'inventory.cost']),
      _path: (_) => _valuation('1842.5000'),
    });
    await _pump(tester, http, const StockValuePage());
    expect(find.text('€ 1.842,50'), findsOneWidget);
    expect(find.text('€ 122,00'), findsOneWidget);
    expect(find.text('€ 0,0125'), findsOneWidget);
    expect(_top(tester, 'MOTOR'), lessThan(_top(tester, 'BOLT')));
    // Goods without a cost are marked: the total is too low.
    expect(find.text('No cost price'), findsOneWidget);
    expect(
      find.textContaining('1 product in stock has no cost price'),
      findsOneWidget,
    );

    // Searching and sorting do not ask the server again.
    await tester.tap(find.text('Code'));
    await tester.pumpAndSettle();
    expect(_top(tester, 'BOLT'), lessThan(_top(tester, 'MOTOR')));
    await tester.enterText(find.byType(TextField), 'mot');
    await tester.pump(const Duration(seconds: 1));
    await tester.pumpAndSettle();
    expect(find.text('BOLT'), findsNothing);
    expect(find.text('€ 1.842,50'), findsOneWidget);
    expect(_reads(http, _path), 1);

    await tester.tap(find.text('MOTOR'));
    await tester.pumpAndSettle();
    expect(find.text('AT /stock/products/MOTOR'), findsOneWidget);
  });

  testWidgets('a value that rounds to nothing still has a cost', (
    tester,
  ) async {
    final http = FakeHttp({
      'GET /api/v1/me': (_) => meJson(['inventory.read', 'inventory.cost']),
      _path: (_) => {
        ..._valuation('0'),
        'lines': [_line('DUST', 'Dust', '0.0001', '0.0000', '0.0001')],
      },
    });
    await _pump(tester, http, const StockValuePage());
    expect(find.text(unitCost('0.0001')), findsOneWidget);
    expect(find.byKey(const ValueKey('stock-value-no-cost')), findsNothing);
  });

  testWidgets('the shown day as a file, every product in it', (tester) async {
    const path = 'GET /api/v1/inventory/valuation/file';
    var refuse = false;
    final http = FakeHttp({
      'GET /api/v1/me': (_) => meJson(['inventory.read', 'inventory.cost']),
      _path: (_) => _valuation('1842.5000'),
      path: (_) => refuse
          ? const FakeStatus(422, {
              'error': 'validation',
              'message': 'choose Excel or CSV',
            })
          : Uint8List.fromList([1, 2, 3]),
    });
    final saved = <String, Uint8List>{};
    await _pump(
      tester,
      http,
      const StockValuePage(),
      saver: (name, bytes) async {
        saved[name] = bytes;
        return true;
      },
    );
    String iso(DateTime d) => d.toIso8601String().substring(0, 10);
    Map<String, dynamic> query() =>
        http.queries[http.requests.lastIndexOf(path)];
    // Today is asked for by its date, the one in the name.
    await tester.tap(find.byKey(const ValueKey('stock-value-file-xlsx')));
    await tester.pumpAndSettle();
    final today = businessToday();
    expect(saved['stock-value-${iso(today)}.xlsx'], [1, 2, 3]);
    expect(query(), {'format': 'xlsx', 'language': 'en', 'date': iso(today)});

    await tester.tap(find.byKey(const ValueKey('stock-value-day')));
    await tester.pumpAndSettle();
    await tester.tap(find.byTooltip('Previous month'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('15'));
    await tester.tap(find.text('OK'));
    await tester.pumpAndSettle();
    final day = iso(DateTime.utc(today.year, today.month - 1, 15));
    for (final format in ['pdf', 'csv']) {
      await tester.tap(find.byKey(ValueKey('stock-value-file-$format')));
      await tester.pumpAndSettle();
      expect(saved.keys, contains('stock-value-$day.$format'));
      expect(query(), {'format': format, 'language': 'en', 'date': day});
    }

    // The messages about the saved files would come before the one about the refusal.
    tester
        .state<ScaffoldMessengerState>(find.byType(ScaffoldMessenger))
        .clearSnackBars();
    await tester.pumpAndSettle();
    refuse = true;
    await tester.tap(find.byKey(const ValueKey('stock-value-file-pdf')));
    await tester.pumpAndSettle();
    expect(find.textContaining('choose Excel or CSV'), findsOneWidget);
    expect(saved, hasLength(3));
  });

  testWidgets('another day asks for the value at the end of that day', (
    tester,
  ) async {
    final http = FakeHttp({
      'GET /api/v1/me': (_) => meJson(['inventory.read', 'inventory.cost']),
      _path: (_) => _valuation('1842.5000'),
    });
    await _pump(tester, http, const StockValuePage());
    expect(http.queries[http.requests.indexOf(_path)]['date'], isNull);
    await tester.tap(find.byKey(const ValueKey('stock-value-day')));
    await tester.pumpAndSettle();
    await tester.tap(find.byTooltip('Previous month'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('15'));
    await tester.tap(find.text('OK'));
    await tester.pumpAndSettle();
    expect(_reads(http, _path), 2);
    final today = businessToday();
    final day = DateTime(today.year, today.month - 1, 15);
    expect(
      http.queries[http.requests.lastIndexOf(_path)]['date'],
      day.toIso8601String(),
    );
    expect(find.text('On ${date(day)}'), findsOneWidget);
  });

  testWidgets('a day that cannot be read leaves the day that is shown', (
    tester,
  ) async {
    var fails = false;
    final http = FakeHttp({
      'GET /api/v1/me': (_) => meJson(['inventory.read', 'inventory.cost']),
      _path: (_) => fails
          ? const FakeStatus(500, {'error': 'internal', 'message': 'No luck'})
          : {..._valuation('1842.5000'), 'currency': 'USD'},
    });
    await _pump(tester, http, const StockValuePage());
    final today = find.text('On ${date(businessToday())}');
    final total = money('1842.5000', currency: 'USD');
    final motor = money('1830.0000', currency: 'USD');
    expect(find.text(total), findsOneWidget);
    fails = true;
    await tester.tap(find.byKey(const ValueKey('stock-value-day')));
    await tester.pumpAndSettle();
    await tester.tap(find.byTooltip('Previous month'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('15'));
    await tester.tap(find.text('OK'));
    await tester.pumpAndSettle();
    expect(_reads(http, _path), 2);
    expect(find.textContaining('No luck'), findsOneWidget);
    // The day, the total, the products and their currency still belong together.
    expect(today, findsOneWidget);
    expect(find.text(total), findsOneWidget);
    expect(find.text(motor), findsOneWidget);
  });

  testWidgets('back from the tab of a product, the value is read again', (
    tester,
  ) async {
    var total = '1842.5000';
    final http = FakeHttp({
      'GET /api/v1/me': (_) => meJson(['inventory.read', 'inventory.cost']),
      _path: (_) => _valuation(total),
    });
    final container = await _pump(tester, http, const StockValuePage());
    final tabs = container.read(workspaceProvider.notifier);
    tabs.open('/stock/products/p1');
    await tester.pumpAndSettle();
    total = '2000.0000';
    tabs.focusHome();
    await tester.pumpAndSettle();
    expect(find.text('€ 2.000,00'), findsOneWidget);
    expect(find.text('€ 1.842,50'), findsNothing);
  });

  testWidgets('only who may see costs gets the button to the page', (
    tester,
  ) async {
    FakeHttp http(List<String> permissions) => FakeHttp({
      'GET /api/v1/me': (_) => meJson(permissions),
      'GET /api/v1/inventory/warehouses': (_) => [],
      'GET /api/v1/inventory/stock/products': (_) => {'items': [], 'total': 0},
    });
    const button = ValueKey('stock-value');
    await _pump(tester, http(['inventory.read']), const StockPage());
    expect(find.byKey(button), findsNothing);
    await tester.pumpWidget(const SizedBox());
    await _pump(
      tester,
      http(['inventory.read', 'inventory.cost']),
      const StockPage(),
    );
    await tester.tap(find.byKey(button));
    await tester.pumpAndSettle();
    expect(find.text('AT /stock/value'), findsOneWidget);
  });

  testWidgets('a product says what changed its cost price', (tester) async {
    final first = [
      _change(
        27,
        'landed_cost',
        amount: '30.0000',
        difference: '30.0000',
        before: '120.0000',
        after: '122.0000',
        document: 'supplier_invoice',
        number: 'TUT-INV-004',
      ),
      _change(
        4,
        'purchase_receipt',
        quantity: '20.0000',
        amount: '2400.0000',
        before: '120.0000',
        after: '120.0000',
      ),
      _change(3, 'reversal', quantity: '-1.0000', amount: '-120.0000'),
    ];
    final http = FakeHttp({
      'GET /api/v1/me': (_) => meJson(['inventory.read', 'inventory.cost']),
      _costPath: (_) => _cost(first, 4),
    });
    await _pump(
      tester,
      http,
      ListView(children: const [ProductCostSection(product: 'p1', version: 1)]),
    );
    expect(find.text('€ 122,00'), findsOneWidget);
    expect(find.text('€ 1.830,00'), findsOneWidget);
    expect(find.text('Extra costs · TUT-INV-004'), findsOneWidget);
    expect(
      find.textContaining('Average cost € 120,00 → € 122,00'),
      findsOneWidget,
    );
    expect(
      find.textContaining('€ 30,00 for goods that had already left'),
      findsOneWidget,
    );
    expect(find.text('Purchase receipt · +20'), findsOneWidget);
    expect(find.textContaining('Average cost stays € 120,00'), findsOneWidget);
    expect(find.text('Reversal · -1'), findsOneWidget);
    expect(find.textContaining('Nothing left in stock'), findsOneWidget);

    // The rest on request, each change once.
    http.routes[_costPath] = (_) => _cost([
      first.last,
      _change(
        1,
        'manual_receipt',
        quantity: '1',
        amount: '120',
        after: '120.0000',
      ),
    ], 4);
    await tester.tap(find.text('Load more'));
    await tester.pumpAndSettle();
    expect(http.queries.last['offset'], 3);
    expect(find.text('Reversal · -1'), findsOneWidget);
    expect(find.text('Manual receipt · +1'), findsOneWidget);
    expect(find.text('Load more'), findsNothing);

    await tester.tap(find.text('Extra costs · TUT-INV-004'));
    await tester.pumpAndSettle();
    expect(find.text('AT /supplier-invoices/d1'), findsOneWidget);
  });

  testWidgets('a change booked between two pages is not missed', (
    tester,
  ) async {
    Map<String, Object?> receipt(int seq) =>
        _change(seq, 'manual_receipt', quantity: '$seq', amount: '$seq');
    var newest = 6;
    late final FakeHttp http;
    http = FakeHttp({
      'GET /api/v1/me': (_) => meJson(['inventory.read', 'inventory.cost']),
      _costPath: (_) {
        final q = http.queries.last;
        final all = [for (var i = newest; i > 0; i--) receipt(i)];
        return _cost(
          all.skip(q['offset'] as int).take(q['limit'] as int).toList(),
          newest,
        );
      },
    });
    await _pump(
      tester,
      http,
      ListView(children: const [ProductCostSection(product: 'p1', version: 1)]),
    );
    expect(find.text('Manual receipt · +1'), findsNothing);
    newest = 7;
    await tester.tap(find.text('Load more'));
    await _answers(tester);
    for (var i = 1; i <= 7; i++) {
      expect(find.text('Manual receipt · +$i'), findsOneWidget);
    }
    expect(find.text('Load more'), findsNothing);
  });

  testWidgets('a long list stays as long when it is read again', (
    tester,
  ) async {
    var newest = 400;
    late final FakeHttp http;
    http = FakeHttp({
      'GET /api/v1/me': (_) => meJson(['inventory.read', 'inventory.cost']),
      _costPath: (_) {
        final q = http.queries.last;
        // The server gives at most 200 at once.
        final limit = (q['limit'] as int).clamp(1, 200);
        return _cost(
          [
            for (var i = newest - (q['offset'] as int); i > 0; i--)
              _change(i, 'manual_receipt', quantity: '$i', amount: '$i'),
          ].take(limit).toList(),
          newest,
        );
      },
    });
    final version = ValueNotifier(1);
    addTearDown(version.dispose);
    await _pump(
      tester,
      http,
      SingleChildScrollView(
        child: ValueListenableBuilder(
          valueListenable: version,
          builder: (_, v, _) => ProductCostSection(product: 'p1', version: v),
        ),
      ),
    );
    Future<void> more() async {
      final button = find.text('Load more');
      await tester.ensureVisible(button);
      await tester.tap(button);
      await _answers(tester);
    }

    int shown() => tester.widgetList(find.byType(ListTile)).length;
    for (var i = 0; i < 5; i++) {
      await more();
    }
    expect(shown(), 255);
    // Dio reads a long answer outside the clock of the test.
    Future<void> until(String text) async {
      for (var i = 0; i < 100 && find.text(text).evaluate().isEmpty; i++) {
        await tester.runAsync(
          () => Future<void>.delayed(const Duration(milliseconds: 20)),
        );
        await _answers(tester);
      }
      expect(find.text(text), findsOneWidget);
    }

    newest = 401;
    await more();
    await until('Manual receipt · +401');
    expect(shown(), 305);
    newest = 402;
    version.value = 2;
    await until('Manual receipt · +402');
    expect(shown(), 305);
  });

  testWidgets('trying again after a failed refresh reads the newest changes', (
    tester,
  ) async {
    final version = ValueNotifier(1);
    addTearDown(version.dispose);
    final http = FakeHttp({
      'GET /api/v1/me': (_) => meJson(['inventory.read', 'inventory.cost']),
      _costPath: (_) => _cost([_change(1, 'manual_receipt', quantity: '1')], 1),
    });
    await _pump(
      tester,
      http,
      ListView(
        children: [
          ValueListenableBuilder(
            valueListenable: version,
            builder: (_, v, _) => ProductCostSection(product: 'p1', version: v),
          ),
        ],
      ),
    );
    http.routes[_costPath] = (_) =>
        const FakeStatus(500, {'error': 'internal', 'message': 'No luck'});
    version.value = 2;
    await _answers(tester);
    expect(find.textContaining('No luck'), findsOneWidget);
    http.routes[_costPath] = (_) => _cost([
      _change(2, 'manual_receipt', quantity: '2'),
      _change(1, 'manual_receipt', quantity: '1'),
    ], 2);
    await tester.tap(find.byKey(const ValueKey('cost-changes-more')));
    await tester.pumpAndSettle();
    expect(http.queries.last['offset'], 0);
    expect(find.text('Manual receipt · +2'), findsOneWidget);
  });

  testWidgets('the stock page of a product reads its cost once', (
    tester,
  ) async {
    // As from a server, the answers come one after the other.
    Future<Object?> later(int ms, Object? answer) =>
        Future.delayed(Duration(milliseconds: ms), () => answer);
    FakeHttp http(List<String> permissions) => FakeHttp({
      'GET /api/v1/me': (_) => meJson(permissions),
      'GET /api/v1/inventory/stock/products': (_) => later(600, {
        'items': [
          {
            'product_id': 'p1',
            'code': 'MOTOR',
            'name': 'Motor',
            'unit': 'pcs',
            'tracking': 'none',
            'barcodes': <Object?>[],
            'on_hand': '15',
            'in_vans': '0',
            'in_transit': '0',
            'reserved': '4',
            'available': '11',
            'below_reorder': false,
          },
        ],
        'total': 1,
      }),
      'GET /api/v1/inventory/stock': (_) => {'items': [], 'total': 0},
      'GET /api/v1/inventory/reservations': (_) => [],
      'GET /api/v1/inventory/moves': (_) => {'items': [], 'total': 0},
      'GET /api/v1/products/p1': (_) => later(300, {
        'id': 'p1',
        'code': 'MOTOR',
        'name': 'Motor',
        'description': '',
        'unit': 'pcs',
        'product_type': 'purchased',
        'vat_rate': '21',
        'tracking': 'none',
        ...pricingFlags('list'),
        'active': true,
        'barcodes': <Object?>[],
      }),
      _costPath: (_) => _cost([], 0),
    });
    final sees = http(['inventory.read', 'products.read', 'inventory.cost']);
    await _pump(tester, sees, const ProductStockScreen(id: 'p1'));
    expect(find.text('MOTOR · Motor'), findsOneWidget);
    expect(find.text('15 pcs'), findsOneWidget);
    expect(find.text('€ 122,00'), findsOneWidget);
    expect(_reads(sees, _costPath), 1);

    await tester.pumpWidget(const SizedBox());
    final not = http(['inventory.read', 'products.read']);
    await _pump(tester, not, const ProductStockScreen(id: 'p1'));
    expect(find.text('Cost price'), findsNothing);
    expect(_reads(not, _costPath), 0);
  });

  testWidgets('back from an invoice, the product is read again', (
    tester,
  ) async {
    final http = FakeHttp({
      'GET /api/v1/me': (_) => meJson(['inventory.read', 'inventory.cost']),
      'GET /api/v1/inventory/stock/products': (_) => {'items': [], 'total': 0},
      'GET /api/v1/inventory/stock': (_) => {'items': [], 'total': 0},
      'GET /api/v1/inventory/reservations': (_) => <Object?>[],
      'GET /api/v1/inventory/moves': (_) => {'items': [], 'total': 0},
      _costPath: (_) => _cost([
        _change(
          1,
          'invoice_price',
          document: 'supplier_invoice',
          number: 'INV-1',
        ),
      ], 1),
    });
    final active = ValueNotifier(true);
    final dirty = ValueNotifier(false);
    addTearDown(active.dispose);
    addTearDown(dirty.dispose);
    await _pump(
      tester,
      http,
      ValueListenableBuilder(
        valueListenable: active,
        child: const ProductStockScreen(id: 'p1'),
        builder: (_, v, child) => TabScope(
          id: 1,
          active: v,
          dirty: dirty,
          setTitle: (_) {},
          child: child!,
        ),
      ),
    );
    expect(_reads(http, _costPath), 1);
    await tester.tap(find.textContaining('INV-1'));
    await tester.pumpAndSettle();
    expect(find.text('AT /supplier-invoices/d1'), findsOneWidget);
    expect(_reads(http, _costPath), 1);
    GoRouter.of(tester.element(find.text('AT /supplier-invoices/d1'))).pop();
    await tester.pumpAndSettle();
    expect(_reads(http, _costPath), 2);

    // The same when another tab was in front.
    Future<void> focus(bool v) async {
      active.value = v;
      await _answers(tester);
    }

    await focus(false);
    expect(_reads(http, _costPath), 2);
    await focus(true);
    expect(_reads(http, _costPath), 3);
    expect(_reads(http, 'GET /api/v1/inventory/moves'), 3);
  });

  testWidgets('only the last reading of a product is shown', (tester) async {
    final gates = <Completer<void>>[];
    var hold = false;
    var movePages = 0;
    Completer<void>? moreGate;
    late final FakeHttp http;
    Map<String, Object?> product(String onHand) => {
      'items': [
        {
          'product_id': 'p1',
          'code': 'MOTOR',
          'name': 'Motor',
          'unit': 'pcs',
          'tracking': 'none',
          'barcodes': <Object?>[],
          'on_hand': onHand,
          'in_vans': '0',
          'in_transit': '0',
          'reserved': '0',
          'available': onHand,
          'below_reorder': false,
        },
      ],
      'total': 1,
    };
    http = FakeHttp({
      'GET /api/v1/me': (_) => meJson(['inventory.read']),
      'GET /api/v1/inventory/stock/products': (_) async {
        if (!hold) return product('1');
        final gate = Completer<void>();
        gates.add(gate);
        final answer = '${gates.length + 10}';
        await gate.future;
        return product(answer);
      },
      'GET /api/v1/inventory/stock': (_) => {'items': [], 'total': 0},
      'GET /api/v1/inventory/reservations': (_) => <Object?>[],
      'GET /api/v1/inventory/moves': (_) async {
        final offset = http.queries.last['offset'] as int? ?? 0;
        if (offset > 0) {
          movePages++;
          await moreGate?.future;
        }
        return {
          'items': [
            for (var i = offset; i < offset + 30 && i < 90; i++) _move(i),
          ],
          'total': 90,
        };
      },
    });
    final active = ValueNotifier(true);
    final dirty = ValueNotifier(false);
    addTearDown(active.dispose);
    addTearDown(dirty.dispose);
    await _pump(
      tester,
      http,
      ValueListenableBuilder(
        valueListenable: active,
        child: const ProductStockScreen(id: 'p1'),
        builder: (_, v, child) => TabScope(
          id: 1,
          active: v,
          dirty: dirty,
          setTitle: (_) {},
          child: child!,
        ),
      ),
    );
    Future<void> refocus() async {
      active.value = false;
      await tester.pump();
      active.value = true;
      await _wait(tester);
    }

    // The newer reading answers first.
    hold = true;
    await refocus();
    await refocus();
    expect(gates, hasLength(2));
    gates[1].complete();
    await _answers(tester);
    expect(find.text('12 pcs'), findsWidgets);
    gates[0].complete();
    await _answers(tester);
    expect(find.text('12 pcs'), findsWidgets);
    expect(find.text('11 pcs'), findsNothing);

    // Older moves that were asked for before a reading are not added after it.
    hold = false;
    final list = find.byType(Scrollable).first;
    Future<void> more() async {
      await tester.scrollUntilVisible(
        find.text('Load more'),
        400,
        scrollable: list,
      );
      await tester.tap(find.text('Load more'));
      await _wait(tester);
    }

    await more();
    expect(movePages, 1);
    moreGate = Completer<void>();
    await more();
    expect(movePages, 2);
    await refocus();
    moreGate.complete();
    moreGate = null;
    await _answers(tester);
    await more();
    await _answers(tester);
    // Asked from the end of what is shown: nothing was added in between.
    expect(http.queries.last['offset'], 30);

    // While the page is read again, no older moves can be asked for.
    hold = true;
    final pages = movePages;
    await refocus();
    await more();
    expect(movePages, pages);
    gates.last.complete();
    await _answers(tester);
    await more();
    await _answers(tester);
    expect(movePages, pages + 1);

    // Nor does a failure of older moves belong to a list that was read since.
    hold = false;
    moreGate = Completer<void>();
    await more();
    expect(movePages, pages + 2);
    await refocus();
    moreGate.completeError(StateError('no older moves'));
    await _answers(tester);
    expect(find.text('Retry'), findsNothing);
    expect(find.text('Load more'), findsOneWidget);
  });

  testWidgets('a list that keeps changing stops reading and can be retried', (
    tester,
  ) async {
    var newest = 400;
    var changing = false;
    var asked = 0;
    late final FakeHttp http;
    http = FakeHttp({
      'GET /api/v1/me': (_) => meJson(['inventory.read', 'inventory.cost']),
      _costPath: (_) {
        final q = http.queries.last;
        asked++;
        if (changing) newest++;
        final limit = (q['limit'] as int).clamp(1, 200);
        return _cost([
          for (
            var i = newest - (q['offset'] as int), n = 0;
            i > 0 && n < limit;
            i--, n++
          )
            _change(i, 'manual_receipt', quantity: '$i', amount: '$i'),
        ], newest);
      },
    });
    await _pump(
      tester,
      http,
      const SingleChildScrollView(
        child: ProductCostSection(product: 'p1', version: 1),
      ),
    );
    Future<void> press() async {
      final button = find.byKey(const ValueKey('cost-changes-more'));
      await tester.ensureVisible(button);
      await tester.tap(button);
      await _answers(tester);
    }

    for (var i = 0; i < 4; i++) {
      await press();
    }
    int shown() => tester.widgetList(find.byType(ListTile)).length;
    expect(shown(), 205);
    // Dio reads a long answer outside the clock of the test.
    Future<void> until(bool Function() done) async {
      for (var i = 0; i < 100 && !done(); i++) {
        await tester.runAsync(
          () => Future<void>.delayed(const Duration(milliseconds: 20)),
        );
        await _answers(tester);
      }
      expect(done(), isTrue);
    }

    changing = true;
    asked = 0;
    await press();
    await until(() => find.text('Retry').evaluate().isNotEmpty);
    expect(asked, lessThan(10));
    // What was shown stays, with a button to try again.
    expect(shown(), 205);
    expect(find.text('Retry'), findsOneWidget);
    changing = false;
    await press();
    await until(() => shown() != 205);
    expect(find.text('Retry'), findsNothing);
    // The newest 255 of them, each once.
    expect(shown(), 255);
    for (var i = newest; i > newest - 255; i--) {
      expect(find.text('Manual receipt · +$i'), findsOneWidget);
    }
  });
}
