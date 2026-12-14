import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:tradocraft_app/app/api.dart';
import 'package:tradocraft_app/features/admin/price_zones_page.dart';
import 'package:tradocraft_app/features/admin/zone_markups_dialog.dart';
import 'package:tradocraft_app/l10n/app_localizations.dart';

import 'fake_http.dart';

Future<void> _pump(WidgetTester tester, FakeHttp http) async {
  tester.view.physicalSize = const Size(1400, 2000);
  tester.view.devicePixelRatio = 1;
  addTearDown(tester.view.reset);
  await tester.pumpWidget(
    ProviderScope(
      overrides: [dioProvider.overrideWithValue(fakeDio(http))],
      child: MaterialApp(
        locale: const Locale('en'),
        localizationsDelegates: [
          AppLocalizations.delegate,
          ...GlobalMaterialLocalizations.delegates,
        ],
        supportedLocales: AppLocalizations.supportedLocales,
        home: Scaffold(
          body: Consumer(
            builder: (context, ref, _) {
              ref.watch(meProvider);
              return const PriceZonesPage();
            },
          ),
        ),
      ),
    ),
  );
  await tester.pumpAndSettle();
}

const _zones = [
  {'id': 'id-Z1', 'code': 'Z1', 'name': 'Retail', 'sort_order': 1},
];

Map<String, Object?> _supplier(String id, String name) => {
  'id': id,
  'name': name,
  'code': id.toUpperCase(),
  'country': 'de',
  'currency': 'EUR',
  'email': '',
  'phone': '',
  'contact_person': '',
  'payment_terms_days': 30,
  'tax_id': '',
  'active': true,
  'notes': '',
  'discount_percent': '0',
  'company_id': 'c1',
  'order_weekdays': <int>[],
  'created_at': '2027-01-01T00:00:00Z',
  'updated_at': '2027-01-01T00:00:00Z',
};

Map<String, Object?> _line(
  String code,
  String status, {
  String? net,
  String? current,
  String? proposed,
  bool indicative = false,
}) => {
  'product_id': 'p-$code',
  'product_code': code,
  'product_name': 'Product $code',
  'supplier_id': 'acme',
  'supplier_name': 'Acme',
  'markup_percent': '40',
  'net_price': net,
  'current_price': current,
  'proposed_price': proposed,
  'price_is_indicative': indicative,
  'status': status,
};

void main() {
  test('markups are read from the form', () {
    final ok = readMarkups(' 40 ', [('acme', '12,5'), (null, ' ')]);
    expect(ok.problem, isNull);
    expect(ok.input!.defaultPercent, '40');
    expect(ok.input!.suppliers!.single.markupPercent, '12.5');
    expect(readMarkups('', const []).input!.defaultPercent, isNull);
    expect(readMarkups('', [(null, '5')]).problem, MarkupProblem.supplier);
    expect(readMarkups('', [('acme', '')]).problem, MarkupProblem.percent);
    expect(readMarkups('-100', const []).problem, MarkupProblem.percent);
    expect(readMarkups('x', const []).problem, MarkupProblem.percent);
    expect(
      readMarkups('', [('acme', '1'), ('acme', '2')]).problem,
      MarkupProblem.duplicate,
    );
    final families = readMarkups('', const [], [
      ('metal', null, '60'),
      ('metal', 'acme', '80'),
      (null, null, ''),
    ]);
    expect(families.problem, isNull);
    expect(families.input!.families!.map((f) => f.supplierId), [null, 'acme']);
    expect(
      readMarkups('', const [], [(null, 'acme', '5')]).problem,
      MarkupProblem.family,
    );
    expect(
      readMarkups('', const [], [
        ('metal', null, '1'),
        ('metal', null, '2'),
      ]).problem,
      MarkupProblem.duplicateFamily,
    );
  });

  testWidgets('markups are saved, proposed and stored as zone prices', (
    tester,
  ) async {
    var stored = false;
    final http = FakeHttp({
      'GET /api/v1/me': (_) => meJson(['prices.write', 'purchasing.read']),
      'GET /api/v1/price-zones': (_) => _zones,
      'GET /api/v1/suppliers': (_) => [
        _supplier('acme', 'Acme'),
        _supplier('beta', 'Beta'),
      ],
      'GET /api/v1/price-zones/id-Z1/supplier-markups': (_) => {
        'default_percent': '40.00',
        'suppliers': <Object?>[],
        'families': [
          {'family_id': 'metal', 'markup_percent': '60.00'},
        ],
      },
      'GET /api/v1/product-families': (_) => [
        {
          'id': 'metal',
          'code': 'METAL',
          'name': 'Metal parts',
          'active': true,
          'product_count': 2,
        },
        {
          'id': 'small',
          'code': 'SMALL',
          'name': 'Small parts',
          'active': true,
          'product_count': 1,
        },
      ],
      'PUT /api/v1/price-zones/id-Z1/supplier-markups': (b) => b,
      'GET /api/v1/price-zones/id-Z1/supplier-price-proposal': (_) => {
        'valid_from': '2027-06-01',
        'rounding': '0.05',
        'lines': [
          _line(
            'BOLT',
            stored ? 'unchanged' : 'new',
            net: '1.0000',
            current: stored ? '1.40' : null,
            proposed: '1.40',
          ),
          _line(
            'NUT',
            'change',
            net: '2',
            current: '2.5',
            proposed: '2.8',
            indicative: true,
          ),
          _line('RING', 'price_on_request'),
        ],
      },
      'POST /api/v1/price-zones/id-Z1/supplier-price-proposal': (_) {
        stored = true;
        return {'valid_from': '2027-06-01', 'written': 1, 'skipped': 2};
      },
    });
    await _pump(tester, http);
    await tester.tap(find.byKey(const ValueKey('zone-markups-Z1')));
    await tester.pumpAndSettle();
    expect(find.text('Prices from supplier catalogues: Z1'), findsOneWidget);
    expect(find.byKey(const ValueKey('zm-error')), findsNothing);
    expect(
      tester
          .widget<TextField>(find.byKey(const ValueKey('zm-default')))
          .controller!
          .text,
      '40',
    );

    // A row needs a supplier.
    await tester.tap(find.byKey(const ValueKey('zm-add')));
    await tester.pumpAndSettle();
    await tester.enterText(find.byKey(const ValueKey('zm-percent-0')), '12,5');
    await tester.tap(find.byKey(const ValueKey('zm-save')));
    await tester.pumpAndSettle();
    expect(find.text('Choose a supplier for every markup.'), findsOneWidget);
    expect(http.requests, isNot(contains(startsWith('PUT '))));
    await tester.tap(find.byKey(const ValueKey('zm-supplier-0')));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Beta').last);
    await tester.pumpAndSettle();
    // The stored family markup is shown; a second one is for one supplier only.
    expect(find.text('METAL  Metal parts'), findsOneWidget);
    await tester.tap(find.byKey(const ValueKey('zm-add-family')));
    await tester.pumpAndSettle();
    await tester.enterText(
      find.byKey(const ValueKey('zm-family-percent-1')),
      '80',
    );
    await tester.tap(find.byKey(const ValueKey('zm-save')));
    await tester.pumpAndSettle();
    expect(
      find.text('Choose a product family for every family markup.'),
      findsOneWidget,
    );
    await tester.tap(find.byKey(const ValueKey('zm-family-1')));
    await tester.pumpAndSettle();
    await tester.tap(find.text('SMALL  Small parts').last);
    await tester.pumpAndSettle();
    await tester.tap(find.byKey(const ValueKey('zm-family-supplier-1')));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Acme').last);
    await tester.pumpAndSettle();
    await tester.tap(find.byKey(const ValueKey('zm-save')));
    await tester.pumpAndSettle();
    expect(http.bodies['PUT /api/v1/price-zones/id-Z1/supplier-markups'], {
      'default_percent': '40',
      'suppliers': [
        {'supplier_id': 'beta', 'markup_percent': '12.5'},
      ],
      'families': [
        {'family_id': 'metal', 'markup_percent': '60'},
        {'family_id': 'small', 'supplier_id': 'acme', 'markup_percent': '80'},
      ],
    });
    expect(find.byKey(const ValueKey('zm-message')), findsOneWidget);

    // The proposal: indicative prices are left out until asked for.
    await tester.tap(find.byKey(const ValueKey('zm-propose')));
    await tester.pumpAndSettle();
    expect(find.text('From 01/06/2027, rounded to 0,05'), findsOneWidget);
    expect(find.text('BOLT  Product BOLT'), findsOneWidget);
    expect(find.text('2 (indicative)'), findsOneWidget);
    expect(find.text('Price on request'), findsOneWidget);
    expect(find.text('Store 1 zone prices'), findsOneWidget);
    await tester.tap(find.byKey(const ValueKey('zm-indicative')));
    await tester.pumpAndSettle();
    expect(find.text('Store 2 zone prices'), findsOneWidget);
    await tester.tap(find.byKey(const ValueKey('zm-apply')));
    await tester.pumpAndSettle();
    final sent =
        http.bodies['POST /api/v1/price-zones/id-Z1/supplier-price-proposal']!
            as Map;
    expect(sent['include_indicative'], true);
    expect('${sent['valid_from']}', startsWith('2027-06-01'));
    expect(
      find.text('1 zone prices stored from 01/06/2027; 2 left as they are.'),
      findsOneWidget,
    );
    expect(find.text('Unchanged'), findsOneWidget);
  });

  testWidgets('the markups need the right to read purchasing', (tester) async {
    final http = FakeHttp({
      'GET /api/v1/me': (_) => meJson(['prices.write']),
      'GET /api/v1/price-zones': (_) => _zones,
    });
    await _pump(tester, http);
    expect(find.byKey(const ValueKey('zone-edit-Z1')), findsOneWidget);
    expect(find.byKey(const ValueKey('zone-markups-Z1')), findsNothing);
  });

  testWidgets('a server refusal is shown in the dialog', (tester) async {
    final http = FakeHttp({
      'GET /api/v1/me': (_) => meJson(['prices.write', 'purchasing.read']),
      'GET /api/v1/price-zones': (_) => _zones,
      'GET /api/v1/suppliers': (_) => <Object?>[],
      'GET /api/v1/product-families': (_) => <Object?>[],
      'GET /api/v1/price-zones/id-Z1/supplier-markups': (_) => {
        'suppliers': <Object?>[],
        'families': <Object?>[],
      },
      'GET /api/v1/price-zones/id-Z1/supplier-price-proposal': (_) =>
          const FakeStatus(422, {
            'error': 'validation',
            'message': 'the zone has no currency',
          }),
    });
    await _pump(tester, http);
    await tester.tap(find.byKey(const ValueKey('zone-markups-Z1')));
    await tester.pumpAndSettle();
    await tester.tap(find.byKey(const ValueKey('zm-propose')));
    await tester.pumpAndSettle();
    expect(find.byKey(const ValueKey('zm-error')), findsOneWidget);
    expect(find.byKey(const ValueKey('zm-proposal')), findsNothing);
  });
}
