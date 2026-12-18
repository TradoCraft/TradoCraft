import 'package:material_ui/material_ui.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:go_router/go_router.dart';
import 'package:tradocraft_app/app/api.dart';
import 'package:tradocraft_app/features/customers/customer_form.dart';
import 'package:tradocraft_app/features/customers/customers_page.dart';
import 'package:tradocraft_app/features/customers/customer_screen.dart';
import 'package:tradocraft_app/l10n/app_localizations.dart';

import 'fake_http.dart';

/// Delivery address, blocked state, website, mobile and fax on the customer form and list.

const _delivery = {
  'delivery_street': 'Industrielaan 5',
  'delivery_postal_code': '9000',
  'delivery_city': 'Gent',
  'delivery_country_code': 'BE',
};

Map<String, Object?> _customer([Map<String, Object?> extra = const {}]) => {
  ...customerJson(),
  'price_zone_id': 'z1',
  'website': 'www.example.com',
  'mobile': '+32 470 00 00 00',
  'fax': '+32 3 555 01 01',
  ...extra,
};

Future<FakeHttp> _pump(
  WidgetTester t,
  Widget home, {
  Map<String, Object?> customer = const {},
  double width = 1000,
}) async {
  t.view.physicalSize = Size(width, 2400);
  t.view.devicePixelRatio = 1;
  addTearDown(t.view.reset);
  final http = FakeHttp({
    'GET /api/v1/me': (_) => meJson(['customers.read', 'customers.write']),
    'GET /api/v1/customers': (_) => {
      'items': [_customer(customer)],
      'total': 1,
    },
    'GET /api/v1/customers/c2': (_) => _customer(customer),
    'GET /api/v1/customers/c2/counts': (_) => {
      'contacts': 0,
      'closures': 0,
      'product_rebates': 0,
    },
    'PUT /api/v1/customers/c2': (_) => _customer(customer),
    'POST /api/v1/customers': (_) => _customer(customer),
    'GET /api/v1/price-zones': (_) => [
      {'id': 'z1', 'code': 'Z1', 'name': 'Zone', 'sort_order': 1},
    ],
  });
  await t.pumpWidget(
    ProviderScope(
      overrides: [dioProvider.overrideWithValue(fakeDio(http))],
      child: MaterialApp.router(
        routerConfig: GoRouter(
          routes: [
            GoRoute(path: '/', builder: (_, _) => home),
            GoRoute(path: '/customers', builder: (_, _) => const Text('LIST')),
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
  await t.pumpAndSettle();
  return http;
}

void main() {
  Finder field(String label) => find.widgetWithText(TextFormField, label);
  Finder inWidget(Key k) => find.byKey(k);
  Future<void> save(WidgetTester t) async {
    await t.ensureVisible(find.text('Save'));
    await t.tap(find.text('Save'));
    await t.pumpAndSettle();
  }

  Future<void> toggle(WidgetTester t, String key) async {
    final f = find.byKey(ValueKey(key));
    await t.ensureVisible(f);
    await t.tap(f);
    await t.pumpAndSettle();
  }

  Map<String, Object?> sent(FakeHttp h, String key) =>
      (h.bodies[key] as Map).cast<String, Object?>();

  testWidgets('the contact fields load next to phone and e-mail', (t) async {
    await _pump(t, const CustomerScreen(id: 'c2'));
    expect(
      t.widget<TextFormField>(field('Website')).controller!.text,
      'www.example.com',
    );
    expect(
      t.widget<TextFormField>(field('Mobile')).controller!.text,
      '+32 470 00 00 00',
    );
    expect(
      t.widget<TextFormField>(field('Fax')).controller!.text,
      '+32 3 555 01 01',
    );
    expect(
      t.getTopLeft(field('Mobile')).dy,
      greaterThan(t.getTopLeft(field('Phone')).dy),
    );
  });

  testWidgets(
    'without a delivery address the switch is on and its fields hidden',
    (t) async {
      await _pump(t, const CustomerScreen(id: 'c2'));
      expect(
        t
            .widget<SwitchListTile>(find.byKey(const ValueKey('delivery-same')))
            .value,
        isTrue,
      );
      expect(find.byKey(const ValueKey('delivery-street')), findsNothing);
      expect(find.byKey(const ValueKey('blocked-reason')), findsNothing);
      expect(
        find.text(
          'No new quotations or orders. Existing documents stay available.',
        ),
        findsOneWidget,
      );
    },
  );

  testWidgets(
    'a stored delivery address and block load and an untouched save sends them back',
    (t) async {
      final h = await _pump(
        t,
        const CustomerScreen(id: 'c2'),
        customer: {
          ..._delivery,
          'blocked': true,
          'blocked_reason': 'Unpaid invoices',
        },
      );
      expect(
        t
            .widget<SwitchListTile>(find.byKey(const ValueKey('delivery-same')))
            .value,
        isFalse,
      );
      expect(
        t
            .widget<TextFormField>(inWidget(const ValueKey('delivery-street')))
            .controller!
            .text,
        'Industrielaan 5',
      );
      expect(
        t
            .widget<TextFormField>(inWidget(const ValueKey('blocked-reason')))
            .controller!
            .text,
        'Unpaid invoices',
      );
      expect(find.byKey(const ValueKey('blocked-chip')), findsOneWidget);

      await t.enterText(field('Name'), 'Other name');
      await save(t);
      final body = sent(h, 'PUT /api/v1/customers/c2');
      expect(body['delivery_street'], 'Industrielaan 5');
      expect(body['delivery_postal_code'], '9000');
      expect(body['delivery_city'], 'Gent');
      expect(body['delivery_country_code'], 'BE');
      expect(body['blocked'], true);
      expect(body['blocked_reason'], 'Unpaid invoices');
      expect(body['website'], 'www.example.com');
      expect(body['mobile'], '+32 470 00 00 00');
      expect(body['fax'], '+32 3 555 01 01');
    },
  );

  testWidgets('same as the main address clears the delivery fields on save', (
    t,
  ) async {
    final h = await _pump(
      t,
      const CustomerScreen(id: 'c2'),
      customer: {..._delivery},
    );
    await toggle(t, 'delivery-same');
    expect(find.byKey(const ValueKey('delivery-street')), findsNothing);
    await save(t);
    final body = sent(h, 'PUT /api/v1/customers/c2');
    expect(body['delivery_street'], '');
    expect(body['delivery_postal_code'], '');
    expect(body['delivery_city'], '');
    expect(body['delivery_country_code'], '');
  });

  testWidgets(
    'turning the switch off offers the main country; a delivery line needs a country',
    (t) async {
      final h = await _pump(t, const CustomerScreen(id: 'c2'));
      await toggle(t, 'delivery-same');
      expect(
        t
            .widget<TextFormField>(inWidget(const ValueKey('delivery-country')))
            .controller!
            .text,
        'BE',
      );
      await t.enterText(inWidget(const ValueKey('delivery-country')), '');
      await t.enterText(inWidget(const ValueKey('delivery-city')), 'Gent');
      await save(t);
      expect(
        find.text(
          'A delivery country is required when a delivery address is given.',
        ),
        findsOneWidget,
      );
      expect(h.requests, isNot(contains('PUT /api/v1/customers/c2')));

      await t.enterText(inWidget(const ValueKey('delivery-country')), 'bel');
      await save(t);
      expect(find.text('2 letters'), findsWidgets);
      expect(h.requests, isNot(contains('PUT /api/v1/customers/c2')));

      await t.enterText(inWidget(const ValueKey('delivery-country')), '12');
      await save(t);
      expect(find.text('2 letters'), findsWidgets);
      expect(h.requests, isNot(contains('PUT /api/v1/customers/c2')));

      await t.enterText(inWidget(const ValueKey('delivery-country')), 'nl');
      await save(t);
      final body = sent(h, 'PUT /api/v1/customers/c2');
      expect(body['delivery_city'], 'Gent');
      expect(body['delivery_country_code'], 'NL');
    },
  );

  testWidgets('blocking asks for a reason, unblocking clears it', (t) async {
    final h = await _pump(
      t,
      const CustomerScreen(id: 'c2'),
      customer: {'blocked': true, 'blocked_reason': 'Credit hold'},
    );
    await toggle(t, 'blocked');
    expect(find.byKey(const ValueKey('blocked-reason')), findsNothing);
    await save(t);
    final body = sent(h, 'PUT /api/v1/customers/c2');
    expect(body['blocked'], false);
    expect(body['blocked_reason'], '');
  });

  testWidgets('lengths are checked like the server', (t) async {
    final h = await _pump(t, const CustomerScreen(id: 'c2'));
    await t.enterText(field('Website'), 'w' * 201);
    await save(t);
    expect(find.text('At most 200 characters'), findsOneWidget);
    expect(h.requests, isNot(contains('PUT /api/v1/customers/c2')));
    final value = '${'w' * 199}🌍';
    await t.enterText(field('Website'), value);
    await save(t);
    expect(sent(h, 'PUT /api/v1/customers/c2')['website'], value);
  });

  testWidgets('a new customer is created with the new fields empty', (t) async {
    final h = await _pump(
      t,
      Builder(
        builder: (c) => Scaffold(
          body: Center(
            child: TextButton(
              onPressed: () => showCustomerForm(c),
              child: const Text('open'),
            ),
          ),
        ),
      ),
    );
    await t.tap(find.text('open'));
    await t.pumpAndSettle();
    await t.enterText(field('Code'), 'C9');
    await t.enterText(field('Name'), 'Fresh');
    await t.ensureVisible(find.byKey(const ValueKey('zone-0')));
    await t.tap(find.byKey(const ValueKey('zone-0')));
    await t.pumpAndSettle();
    await t.tap(find.text('Z1 – Zone').last);
    await t.pumpAndSettle();
    await t.tap(find.text('Save'));
    await t.pumpAndSettle();
    final body = sent(h, 'POST /api/v1/customers');
    expect(body['delivery_street'], '');
    expect(body['delivery_country_code'], '');
    expect(body['blocked'], false);
    expect(body['blocked_reason'], '');
    expect(body['website'], '');
  });

  testWidgets('the list marks a blocked customer and filters on it', (t) async {
    final h = await _pump(
      t,
      const Scaffold(body: CustomersPage()),
      customer: {'blocked': true, 'blocked_reason': 'Credit hold'},
    );
    expect(find.byKey(const ValueKey('blocked-chip')), findsWidgets);
    expect(find.byTooltip('Credit hold'), findsWidgets);
    expect(h.requests, contains('GET /api/v1/customers'));
  });
}
