import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';
import 'package:tradocraft_app/app/api.dart';
import 'package:tradocraft_app/app/workspace.dart';
import 'package:tradocraft_app/features/products/product_form.dart';
import 'package:tradocraft_app/features/contacts/contact_form.dart';
import 'package:tradocraft_app/features/customers/customer_form.dart';
import 'package:tradocraft_app/features/customers/customer_screen.dart';
import 'package:tradocraft_app/features/products/product_screen.dart';
import 'package:tradocraft_app/features/purchasing/supplier_screen.dart';
import 'package:tradocraft_app/l10n/app_localizations.dart';

import 'fake_http.dart';

/// Additional fields (ADR 0118) on the screens of the four entities: shown for an existing
/// record when the company defines fields for it, and not shown otherwise.

Map<String, Object?> _def(String entity) => {
  'id': 'd1',
  'entity': entity,
  'key': 'service_region',
  'labels': {'en': 'Service region'},
  'kind': 'text',
  'options': [],
  'sort_order': 0,
  'active': true,
};

Map<String, Object?> _values(String entity, String id) => {
  'entity': entity,
  'record_id': id,
  'values': {'service_region': 'North'},
  'version': 1,
};

Future<void> _pump(WidgetTester tester, FakeHttp http, Widget home) async {
  tester.view.physicalSize = const Size(1400, 2400);
  tester.view.devicePixelRatio = 1;
  addTearDown(tester.view.reset);
  await tester.pumpWidget(
    ProviderScope(
      overrides: [dioProvider.overrideWithValue(fakeDio(http))],
      child: MaterialApp.router(
        routerConfig: GoRouter(
          routes: [
            GoRoute(
              path: '/',
              builder: (_, _) => Scaffold(body: home),
            ),
            GoRoute(path: '/customers', builder: (_, _) => const Text('LIST')),
            GoRoute(
              path: '/jobs/equipment/:id',
              builder: (_, _) => const Text('EQUIPMENT'),
            ),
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
}

void main() {
  testWidgets('an existing customer shows its additional fields', (
    tester,
  ) async {
    final h = FakeHttp({
      'GET /api/v1/me': (_) => meJson(['customers.read', 'customers.write']),
      'GET /api/v1/customers/c2': (_) => customerJson(),
      'GET /api/v1/customers/c2/counts': (_) => {
        'contacts': 0,
        'closures': 0,
        'product_rebates': 0,
      },
      'GET /api/v1/price-zones': (_) => [],
      'GET /api/v1/custom-field-definitions': (_) => [_def('customer')],
      'GET /api/v1/custom-fields/customer/c2': (_) => _values('customer', 'c2'),
    });
    await _pump(tester, h, const CustomerScreen(id: 'c2'));
    expect(find.text('Additional fields'), findsOneWidget);
    expect(find.widgetWithText(TextField, 'North'), findsOneWidget);
    expect(h.queries.any((q) => q['entity'] == 'customer'), isTrue);
  });

  testWidgets('a customer of a company without fields shows no section', (
    tester,
  ) async {
    final h = FakeHttp({
      'GET /api/v1/me': (_) => meJson(['customers.read', 'customers.write']),
      'GET /api/v1/customers/c2': (_) => customerJson(),
      'GET /api/v1/customers/c2/counts': (_) => {
        'contacts': 0,
        'closures': 0,
        'product_rebates': 0,
      },
      'GET /api/v1/price-zones': (_) => [],
      'GET /api/v1/custom-field-definitions': (_) => [],
    });
    await _pump(tester, h, const CustomerScreen(id: 'c2'));
    expect(find.text('Additional fields'), findsNothing);
    expect(
      h.requests,
      isNot(contains('GET /api/v1/custom-fields/customer/c2')),
    );
  });

  testWidgets('an existing contact shows its additional fields', (
    tester,
  ) async {
    final h = FakeHttp({
      'GET /api/v1/me': (_) => meJson(['customers.read', 'contacts.write']),
      'GET /api/v1/custom-field-definitions': (_) => [_def('contact')],
      'GET /api/v1/custom-fields/contact/p1': (_) => _values('contact', 'p1'),
    });
    final customer = Customer.fromJson(customerJson());
    await _pump(
      tester,
      h,
      ContactForm(customer: customer, contact: Contact.fromJson(contactJson())),
    );
    expect(find.text('Additional fields'), findsOneWidget);
    expect(h.queries.any((q) => q['entity'] == 'contact'), isTrue);
  });

  testWidgets('a new contact has no additional fields yet', (tester) async {
    final customer = Customer.fromJson(customerJson());
    final fresh = FakeHttp({
      'GET /api/v1/me': (_) => meJson(['customers.read', 'contacts.write']),
      'GET /api/v1/custom-field-definitions': (_) => [_def('contact')],
    });
    await _pump(tester, fresh, ContactForm(customer: customer));
    expect(find.text('Additional fields'), findsNothing);
    expect(
      fresh.requests,
      isNot(contains('GET /api/v1/custom-field-definitions')),
    );
  });

  testWidgets('a supplier shows its additional fields', (tester) async {
    final h = FakeHttp({
      'GET /api/v1/me': (_) => meJson(['purchasing.read', 'purchasing.write']),
      'GET /api/v1/suppliers/s1': (_) => {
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
        'order_weekdays': [1],
        'created_at': '2027-01-01T00:00:00Z',
        'updated_at': '2027-01-01T00:00:00Z',
      },
      'GET /api/v1/suppliers/s1/products': (_) => [],
      'GET /api/v1/custom-field-definitions': (_) => [_def('supplier')],
      'GET /api/v1/custom-fields/supplier/s1': (_) => _values('supplier', 's1'),
    });
    await _pump(tester, h, const SupplierScreen(id: 's1'));
    expect(find.text('Additional fields'), findsOneWidget);
    expect(h.queries.any((q) => q['entity'] == 'supplier'), isTrue);
  });

  testWidgets('a product shows its additional fields', (tester) async {
    final h = FakeHttp({
      'GET /api/v1/me': (_) => meJson(['products.read', 'products.write']),
      'GET /api/v1/products/p1': (_) => {
        'id': 'p1',
        'code': 'PANEL-1',
        'name': 'Large panel',
        'description': '',
        'unit': 'pcs',
        'product_type': 'purchased',
        'tracking': 'none',
        ...pricingFlags('list'),
        'vat_rate': '21',
        'active': true,
      },
      'GET /api/v1/products/p1/prices': (_) => [],
      'GET /api/v1/custom-field-definitions': (_) => [_def('product')],
      'GET /api/v1/custom-fields/product/p1': (_) => _values('product', 'p1'),
    });
    await _pump(tester, h, const ProductScreen(id: 'p1'));
    expect(find.text('Additional fields'), findsOneWidget);
    expect(h.queries.any((q) => q['entity'] == 'product'), isTrue);
  });

  testWidgets(
    'the contact Save asks before it drops unsaved additional fields',
    (tester) async {
      final h = FakeHttp({
        'GET /api/v1/me': (_) => meJson(['customers.read', 'contacts.write']),
        'GET /api/v1/custom-field-definitions': (_) => [_def('contact')],
        'GET /api/v1/custom-fields/contact/p1': (_) => _values('contact', 'p1'),
        'PUT /api/v1/contacts/p1': (_) => contactJson(),
      });
      final customer = Customer.fromJson(customerJson());
      await _pump(
        tester,
        h,
        Builder(
          builder: (context) => TextButton(
            onPressed: () => showContactForm(
              context,
              customer: customer,
              contact: Contact.fromJson(contactJson()),
            ),
            child: const Text('Open'),
          ),
        ),
      );
      await tester.tap(find.text('Open'));
      await tester.pumpAndSettle();
      await tester.enterText(find.widgetWithText(TextField, 'North'), 'South');
      await tester.pumpAndSettle();
      await tester.tap(find.widgetWithText(FilledButton, 'Save'));
      await tester.pumpAndSettle();
      expect(find.text('Unsaved additional fields'), findsOneWidget);
      expect(h.requests, isNot(contains('PUT /api/v1/contacts/p1')));
      // Going back keeps the form and the draft.
      await tester.tap(find.byKey(const ValueKey('cf-leave-back')));
      await tester.pumpAndSettle();
      expect(find.widgetWithText(TextField, 'South'), findsOneWidget);
      expect(h.requests, isNot(contains('PUT /api/v1/contacts/p1')));
      // Discarding goes on with the contact's own save.
      await tester.tap(find.widgetWithText(FilledButton, 'Save').first);
      await tester.pumpAndSettle();
      await tester.tap(find.byKey(const ValueKey('cf-leave-discard')));
      await tester.pumpAndSettle();
      expect(h.requests, contains('PUT /api/v1/contacts/p1'));
      expect(
        h.requests,
        isNot(contains('PUT /api/v1/custom-fields/contact/p1')),
      );
    },
  );

  testWidgets(
    'a product asks before its form replaces unsaved additional fields',
    (tester) async {
      final h = FakeHttp({
        'GET /api/v1/me': (_) => meJson(['products.read', 'products.write']),
        'GET /api/v1/products/p1': (_) => {
          'id': 'p1',
          'code': 'PANEL-1',
          'name': 'Large panel',
          'description': '',
          'unit': 'pcs',
          'product_type': 'purchased',
          'tracking': 'none',
          ...pricingFlags('list'),
          'vat_rate': '21',
          'active': true,
        },
        'GET /api/v1/products/p1/prices': (_) => [],
        'GET /api/v1/custom-field-definitions': (_) => [_def('product')],
        'GET /api/v1/custom-fields/product/p1': (_) => _values('product', 'p1'),
      });
      await _pump(
        tester,
        h,
        TabScope(
          id: 1,
          active: true,
          dirty: ValueNotifier(false),
          setTitle: (_) {},
          child: const ProductScreen(id: 'p1'),
        ),
      );
      await tester.enterText(find.widgetWithText(TextField, 'North'), 'South');
      await tester.pumpAndSettle();
      await tester.tap(find.widgetWithText(OutlinedButton, 'Edit'));
      await tester.pumpAndSettle();
      expect(find.text('Unsaved additional fields'), findsOneWidget);
      await tester.tap(find.byKey(const ValueKey('cf-leave-back')));
      await tester.pumpAndSettle();
      expect(find.byType(ProductForm), findsNothing);
      expect(find.widgetWithText(TextField, 'South'), findsOneWidget);
      await tester.tap(find.widgetWithText(OutlinedButton, 'Edit'));
      await tester.pumpAndSettle();
      await tester.tap(find.byKey(const ValueKey('cf-leave-discard')));
      await tester.pumpAndSettle();
      expect(find.byType(ProductForm), findsOneWidget);
    },
  );

  testWidgets(
    'the customer Save asks before it drops unsaved additional fields',
    (tester) async {
      final h = FakeHttp({
        'GET /api/v1/me': (_) => meJson(['customers.read', 'customers.write']),
        'GET /api/v1/customers/c2': (_) => customerJson(),
        'GET /api/v1/customers/c2/counts': (_) => {
          'contacts': 0,
          'closures': 0,
          'product_rebates': 0,
        },
        'GET /api/v1/price-zones': (_) => [],
        'GET /api/v1/custom-field-definitions': (_) => [_def('customer')],
        'GET /api/v1/custom-fields/customer/c2': (_) =>
            _values('customer', 'c2'),
        'PUT /api/v1/customers/c2': (_) => customerJson(),
      });
      await _pump(tester, h, const CustomerScreen(id: 'c2'));
      await tester.enterText(find.widgetWithText(TextField, 'North'), 'South');
      await tester.pumpAndSettle();
      await tester.tap(find.widgetWithText(FilledButton, 'Save'));
      await tester.pumpAndSettle();
      expect(find.text('Unsaved additional fields'), findsOneWidget);
      await tester.tap(find.byKey(const ValueKey('cf-leave-back')));
      await tester.pumpAndSettle();
      expect(h.requests, isNot(contains('PUT /api/v1/customers/c2')));
      expect(find.widgetWithText(TextField, 'South'), findsOneWidget);
    },
  );

  testWidgets(
    'the Equipment button of the customer dialog asks before it drops unsaved additional fields',
    (tester) async {
      final h = FakeHttp({
        'GET /api/v1/me': (_) =>
            meJson(['customers.read', 'customers.write', 'field.read']),
        'GET /api/v1/customers/c2/counts': (_) => {
          'contacts': 0,
          'closures': 0,
          'product_rebates': 0,
        },
        'GET /api/v1/price-zones': (_) => [],
        'GET /api/v1/custom-field-definitions': (_) => [_def('customer')],
        'GET /api/v1/custom-fields/customer/c2': (_) =>
            _values('customer', 'c2'),
      });
      final customer = Customer.fromJson(customerJson());
      await _pump(
        tester,
        h,
        Builder(
          builder: (context) => TextButton(
            onPressed: () => showCustomerForm(context, customer: customer),
            child: const Text('Open'),
          ),
        ),
      );
      await tester.tap(find.text('Open'));
      await tester.pumpAndSettle();
      await tester.enterText(find.widgetWithText(TextField, 'North'), 'South');
      await tester.pumpAndSettle();
      final equipment = find.widgetWithText(TextButton, 'Customer equipment');
      await tester.ensureVisible(equipment);
      await tester.tap(equipment);
      await tester.pumpAndSettle();
      expect(find.text('Unsaved additional fields'), findsOneWidget);
      // Going back keeps the dialog and the draft.
      await tester.tap(find.byKey(const ValueKey('cf-leave-back')));
      await tester.pumpAndSettle();
      expect(find.text('EQUIPMENT'), findsNothing);
      expect(find.widgetWithText(TextField, 'South'), findsOneWidget);
      // Discarding closes the dialog and opens the equipment.
      await tester.tap(equipment);
      await tester.pumpAndSettle();
      await tester.tap(find.byKey(const ValueKey('cf-leave-discard')));
      await tester.pumpAndSettle();
      expect(find.text('EQUIPMENT'), findsOneWidget);
    },
  );
}
