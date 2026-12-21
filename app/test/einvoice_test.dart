import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';
import 'package:tradocraft_app/app/api.dart';
import 'package:tradocraft_app/features/finance/customer_billing_page.dart';
import 'package:tradocraft_app/features/finance/finance_page.dart';
import 'package:tradocraft_app/l10n/app_localizations.dart';

import 'fake_http.dart';

/// Electronic invoices: the problems on a draft and the way to fix them, and the settings.

Map<String, Object?> _document({String status = 'draft', String id = 'd1'}) => {
  'document': {
    'id': id,
    'customer_id': 'c2',
    'customer_name': 'Alpha',
    'number': status == 'posted' ? 'INV-2026-000001' : null,
    'kind': 'invoice',
    'status': status,
    'currency': 'EUR',
    'document_date': '2026-12-21',
    'reason': '',
    'is_legacy': false,
    'net_total': '100.00',
    'vat_total': '21.00',
    'gross_total': '121.00',
  },
  'lines': [
    {
      'id': 'l1',
      'product_code': 'P',
      'description': 'Part',
      'unit': 'box',
      'quantity': '1',
      'gross_total': '121.00',
    },
  ],
};

Map<String, Object?> _problem(String code, String fix, [String? value]) => {
  'code': code,
  'message': 'server text for $code',
  'line': null,
  'value': value,
  'fix': fix,
};

Map<String, Object?> _state({
  String scope = 'required',
  List<Map<String, Object?>> problems = const [],
  bool blocks = false,
}) => {
  'scope': scope,
  'blocks_posting': blocks,
  'recipient_id': '0208:0403170701',
  'problems': problems,
  'written_at': null,
};

Map<String, Object?> _settings([Map<String, Object?> extra = const {}]) => {
  'required_to_post': false,
  'peppol_id': '',
  'effective_peppol_id': '0208:0123456749',
  'zero_vat_category': null,
  'zero_vat_reason': '',
  'updated_at': null,
  ...extra,
};

Map<String, Object?> _unit(String code, String? unece) => {
  'code': code,
  'name': code,
  'category': 'unit',
  'factor': '1',
  'active': true,
  'unece_code': unece,
};

const _all = [
  'billing.read',
  'billing.write',
  'billing.post',
  'customers.read',
  'einvoicing.admin',
];

Future<FakeHttp> _pump(
  WidgetTester t,
  Widget home,
  Map<String, Object? Function(Object?)> routes, {
  List<String> permissions = _all,
}) async {
  t.view.physicalSize = const Size(1200, 1800);
  t.view.devicePixelRatio = 1;
  addTearDown(t.view.reset);
  final http = FakeHttp({
    'GET /api/v1/me': (_) => meJson(permissions),
    ...routes,
  });
  await t.pumpWidget(
    ProviderScope(
      overrides: [dioProvider.overrideWithValue(fakeDio(http))],
      child: MaterialApp.router(
        routerConfig: GoRouter(
          routes: [
            GoRoute(
              path: '/',
              builder: (_, _) => Scaffold(body: home),
            ),
            GoRoute(
              path: '/customers/:id',
              builder: (_, s) => Text('CUSTOMER ${s.pathParameters['id']}'),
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
  await t.pumpAndSettle();
  return http;
}

Widget get _opener => Consumer(
  builder: (context, ref, _) {
    ref.watch(meProvider);
    return TextButton(
      onPressed: () => showCustomerDocument(context, 'd1'),
      child: const Text('OPEN'),
    );
  },
);

bool _enabled(WidgetTester t, String label) =>
    t
        .widget<ButtonStyleButton>(
          find.ancestor(
            of: find.text(label),
            matching: find.bySubtype<ButtonStyleButton>(),
          ),
        )
        .onPressed !=
    null;

void main() {
  testWidgets('a draft lists its problems and cannot be posted until solved', (
    t,
  ) async {
    var solved = false;
    final http = await _pump(t, _opener, {
      'GET /api/v1/customer-invoices/d1': (_) => _document(),
      'GET /api/v1/customer-invoices/d1/einvoice': (_) => solved
          ? _state()
          : _state(
              blocks: true,
              problems: [
                _problem('unit_code_missing', 'unit', 'box'),
                _problem('buyer_vat_number_missing', 'customer'),
                _problem('something_new', 'document'),
              ],
            ),
      'POST /api/v1/customer-invoices/d1/refresh-parties': (_) {
        solved = true;
        return _document();
      },
    });
    await t.tap(find.text('OPEN'));
    await t.pumpAndSettle();
    expect(find.textContaining('"box" has no UN/ECE code'), findsOneWidget);
    expect(find.textContaining("customer's VAT number"), findsOneWidget);
    // A problem from a newer server is still shown.
    expect(
      find.textContaining('server text for something_new'),
      findsOneWidget,
    );
    expect(_enabled(t, 'Post document'), isFalse);

    await t.tap(find.byKey(const ValueKey('einvoice-refresh-parties')));
    await t.pumpAndSettle();
    expect(
      http.requests,
      contains('POST /api/v1/customer-invoices/d1/refresh-parties'),
    );
    expect(find.textContaining('0208:0403170701'), findsOneWidget);
    expect(_enabled(t, 'Post document'), isTrue);
    expect(find.byKey(const ValueKey('einvoice-xml')), findsNothing);
  });

  testWidgets('the customer opens from the problem', (t) async {
    await _pump(t, _opener, {
      'GET /api/v1/customer-invoices/d1': (_) => _document(),
      'GET /api/v1/customer-invoices/d1/einvoice': (_) =>
          _state(problems: [_problem('buyer_endpoint_missing', 'customer')]),
    });
    await t.tap(find.text('OPEN'));
    await t.pumpAndSettle();
    // Reported, but this company does not let it stop the posting.
    expect(_enabled(t, 'Post document'), isTrue);
    await t.tap(find.byKey(const ValueKey('einvoice-open-customer')));
    await t.pumpAndSettle();
    expect(find.text('CUSTOMER c2'), findsOneWidget);
  });

  testWidgets('only what the user may change is offered', (t) async {
    await _pump(
      t,
      _opener,
      permissions: ['billing.read'],
      {
        'GET /api/v1/customer-invoices/d1': (_) => _document(),
        'GET /api/v1/customer-invoices/d1/einvoice': (_) => _state(
          problems: [
            _problem('unit_code_missing', 'unit', 'box'),
            _problem('buyer_vat_number_missing', 'customer'),
          ],
        ),
      },
    );
    await t.tap(find.text('OPEN'));
    await t.pumpAndSettle();
    for (final key in ['open-customer', 'open-settings', 'refresh-parties']) {
      expect(find.byKey(ValueKey('einvoice-$key')), findsNothing);
    }
  });

  testWidgets('a posted invoice offers its XML', (t) async {
    await _pump(t, _opener, {
      'GET /api/v1/customer-invoices/d1': (_) => _document(status: 'posted'),
      'GET /api/v1/customer-invoices/d1/einvoice': (_) => _state(),
    });
    await t.tap(find.text('OPEN'));
    await t.pumpAndSettle();
    expect(find.byKey(const ValueKey('einvoice-xml')), findsOneWidget);
  });

  testWidgets('settings and unit codes are saved', (t) async {
    final http = await _pump(
      t,
      const FinancePage(),
      permissions: ['einvoicing.admin'],
      {
        'GET /api/v1/finance/einvoice-settings': (_) => _settings(),
        'GET /api/v1/finance/einvoice-settings/units': (_) => [
          _unit('pcs', 'H87'),
          _unit('box', null),
        ],
        'PUT /api/v1/finance/einvoice-settings': (body) =>
            _settings({...(body! as Map<String, Object?>)}),
        'PUT /api/v1/finance/einvoice-settings/units': (_) =>
            _unit('box', 'XBX'),
      },
    );
    expect(find.text('In use: 0208:0123456749'), findsOneWidget);
    await t.tap(find.byKey(const ValueKey('einvoice-required')));
    await t.tap(find.text('Not decided'));
    await t.pumpAndSettle();
    await t.tap(find.text('Exempt from VAT').last);
    await t.pumpAndSettle();
    await t.enterText(
      find.byKey(const ValueKey('einvoice-zero-reason')),
      'Article 44',
    );
    await t.tap(find.byKey(const ValueKey('einvoice-save')));
    await t.pumpAndSettle();
    expect(http.bodies['PUT /api/v1/finance/einvoice-settings'], {
      'required_to_post': true,
      'peppol_id': '',
      'zero_vat_category': 'E',
      'zero_vat_reason': 'Article 44',
    });

    expect(find.byKey(const ValueKey('einvoice-unit-save-box')), findsNothing);
    await t.enterText(find.byKey(const ValueKey('einvoice-unit-box')), 'xbx');
    await t.pumpAndSettle();
    await t.tap(find.byKey(const ValueKey('einvoice-unit-save-box')));
    await t.pumpAndSettle();
    expect(http.bodies['PUT /api/v1/finance/einvoice-settings/units'], {
      'code': 'box',
      'unece_code': 'xbx',
    });
    expect(find.byKey(const ValueKey('einvoice-unit-save-box')), findsNothing);
  });
}
