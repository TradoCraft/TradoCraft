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
  Widget home,
) async {
  tester.view.physicalSize = const Size(1400, 1200);
  tester.view.devicePixelRatio = 1;
  addTearDown(tester.view.reset);
  final container = ProviderContainer(
    overrides: [dioProvider.overrideWithValue(fakeDio(http))],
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
}
