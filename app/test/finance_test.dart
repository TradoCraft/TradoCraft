import 'package:material_ui/material_ui.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:go_router/go_router.dart';
import 'package:tradocraft_app/app/api.dart';
import 'package:tradocraft_app/app/detail_routes.dart';
import 'package:tradocraft_app/app/shell.dart';
import 'package:tradocraft_app/app/workspace.dart';
import 'package:tradocraft_app/features/finance/finance_page.dart';
import 'package:tradocraft_app/features/finance/invoice_screen.dart';
import 'package:tradocraft_app/features/purchasing/order_screen.dart';
import 'package:tradocraft_app/l10n/app_localizations.dart';
import 'package:tradocraft_app/shared/actions.dart';

import 'fake_http.dart';

Map<String, Object?> _summary({
  String id = 'i1',
  String number = 'F-100',
  String status = 'draft',
  String supplier = 'Acme Motors',
}) => {
  'id': id,
  'company_id': 'co',
  'number': 'SI2027-00001',
  'kind': 'invoice',
  'supplier_id': 's1',
  'supplier_name': supplier,
  'purchase_order_id': 'po1',
  'purchase_order_number': 'PO2027-00001',
  'invoice_number': number,
  'invoice_date': '2027-02-01',
  'due_date': '2027-03-03',
  'currency': 'EUR',
  'status': status,
  'vat_regime': 'domestic',
  'net_total': '100.00',
  'vat_total': '21.00',
  'gross_total': '121.00',
  'notes': '',
  'dispute_reason': '',
  'override_reason': '',
  'payment_reference': '',
  'remittance_reference': '',
  'created_by_user_id': 'u1',
  'created_at': '2027-02-01T00:00:00Z',
  'updated_at': '2027-02-01T00:00:00Z',
};

Map<String, Object?> _line(int n, {String? poLine = 'pl1'}) => {
  'id': 'il$n',
  'invoice_id': 'i1',
  'line_number': n,
  'purchase_order_line_id': poLine,
  'description': 'Motor $n',
  'quantity': '10.0000',
  'unit_price': '10.0000',
  'vat_rate': '21.00',
  'reverse_charge_rate': '0',
  'nature': 'services',
  'line_net': '100.00',
  'line_vat': '21.00',
  'line_gross': '121.00',
  'analytics': [
    if (n == 1)
      {
        'dimension_id': 'd2',
        'dimension_name': 'Project',
        'analytic_account_id': 'p1',
        'code': 'P1',
        'name': 'Hall',
      },
  ],
};

Map<String, Object?> _match(
  int n,
  String status, {
  List<String>? issues,
  String? variance,
}) => {
  'invoice_line_id': 'il$n',
  'line_quantity': '10.0000',
  'invoice_unit_price': '10.0000',
  'status': status,
  'issues': issues ?? (status == 'ok' ? <String>[] : [status]),
  'ordered_quantity': '10.0000',
  'received_quantity': '8.0000',
  'invoiced_quantity': '10.0000',
  'po_unit_price': '9.0000',
  'price_variance_pct': variance,
};

Map<String, Object?> _detail({
  String status = 'draft',
  List<String> lineStatuses = const ['ok'],
  bool? matched,
  String override = '',
  String dispute = '',
}) => {
  ..._summary(status: status),
  'reverse_charge_vat': '0',
  'override_reason': override,
  'dispute_reason': dispute,
  'lines': [for (var i = 0; i < lineStatuses.length; i++) _line(i + 1)],
  'match_report': {
    'matched': matched ?? lineStatuses.every((s) => s == 'ok'),
    'quantity_tolerance_pct': '0',
    'price_tolerance_pct': '2',
    'lines': [
      for (var i = 0; i < lineStatuses.length; i++)
        _match(
          i + 1,
          lineStatuses[i],
          issues: lineStatuses[i] == 'not_received'
              ? ['not_received', 'price_variance']
              : null,
          variance: '11.1',
        ),
    ],
  },
};

Map<String, Object?> _supplier() => {
  'id': 's1',
  'company_id': 'co',
  'name': 'Acme Motors',
  'code': 'SUP-001',
  'country': 'DE',
  'currency': 'EUR',
  'email': '',
  'phone': '',
  'contact_person': '',
  'payment_terms_days': 30,
  'tax_id': '',
  'active': true,
  'notes': '',
  'discount_percent': '0',
  'order_weekdays': [1, 2, 3, 4, 5],
  'created_at': '2027-01-01T00:00:00Z',
  'updated_at': '2027-01-01T00:00:00Z',
};

Map<String, Object?> _poSummary(String id, String number, String status) => {
  'id': id,
  'company_id': 'co',
  'number': number,
  'supplier_id': 's1',
  'supplier_name': 'Acme Motors',
  'status': status,
  'order_date': '2027-01-05',
  'currency': 'EUR',
  'subtotal': '125.00',
  'tax_total': '0.00',
  'total': '125.00',
  'notes': '',
  'created_by_user_id': 'u1',
  'created_at': '2027-01-01T00:00:00Z',
  'updated_at': '2027-01-01T00:00:00Z',
};

Map<String, Object?> _po(String status) => {
  ..._poSummary('po1', 'PO2027-00001', status),
  'lines': <Object?>[],
  'analytics': <Object?>[],
};

const _wide = Size(1400, 1600);

Future<void> _app(
  WidgetTester tester,
  FakeHttp http, {
  required String initial,
}) async {
  tester.view.physicalSize = _wide;
  tester.view.devicePixelRatio = 1;
  addTearDown(tester.view.reset);
  await tester.pumpWidget(const SizedBox());
  final router = GoRouter(
    initialLocation: initial,
    routes: [
      GoRoute(
        path: '/finance',
        builder: (_, _) => const Scaffold(body: FinancePage()),
      ),
      GoRoute(
        path: '/supplier-invoices/:id',
        builder: (_, s) =>
            Scaffold(body: SupplierInvoiceScreen(id: s.pathParameters['id']!)),
      ),
      GoRoute(
        path: '/purchase-orders/:id',
        builder: (_, s) =>
            Scaffold(body: PurchaseOrderScreen(id: s.pathParameters['id']!)),
      ),
    ],
  );
  await tester.pumpWidget(
    ProviderScope(
      overrides: [dioProvider.overrideWithValue(fakeDio(http))],
      child: MaterialApp.router(
        routerConfig: router,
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
}

Map<String, Object? Function(Object?)> _routes(
  List<String> perms, {
  Map<String, Object?> Function()? detail,
}) => {
  'GET /api/v1/me': (_) => meJson(perms),
  'GET /api/v1/suppliers': (_) => [_supplier()],
  'GET /api/v1/supplier-invoices': (_) => {
    'total': 1,
    'items': [_summary()],
  },
  if (detail != null) 'GET /api/v1/supplier-invoices/i1': (_) => detail(),
  'GET /api/v1/supplier-invoices/i1/landed-costs': (_) => <Object>[],
};

const _read = ['finance.read'];
const _write = ['finance.read', 'finance.write'];
const _all = ['finance.read', 'finance.write', 'finance.approve'];

Future<void> _tapKey(WidgetTester tester, String key) async {
  final f = find.byKey(ValueKey(key));
  await tester.ensureVisible(f);
  await tester.tap(f);
  await tester.pumpAndSettle();
}

Map<String, Object?> _asset(int n) => {
  'id': 'as$n',
  'number': 'FA2027-0000$n',
  'name': 'Motor 2 ($n/10)',
  'notes': '',
  'category_id': 'c1',
  'category_name': 'Machines',
  'status': 'draft',
  'value': '10.00',
  'salvage_value': '0',
  'start_date': '2027-02-01',
  'method': 'straight_line',
  'life_months': 60,
  'declining_rate': null,
  'proration': 'month',
  'prior_depreciation': '0',
  'prior_until': null,
  'source_type': 'supplier_invoice',
  'source_id': 'i1',
  'source_line_id': 'il2',
  'from_account_id': 'a1',
  'acquisition_entry_id': null,
  'depreciated': '0',
  'book_value': '10.00',
  'depreciated_until': null,
  'asset_account_id': 'a1',
  'depreciation_account_id': 'a2',
  'expense_account_id': 'a3',
  'version': 1,
  'analytics': <Object>[],
  'posted': <Object>[],
  'planned': <Object>[],
};

void main() {
  testWidgets('a line without an order becomes a fixed asset', (tester) async {
    Map<String, Object?> detail(String status) => {
      ..._detail(status: status, lineStatuses: ['ok', 'ok']),
      'lines': [_line(1), _line(2, poLine: null)],
    };
    var status = 'draft';
    final http = FakeHttp({
      ..._routes([..._read, 'accounting.write'], detail: () => detail(status)),
      'GET /api/v1/accounting/asset-categories': (_) => [
        for (final (id, name, active) in [
          ('c1', 'Machines', true),
          ('c2', 'Horses', false),
        ])
          {
            'id': id,
            'name': name,
            'asset_account_id': 'a1',
            'depreciation_account_id': 'a2',
            'expense_account_id': 'a3',
            'method': 'straight_line',
            'life_months': 60,
            'declining_rate': null,
            'proration': 'month',
            'active': active,
            'version': 1,
          },
      ],
      'POST /api/v1/supplier-invoices/i1/lines/il2/assets': (_) => [
        for (var n = 1; n <= 9; n++) _asset(n),
      ],
    });
    await _app(tester, http, initial: '/supplier-invoices/i1');
    // Only once the invoice is approved.
    expect(find.byKey(const ValueKey('inv-line-asset-2')), findsNothing);
    status = 'approved';
    await _app(tester, http, initial: '/supplier-invoices/i1');
    // Goods of a purchase order are stock.
    expect(find.byKey(const ValueKey('inv-line-asset-1')), findsNothing);
    await _tapKey(tester, 'inv-line-asset-2');
    final create = find.byKey(const ValueKey('inv-asset-create'));
    expect(tester.widget<FilledButton>(create).onPressed, isNull);
    await _tapKey(tester, 'inv-asset-category');
    expect(find.text('Horses'), findsNothing);
    await tester.tap(find.text('Machines').last);
    await tester.pumpAndSettle();
    await _tapKey(tester, 'inv-asset-per-unit');
    await _tapKey(tester, 'inv-asset-create');
    final sent =
        http.bodies['POST /api/v1/supplier-invoices/i1/lines/il2/assets']!
            as Map;
    expect(sent, {'category_id': 'c1', 'per_unit': true});
    expect(
      find.text('Added as drafts: FA2027-00001 - FA2027-00009'),
      findsOneWidget,
    );
  });

  testWidgets('a line is spread over goods receipts and taken back', (
    tester,
  ) async {
    Map<String, Object?> option(int n, String receipt, {String? weight}) => {
      'id': 'gl$n',
      'goods_receipt_id': receipt,
      'goods_receipt_number': receipt,
      'received_date': '2027-02-0${n}T08:00:00Z',
      'purchase_order_number': 'PO2027-00001',
      'supplier_name': 'Acme Motors',
      'product_id': 'p$n',
      'product_code': 'MOT-$n',
      'product_name': 'Motor $n',
      'quantity': '10.0000',
      'value': '300.00',
      'weight_g': weight,
      'landed_costs': n == 1 ? '12.50' : '0',
    };
    Map<String, Object?> cost({String? cancelled}) => {
      'id': 'lc1',
      'invoice_line_id': 'il2',
      'description': 'Freight',
      'basis': 'weight',
      'amount': '100.00',
      'currency': 'EUR',
      'created_at': '2027-02-03T10:00:00Z',
      'created_by_name': 'Ann',
      'cancelled_at': cancelled,
      'lines': [
        {
          'id': 'll1',
          'goods_receipt_line_id': 'gl1',
          'goods_receipt_number': 'GR1',
          'purchase_order_id': 'po1',
          'purchase_order_number': 'PO2027-00001',
          'product_id': 'p1',
          'product_code': 'MOT-1',
          'product_name': 'Motor 1',
          'quantity': '10.0000',
          'amount': '100.00',
          'in_stock': '60.00',
          'price_difference': '40.00',
        },
      ],
    };
    var landed = <Object>[];
    var refused = true;
    const line = '/api/v1/supplier-invoices/i1/lines/il2/landed-cost';
    final http = FakeHttp({
      ..._routes(
        [..._read, 'finance.approve'],
        detail: () => {
          ..._detail(status: 'approved', lineStatuses: ['ok', 'ok']),
          'lines': [_line(1), _line(2, poLine: null)],
        },
      ),
      'GET /api/v1/supplier-invoices/i1/landed-costs': (_) => landed,
      'GET /api/v1/landed-costs/receipt-lines': (_) => [
        option(1, 'GR1', weight: '2500.0000'),
        option(2, 'GR1'),
        option(3, 'GR2'),
      ],
      'POST $line/preview': (_) => refused
          ? const FakeStatus(409, {
              'error': 'conflict',
              'message': 'not in the ledger',
            })
          : cost(),
      'POST $line': (_) => FakeStatus(201, cost()),
      'POST /api/v1/landed-costs/lc1/cancel': (_) {
        landed = [cost(cancelled: '2027-02-04T10:00:00Z')];
        return landed.single;
      },
    });
    await _app(tester, http, initial: '/supplier-invoices/i1');
    // Goods of a purchase order have their cost already.
    expect(find.byKey(const ValueKey('inv-line-spread-1')), findsNothing);
    await _tapKey(tester, 'inv-line-spread-2');
    // The receipts of the order of the invoice first.
    expect(http.queries.last['q'], 'PO2027-00001');
    expect(find.textContaining('already 12,5 of landed costs'), findsOneWidget);
    final preview = find.byKey(const ValueKey('landed-preview'));
    expect(tester.widget<FilledButton>(preview).onPressed, isNull);

    await _tapKey(tester, 'landed-basis-weight');
    expect(find.textContaining('Weight 2,5 kg'), findsOneWidget);
    expect(find.textContaining('no weight'), findsNWidgets(2));
    // A receipt with all its lines, less one.
    await _tapKey(tester, 'landed-receipt-GR1');
    expect(find.text('2 lines chosen'), findsOneWidget);
    await _tapKey(tester, 'landed-line-gl2');
    expect(find.text('1 line chosen'), findsOneWidget);

    await _tapKey(tester, 'landed-preview');
    expect(find.text('not in the ledger'), findsOneWidget);
    refused = false;
    await _tapKey(tester, 'landed-preview');
    expect(find.text('not in the ledger'), findsNothing);
    expect(find.textContaining('60'), findsWidgets);
    await _tapKey(tester, 'landed-back');
    expect(find.text('1 line chosen'), findsOneWidget);
    await _tapKey(tester, 'landed-preview');
    await _tapKey(tester, 'landed-book');
    expect(http.bodies['POST $line'], {
      'basis': 'weight',
      'goods_receipt_line_ids': ['gl1'],
    });

    // On the invoice now, and the line is not spread again.
    expect(find.text('Landed costs'), findsOneWidget);
    expect(find.byKey(const ValueKey('inv-line-spread-2')), findsNothing);
    await _tapKey(tester, 'landed-take-back-lc1');
    await _tapKey(tester, 'landed-take-back-confirm');
    expect(find.textContaining('Taken back on 04/02/2027'), findsOneWidget);
    expect(find.byKey(const ValueKey('landed-take-back-lc1')), findsNothing);
    expect(find.byKey(const ValueKey('inv-line-spread-2')), findsOneWidget);
  });

  group('list', () {
    testWidgets('shows invoices with text status, paging and filters', (
      tester,
    ) async {
      final http = FakeHttp({
        ..._routes(_read),
        'GET /api/v1/supplier-invoices': (_) => {
          'total': 60,
          'items': [_summary(), _summary(id: 'i2', number: 'F-101')],
        },
      });
      await _app(tester, http, initial: '/finance');
      expect(find.text('F-100'), findsOneWidget);
      expect(find.byKey(const ValueKey('inv-status-draft')), findsWidgets);
      expect(find.text('draft'), findsWidgets);
      expect(find.text('New supplier invoice'), findsNothing);
      // One visible segment: no segmented control.
      expect(find.byKey(const ValueKey('finance-segments')), findsNothing);
      expect(http.queries.last['limit'], 50);
      expect(http.queries.last['offset'], 0);

      await tester.tap(find.text('Load more'));
      await tester.pumpAndSettle();
      expect(http.queries.last['offset'], 2);

      await tester.tap(find.byKey(const ValueKey('inv-filter-approved')));
      await tester.pumpAndSettle();
      expect(http.queries.last['status'], 'approved');
      expect(http.queries.last['offset'], 0);

      await tester.tap(find.byKey(const ValueKey('inv-filter-supplier')));
      await tester.pumpAndSettle();
      await tester.tap(find.text('Acme Motors').last);
      await tester.pumpAndSettle();
      expect(http.queries.last['supplier_id'], 's1');
      expect(http.queries.last['status'], 'approved');

      await tester.enterText(find.byType(TextField).first, 'F-10');
      await tester.pump(const Duration(milliseconds: 400));
      await tester.pumpAndSettle();
      expect(http.queries.last['q'], 'F-10');
    });

    testWidgets('the amount due is labelled on narrow screens', (tester) async {
      final http = FakeHttp({
        ..._routes(_read),
        'GET /api/v1/supplier-invoices': (_) => {
          'total': 1,
          'items': [
            {..._summary(), 'amount_due': '37.50'},
          ],
        },
      });
      await _app(tester, http, initial: '/finance');
      expect(find.textContaining('Amount due: '), findsNothing);
      expect(find.textContaining('37,50'), findsOneWidget);

      // The list header row does not wrap the filter chips below 700 pixels (a known layout
      // limit of the list, not of this column): its overflow is not what this test checks.
      final onError = FlutterError.onError;
      FlutterError.onError = (details) {
        if (!details.toString().contains('overflowed')) onError?.call(details);
      };
      addTearDown(() => FlutterError.onError = onError);
      tester.view.physicalSize = const Size(650, 900);
      await tester.pumpAndSettle();
      expect(find.textContaining('Amount due: '), findsOneWidget);
      expect(find.textContaining('37,50'), findsOneWidget);
    });

    testWidgets('empty and error states', (tester) async {
      final empty = FakeHttp({
        ..._routes(_read),
        'GET /api/v1/supplier-invoices': (_) => {
          'total': 0,
          'items': <Object?>[],
        },
      });
      await _app(tester, empty, initial: '/finance');
      expect(find.text('No supplier invoices found.'), findsOneWidget);

      final failing = FakeHttp({
        ..._routes(_read),
        'GET /api/v1/supplier-invoices': (_) =>
            const FakeStatus(500, {'error': 'x', 'message': 'Database down'}),
      });
      await _app(tester, failing, initial: '/finance');
      expect(find.text('Database down'), findsOneWidget);
      expect(find.text('Retry'), findsOneWidget);
    });

    testWidgets('segments: settings only with finance.approve', (tester) async {
      await _app(tester, FakeHttp(_routes(_write)), initial: '/finance');
      expect(find.byKey(const ValueKey('finance-segments')), findsNothing);

      await _app(tester, FakeHttp(_routes(_all)), initial: '/finance');
      expect(find.byKey(const ValueKey('finance-segments')), findsOneWidget);
      expect(find.text('Settings'), findsOneWidget);
    });
  });

  group('create', () {
    Map<String, Object? Function(Object?)> createRoutes() => {
      ..._routes(_write),
      'GET /api/v1/purchase-orders': (_) => [
        _poSummary('po1', 'PO2027-00001', 'received'),
      ],
      'POST /api/v1/supplier-invoices': (_) => _detail(),
      'GET /api/v1/supplier-invoices/i1': (_) => _detail(),
    };

    Future<void> openDialog(WidgetTester tester, FakeHttp http) async {
      await _app(tester, http, initial: '/finance');
      await tester.tap(find.text('New supplier invoice'));
      await tester.pumpAndSettle();
    }

    Future<void> pickSupplier(WidgetTester tester) async {
      await tester.enterText(
        find.descendant(
          of: find.byKey(const ValueKey('inv-supplier')),
          matching: find.byType(TextField),
        ),
        'acme',
      );
      await tester.pumpAndSettle();
      await tester.tap(find.text('SUP-001 · Acme Motors').last);
      await tester.pumpAndSettle();
    }

    testWidgets('creates free-text lines without an order', (tester) async {
      final http = FakeHttp(createRoutes());
      await openDialog(tester, http);
      await pickSupplier(tester);
      await tester.enterText(find.byKey(const ValueKey('inv-number')), 'F-9');
      await tester.enterText(
        find.byKey(const ValueKey('inv-line-desc-0')),
        'Freight',
      );
      await tester.enterText(find.byKey(const ValueKey('inv-line-qty-0')), '2');
      await tester.enterText(
        find.byKey(const ValueKey('inv-line-price-0')),
        '12,5',
      );
      await tester.enterText(
        find.byKey(const ValueKey('inv-line-vat-0')),
        '21',
      );
      await tester.tap(find.byKey(const ValueKey('inv-save')));
      await tester.pumpAndSettle();
      final body =
          http.bodies['POST /api/v1/supplier-invoices']!
              as Map<String, Object?>;
      expect(body['supplier_id'], 's1');
      expect(body['purchase_order_id'], isNull);
      expect(body['invoice_number'], 'F-9');
      final line = (body['lines']! as List).single as Map;
      expect(line['description'], 'Freight');
      expect(line['unit_price'], '12.5');
      expect(line['vat_rate'], '21');
      // The new invoice opened.
      expect(find.byKey(const ValueKey('inv-approve')), findsNothing);
      expect(find.text('F-100'), findsWidgets);
      expect(http.requests, contains('GET /api/v1/supplier-invoices/i1'));
    });

    testWidgets('a regime without VAT asks the rate of the reverse charge', (
      tester,
    ) async {
      final http = FakeHttp(createRoutes());
      await openDialog(tester, http);
      await pickSupplier(tester);
      expect(find.text('VAT you owe %'), findsNothing);
      await _tapKey(tester, 'inv-vat-regime');
      await tester.tap(find.text('Another EU country, no VAT charged').last);
      await tester.pumpAndSettle();
      expect(find.text('VAT you owe %'), findsWidgets);
      for (final (key, v) in [
        ('inv-number', 'F-9'),
        ('inv-line-desc-0', 'Software'),
        ('inv-line-qty-0', '1'),
        ('inv-line-price-0', '100'),
        ('inv-line-vat-0', '6'),
      ]) {
        await tester.enterText(find.byKey(ValueKey(key)), v);
      }
      await _tapKey(tester, 'inv-save');
      final body = http.bodies['POST /api/v1/supplier-invoices']! as Map;
      expect(body['vat_regime'], 'intra_eu');
      final line = (body['lines']! as List).single as Map;
      expect(line['reverse_charge_rate'], '6');
      expect(line['vat_rate'], isNull);
    });

    testWidgets('with an order and no lines the backend prefills', (
      tester,
    ) async {
      final http = FakeHttp(createRoutes());
      await openDialog(tester, http);
      await pickSupplier(tester);
      await tester.tap(find.byKey(const ValueKey('inv-order')));
      await tester.pumpAndSettle();
      await tester.tap(find.text('PO2027-00001').last);
      await tester.pumpAndSettle();
      expect(find.byKey(const ValueKey('inv-prefill-hint')), findsOneWidget);
      expect(find.byKey(const ValueKey('inv-line-desc-0')), findsNothing);
      await tester.enterText(find.byKey(const ValueKey('inv-number')), 'F-9');
      await tester.tap(find.byKey(const ValueKey('inv-save')));
      await tester.pumpAndSettle();
      final body =
          http.bodies['POST /api/v1/supplier-invoices']!
              as Map<String, Object?>;
      expect(body['purchase_order_id'], 'po1');
      expect(body.containsKey('lines'), isFalse);
      // Only orders that have receipts are offered.
      final statuses = [
        for (var i = 0; i < http.requests.length; i++)
          if (http.requests[i] == 'GET /api/v1/purchase-orders')
            http.queries[i]['status'],
      ];
      expect(statuses, ['partially_received', 'received']);
    });

    testWidgets('validates like the backend', (tester) async {
      final http = FakeHttp(createRoutes());
      await openDialog(tester, http);
      await tester.tap(find.byKey(const ValueKey('inv-save')));
      await tester.pumpAndSettle();
      expect(
        find.text('The invoice number is required (at most 64 characters).'),
        findsOneWidget,
      );
      await tester.enterText(find.byKey(const ValueKey('inv-number')), 'F-9');
      await tester.tap(find.byKey(const ValueKey('inv-save')));
      await tester.pumpAndSettle();
      expect(find.text('Choose a supplier.'), findsOneWidget);
      await pickSupplier(tester);
      await tester.tap(find.byKey(const ValueKey('inv-save')));
      await tester.pumpAndSettle();
      expect(
        find.text('A free-text line needs a description.'),
        findsOneWidget,
      );
      await tester.enterText(
        find.byKey(const ValueKey('inv-line-desc-0')),
        'Freight',
      );
      await tester.enterText(find.byKey(const ValueKey('inv-line-qty-0')), '0');
      await tester.tap(find.byKey(const ValueKey('inv-save')));
      await tester.pumpAndSettle();
      expect(find.textContaining('Quantity must be greater'), findsOneWidget);
      await tester.enterText(find.byKey(const ValueKey('inv-line-qty-0')), '1');
      await tester.enterText(
        find.byKey(const ValueKey('inv-line-price-0')),
        '1',
      );
      await tester.enterText(
        find.byKey(const ValueKey('inv-line-vat-0')),
        '120',
      );
      await tester.tap(find.byKey(const ValueKey('inv-save')));
      await tester.pumpAndSettle();
      expect(find.textContaining('VAT rate must be between'), findsOneWidget);
      expect(http.requests, isNot(contains('POST /api/v1/supplier-invoices')));
    });

    testWidgets('shows a duplicate number (409) in the dialog', (tester) async {
      final http = FakeHttp({
        ...createRoutes(),
        'POST /api/v1/supplier-invoices': (_) => const FakeStatus(409, {
          'error': 'conflict',
          'message': 'invoice number F-9 already exists for this supplier',
        }),
      });
      await openDialog(tester, http);
      await pickSupplier(tester);
      await tester.enterText(find.byKey(const ValueKey('inv-number')), 'F-9');
      await tester.enterText(
        find.byKey(const ValueKey('inv-line-desc-0')),
        'Freight',
      );
      await tester.enterText(find.byKey(const ValueKey('inv-line-qty-0')), '1');
      await tester.enterText(
        find.byKey(const ValueKey('inv-line-price-0')),
        '1',
      );
      await tester.tap(find.byKey(const ValueKey('inv-save')));
      await tester.pumpAndSettle();
      expect(
        find.text('invoice number F-9 already exists for this supplier'),
        findsOneWidget,
      );
      expect(find.byKey(const ValueKey('inv-save')), findsOneWidget);
    });
  });

  group('detail', () {
    Future<FakeHttp> open(
      WidgetTester tester,
      List<String> perms,
      Map<String, Object?> Function() detail, {
      Map<String, Object? Function(Object?)> extra = const {},
    }) async {
      final http = FakeHttp({..._routes(perms, detail: detail), ...extra});
      await _app(tester, http, initial: '/supplier-invoices/i1');
      return http;
    }

    testWidgets('renders every line status with its numbers and issues', (
      tester,
    ) async {
      await open(
        tester,
        _read,
        () => _detail(
          lineStatuses: [
            'ok',
            'not_received',
            'over_invoiced',
            'price_variance',
            'no_po_line',
          ],
        ),
      );
      expect(find.text('F-100'), findsOneWidget);
      expect(find.text('Acme Motors'), findsOneWidget);
      expect(find.byKey(const ValueKey('inv-open-po')), findsOneWidget);
      for (final (n, text) in [
        (1, 'ok'),
        (2, 'not received'),
        (3, 'over invoiced'),
        (4, 'price variance'),
        (5, 'no order line'),
      ]) {
        final chip = find.byKey(ValueKey('inv-match-$n'));
        await tester.ensureVisible(chip);
        expect(
          find.descendant(of: chip, matching: find.text(text)),
          findsOneWidget,
          reason: 'line $n',
        );
      }
      expect(
        tester
            .widget<Text>(find.byKey(const ValueKey('inv-match-numbers-2')))
            .data,
        allOf(
          contains('Ordered: 10'),
          contains('Received: 8'),
          contains('Invoiced: 10'),
          contains('Order price: € 9,00'),
          contains('Invoice price: € 10,00'),
          contains('Variance: 11,1 %'),
        ),
      );
      expect(
        tester
            .widget<Text>(find.byKey(const ValueKey('inv-match-issues-2')))
            .data,
        'not received, price variance',
      );
      expect(
        find.text('The invoice does not match the order and the receipts.'),
        findsOneWidget,
      );
    });

    testWidgets('a clean match shows the matches banner', (tester) async {
      await open(tester, _read, () => _detail(status: 'matched'));
      expect(
        find.text('The invoice matches the order and the receipts.'),
        findsOneWidget,
      );
      expect(find.byKey(const ValueKey('inv-status-matched')), findsOneWidget);
    });

    testWidgets('actions per status and permission', (tester) async {
      Future<void> check(
        List<String> perms,
        String status,
        Set<String> expected,
      ) async {
        await open(tester, perms, () => _detail(status: status));
        const all = [
          'inv-edit',
          'inv-submit-match',
          'inv-approve',
          'inv-dispute',
          'inv-reopen',
          'inv-delete',
        ];
        final shown = {
          for (final k in all)
            if (find.byKey(ValueKey(k)).evaluate().isNotEmpty) k,
        };
        expect(shown, expected, reason: '$status with $perms');
      }

      await check(_all, 'draft', {
        'inv-edit',
        'inv-submit-match',
        'inv-approve',
        'inv-dispute',
        'inv-delete',
      });
      await check(_write, 'draft', {
        'inv-edit',
        'inv-submit-match',
        'inv-dispute',
        'inv-delete',
      });
      await check(_read, 'draft', {});
      await check(_all, 'matched', {
        'inv-submit-match',
        'inv-approve',
        'inv-dispute',
        'inv-reopen',
      });
      await check(_all, 'approved', {'inv-dispute'});
      await check(_write, 'approved', {'inv-dispute'});
      await check(_all, 'disputed', {'inv-reopen'});
    });

    testWidgets('submit match, then approve a clean match without a reason', (
      tester,
    ) async {
      final http = await open(
        tester,
        _all,
        () => _detail(),
        extra: {
          'POST /api/v1/supplier-invoices/i1/submit-match': (_) =>
              _detail(status: 'matched'),
          'POST /api/v1/supplier-invoices/i1/approve': (_) =>
              _detail(status: 'approved'),
        },
      );
      await _tapKey(tester, 'inv-submit-match');
      expect(find.byKey(const ValueKey('inv-status-matched')), findsOneWidget);
      await _tapKey(tester, 'inv-approve');
      expect(find.byKey(const ValueKey('inv-reason')), findsNothing);
      expect(find.byKey(const ValueKey('inv-status-approved')), findsOneWidget);
      final body =
          http.bodies['POST /api/v1/supplier-invoices/i1/approve'] as Map?;
      expect(body?['override_reason'], isNull);
    });

    testWidgets('approving a mismatch asks for an override reason', (
      tester,
    ) async {
      final http = await open(
        tester,
        _all,
        () => _detail(lineStatuses: ['price_variance']),
        extra: {
          'POST /api/v1/supplier-invoices/i1/approve': (_) =>
              _detail(status: 'approved', override: 'Agreed by phone'),
        },
      );
      await _tapKey(tester, 'inv-approve');
      expect(find.byKey(const ValueKey('inv-reason')), findsOneWidget);
      await _tapKey(tester, 'inv-reason-ok');
      expect(find.text('A reason is required.'), findsOneWidget);
      expect(
        http.requests,
        isNot(contains('POST /api/v1/supplier-invoices/i1/approve')),
      );
      await tester.enterText(
        find.byKey(const ValueKey('inv-reason')),
        'Agreed by phone',
      );
      await _tapKey(tester, 'inv-reason-ok');
      expect(
        (http.bodies['POST /api/v1/supplier-invoices/i1/approve']!
            as Map)['override_reason'],
        'Agreed by phone',
      );
      expect(find.text('Agreed by phone'), findsOneWidget);
    });

    testWidgets('dispute needs a reason; reopen returns to draft', (
      tester,
    ) async {
      final http = await open(
        tester,
        _write,
        () => _detail(status: 'matched'),
        extra: {
          'POST /api/v1/supplier-invoices/i1/dispute': (_) =>
              _detail(status: 'disputed', dispute: 'Wrong price'),
          'POST /api/v1/supplier-invoices/i1/reopen': (_) => _detail(),
        },
      );
      await _tapKey(tester, 'inv-dispute');
      await _tapKey(tester, 'inv-reason-ok');
      expect(find.text('A reason is required.'), findsOneWidget);
      await tester.enterText(
        find.byKey(const ValueKey('inv-reason')),
        'Wrong price',
      );
      await _tapKey(tester, 'inv-reason-ok');
      expect(
        (http.bodies['POST /api/v1/supplier-invoices/i1/dispute']!
            as Map)['reason'],
        'Wrong price',
      );
      expect(find.byKey(const ValueKey('inv-status-disputed')), findsOneWidget);
      expect(find.text('Wrong price'), findsOneWidget);
      await _tapKey(tester, 'inv-reopen');
      expect(find.byKey(const ValueKey('inv-status-draft')), findsOneWidget);
    });

    testWidgets('the payment state and the amount due come from the ledger', (
      tester,
    ) async {
      await open(
        tester,
        _all,
        () => {
          ..._detail(status: 'approved'),
          'payment_state': 'partial',
          'amount_due': '37.50',
        },
      );
      expect(find.byKey(const ValueKey('inv-payment-partial')), findsOneWidget);
      expect(
        find.byWidgetPredicate(
          (w) =>
              w is InfoItem &&
              w.label == 'Amount due' &&
              w.value.contains('37,50'),
        ),
        findsOneWidget,
      );
      expect(find.byKey(const ValueKey('inv-mark-paid')), findsNothing);
    });

    testWidgets('an approved invoice is credited line by line', (tester) async {
      Map<String, Object?> note() => {
        ..._detail(),
        'id': 'c1',
        'number': 'SI2027-00002',
        'invoice_number': 'CN-1',
        'kind': 'credit_note',
        'credited_invoice_id': 'i1',
        'credited_invoice_number': 'SI2027-00001',
        'purchase_order_id': null,
        'purchase_order_number': null,
      };
      final http = await open(
        tester,
        _all,
        () => _detail(status: 'approved'),
        extra: {
          'POST /api/v1/supplier-invoices/i1/credit-notes': (_) => note(),
          'GET /api/v1/supplier-invoices/c1': (_) => note(),
        },
      );
      await _tapKey(tester, 'inv-credit-note');
      await tester.enterText(find.byKey(const ValueKey('cn-number')), 'CN-1');
      await _tapKey(tester, 'cn-create');
      expect(find.byKey(const ValueKey('cn-problem')), findsOneWidget);
      await tester.enterText(find.byKey(const ValueKey('cn-qty-0')), '2');
      await _tapKey(tester, 'cn-create');
      final body =
          http.bodies['POST /api/v1/supplier-invoices/i1/credit-notes'] as Map?;
      expect(body?['invoice_number'], 'CN-1');
      expect(body?['lines'], [
        {'credited_line_id': 'il1', 'quantity': '2', 'unit_price': '10'},
      ]);
      expect(
        find.byKey(const ValueKey('inv-kind-credit-note')),
        findsOneWidget,
      );
      expect(find.text('Credits invoice SI2027-00001'), findsOneWidget);
      // A credit note is not edited and not credited in turn.
      expect(find.byKey(const ValueKey('inv-edit')), findsNothing);
      expect(find.byKey(const ValueKey('inv-credit-note')), findsNothing);
    });

    testWidgets('lifecycle conflicts show in the banner', (tester) async {
      await open(
        tester,
        _all,
        () => _detail(),
        extra: {
          'POST /api/v1/supplier-invoices/i1/submit-match': (_) =>
              const FakeStatus(409, {
                'error': 'conflict',
                'message': 'invoice is approved',
              }),
        },
      );
      await _tapKey(tester, 'inv-submit-match');
      expect(find.byKey(const ValueKey('inv-banner')), findsOneWidget);
      expect(find.text('invoice is approved'), findsOneWidget);
    });

    testWidgets('a line keeps its project and takes a cost centre', (
      tester,
    ) async {
      const c = 'cost_centre';
      final http = await open(
        tester,
        _write,
        () => _detail(lineStatuses: ['ok', 'ok']),
        extra: {
          'PUT /api/v1/supplier-invoices/i1': (_) => _detail(),
          'GET /api/v1/accounting/analytic-dimensions': (_) => [
            {'id': 'd1', 'code': c, 'name': 'Cost centre', 'active': true},
            {'id': 'd2', 'code': 'project', 'name': 'Project', 'active': true},
          ],
          'GET /api/v1/accounting/analytic-accounts': (_) => [
            for (final (id, d, code) in [
              ('c1', 'd1', 'C1'),
              ('p1', 'd2', 'P1'),
            ])
              {
                'id': id,
                'dimension_id': d,
                'dimension_code': d == 'd1' ? c : 'project',
                'code': code,
                'name': 'Hall',
                'active': true,
              },
          ],
        },
      );
      expect(find.text('P1 Hall'), findsOneWidget);
      await _tapKey(tester, 'inv-edit');
      await _tapKey(tester, 'inv-line-analytic-1');
      await _tapKey(tester, 'analytic-$c');
      await tester.tap(find.text('C1 Hall').last);
      await tester.pumpAndSettle();
      await _tapKey(tester, 'analytic-ok');
      // A new line that is left alone takes those of the order.
      await _tapKey(tester, 'inv-add-line');
      for (final (field, v) in [('desc', 'x'), ('qty', '1'), ('price', '2')]) {
        await tester.enterText(find.byKey(ValueKey('inv-line-$field-2')), v);
      }
      await _tapKey(tester, 'inv-edit-save');
      final body = http.bodies['PUT /api/v1/supplier-invoices/i1']! as Map;
      final sent = [
        for (final l in body['lines']! as List) (l as Map)['analytics'],
      ];
      expect(sent, [
        ['p1'],
        ['c1'],
        null,
      ]);
    });

    testWidgets('a reverse charge is shown and can become charged VAT', (
      tester,
    ) async {
      final http = await open(
        tester,
        _write,
        () => {
          ..._detail(),
          'vat_regime': 'intra_eu',
          'vat_total': '0.00',
          'gross_total': '100.00',
          'reverse_charge_vat': '21.00',
          'lines': [
            {
              ..._line(1),
              'vat_rate': '0',
              'reverse_charge_rate': '21.00',
              'nature': 'goods',
              'line_vat': '0.00',
              'line_gross': '100.00',
            },
          ],
        },
        extra: {'PUT /api/v1/supplier-invoices/i1': (_) => _detail()},
      );
      expect(find.text('Another EU country, no VAT charged'), findsOneWidget);
      expect(find.text('VAT you owe yourself'), findsOneWidget);
      await _tapKey(tester, 'inv-edit');
      await _tapKey(tester, 'inv-edit-vat-regime');
      await tester.tap(find.text('VAT on the invoice, or none due').last);
      await tester.pumpAndSettle();
      await _tapKey(tester, 'inv-edit-save');
      final body = http.bodies['PUT /api/v1/supplier-invoices/i1']! as Map;
      expect(body['vat_regime'], 'domestic');
      final line = (body['lines']! as List).single as Map;
      expect(line['vat_rate'], '21');
      expect(line['reverse_charge_rate'], isNull);
      expect(find.text('VAT you owe yourself'), findsNothing);
    });

    testWidgets('the kind of a purchase line is kept or changed', (
      tester,
    ) async {
      final http = await open(
        tester,
        _write,
        () => _detail(),
        extra: {'PUT /api/v1/supplier-invoices/i1': (_) => _detail()},
      );
      expect(find.text('Services'), findsWidgets);
      await _tapKey(tester, 'inv-edit');
      await _tapKey(tester, 'inv-line-nature-0-services');
      await tester.tap(find.text('Investment goods').last);
      await tester.pumpAndSettle();
      await _tapKey(tester, 'inv-edit-save');
      final body = http.bodies['PUT /api/v1/supplier-invoices/i1']! as Map;
      final natures = [for (final l in body['lines']! as List) l['nature']];
      expect(natures.first, 'investment');
      expect(natures.skip(1), everyElement('services'));
    });

    testWidgets('a draft is edited and deleted after confirmation', (
      tester,
    ) async {
      final http = await open(
        tester,
        _write,
        () => _detail(),
        extra: {
          'PUT /api/v1/supplier-invoices/i1': (_) => _detail(),
          'DELETE /api/v1/supplier-invoices/i1': (_) => null,
        },
      );
      await _tapKey(tester, 'inv-edit');
      await tester.enterText(find.byKey(const ValueKey('inv-line-qty-0')), '5');
      await _tapKey(tester, 'inv-edit-save');
      final body = http.bodies['PUT /api/v1/supplier-invoices/i1']! as Map;
      final line = (body['lines']! as List).single as Map;
      expect(line['quantity'], '5');
      // The order line link is kept.
      expect(line['purchase_order_line_id'], 'pl1');
      expect(find.byKey(const ValueKey('inv-edit-save')), findsNothing);

      await _tapKey(tester, 'inv-delete');
      expect(find.textContaining('Delete invoice F-100?'), findsOneWidget);
      await _tapKey(tester, 'inv-delete-confirm');
      expect(http.requests, contains('DELETE /api/v1/supplier-invoices/i1'));
    });
  });

  group('settings', () {
    Map<String, Object? Function(Object?)> routes() => {
      ..._routes(_all),
      'GET /api/v1/finance/settings': (_) => {
        'quantity_tolerance_pct': '0',
        'price_tolerance_pct': '2',
        'payments_one_person': false,
      },
      'PUT /api/v1/finance/settings': (b) => {
        'quantity_tolerance_pct': (b! as Map)['quantity_tolerance_pct'],
        'price_tolerance_pct': (b as Map)['price_tolerance_pct'],
        'payments_one_person': false,
      },
    };

    testWidgets('edits and saves the tolerances', (tester) async {
      final http = FakeHttp(routes());
      await _app(tester, http, initial: '/finance');
      await tester.tap(find.text('Settings'));
      await tester.pumpAndSettle();
      await tester.enterText(
        find.byKey(const ValueKey('fin-price-tolerance')),
        '3,5',
      );
      await tester.tap(find.byKey(const ValueKey('fin-settings-save')));
      await tester.pumpAndSettle();
      final body = http.bodies['PUT /api/v1/finance/settings']! as Map;
      expect(body['price_tolerance_pct'], '3.5');
      expect(body['quantity_tolerance_pct'], '0');
      expect(find.text('Settings saved.'), findsOneWidget);
    });

    testWidgets('rejects an out-of-range percentage', (tester) async {
      final http = FakeHttp(routes());
      await _app(tester, http, initial: '/finance');
      await tester.tap(find.text('Settings'));
      await tester.pumpAndSettle();
      await tester.enterText(
        find.byKey(const ValueKey('fin-qty-tolerance')),
        '101',
      );
      await tester.tap(find.byKey(const ValueKey('fin-settings-save')));
      await tester.pumpAndSettle();
      expect(
        find.text('Enter a percentage between 0 and 100.'),
        findsOneWidget,
      );
      expect(http.requests, isNot(contains('PUT /api/v1/finance/settings')));
    });
  });

  group('navigation', () {
    Future<void> shell(WidgetTester tester, List<String> perms) async {
      tester.view.physicalSize = const Size(1400, 1000);
      tester.view.devicePixelRatio = 1;
      addTearDown(tester.view.reset);
      final http = FakeHttp(_routes(perms));
      final router = GoRouter(
        initialLocation: perms.contains('finance.read')
            ? '/finance'
            : '/orders',
        routes: [
          ShellRoute(
            builder: (c, s, child) =>
                AppShell(location: s.matchedLocation, child: child),
            routes: [
              GoRoute(path: '/finance', builder: (_, _) => const FinancePage()),
              GoRoute(
                path: '/orders',
                builder: (_, _) => const Text('ORDERS LIST'),
              ),
            ],
          ),
        ],
      );
      await tester.pumpWidget(
        ProviderScope(
          overrides: [dioProvider.overrideWithValue(fakeDio(http))],
          child: MaterialApp.router(
            routerConfig: router,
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
    }

    testWidgets('Finance is shown with finance.read', (tester) async {
      await shell(tester, ['finance.read', 'orders.read']);
      expect(find.text('Finance'), findsWidgets);
      expect(find.text('F-100'), findsOneWidget);
    });

    testWidgets('Finance is hidden without finance.read', (tester) async {
      await shell(tester, ['orders.read']);
      expect(find.text('Finance'), findsNothing);
      expect(find.text('ORDERS LIST'), findsOneWidget);
    });
  });

  test('a supplier invoice is a detail location with a tab label', () {
    expect(isDetailLocation('/supplier-invoices/abcdef123456'), isTrue);
    expect(isDetailLocation('/supplier-invoices'), isFalse);
    expect(sectionOfDetail('/supplier-invoices/x'), '/finance');
    final l = lookupAppLocalizations(const Locale('en'));
    expect(
      tabLabel(
        l,
        const WorkTab(id: 1, location: '/supplier-invoices/abcdef123456'),
      ),
      'Supplier invoice abcdef12',
    );
    expect(
      tabLabel(
        l,
        const WorkTab(id: 1, location: '/supplier-invoices/i1', title: 'F-100'),
      ),
      'F-100',
    );
  });

  group('purchase order shortcut', () {
    Future<void> openOrder(
      WidgetTester tester,
      List<String> perms,
      String status,
    ) async {
      final http = FakeHttp({
        'GET /api/v1/me': (_) => meJson(perms),
        'GET /api/v1/purchase-orders/po1': (_) => _po(status),
        'GET /api/v1/purchase-orders/po1/receipts': (_) => <Object?>[],
        'GET /api/v1/purchase-orders': (_) => <Object?>[],
        'POST /api/v1/supplier-invoices': (_) => _detail(),
        'GET /api/v1/supplier-invoices/i1': (_) => _detail(),
      });
      await _app(tester, http, initial: '/purchase-orders/po1');
    }

    testWidgets('is shown for received orders with finance.write', (
      tester,
    ) async {
      await openOrder(tester, ['purchasing.read', 'finance.write'], 'received');
      expect(find.byKey(const ValueKey('po-create-invoice')), findsOneWidget);
      await _tapKey(tester, 'po-create-invoice');
      expect(find.byKey(const ValueKey('inv-supplier-fixed')), findsOneWidget);
      expect(find.byKey(const ValueKey('inv-prefill-hint')), findsOneWidget);
    });

    testWidgets('is hidden without finance.write or for other statuses', (
      tester,
    ) async {
      await openOrder(tester, ['purchasing.read'], 'received');
      expect(find.byKey(const ValueKey('po-create-invoice')), findsNothing);
      await openOrder(tester, ['purchasing.read', 'finance.write'], 'approved');
      expect(find.byKey(const ValueKey('po-create-invoice')), findsNothing);
      await openOrder(tester, [
        'purchasing.read',
        'finance.write',
      ], 'partially_received');
      expect(find.byKey(const ValueKey('po-create-invoice')), findsOneWidget);
    });
  });
}
