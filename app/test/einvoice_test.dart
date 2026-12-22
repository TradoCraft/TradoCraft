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
  bool connected = false,
  bool canSend = false,
  Map<String, Object?>? transmission,
  Map<String, Object?>? other,
}) => {
  'connected': connected,
  'can_send': canSend,
  'transmission': transmission,
  'history': [
    if (transmission != null)
      {
        'status': 'queued',
        'message': '',
        'user_name': 'Ann',
        'created_at': '2026-12-21T10:00:00Z',
      },
  ],
  'other_delivery': other,
  'scope': scope,
  'blocks_posting': blocks,
  'recipient_id': '0208:0403170701',
  'problems': problems,
  'written_at': null,
};

Map<String, Object?> _sent(
  String status, {
  String? code,
  String? error,
  String? next,
}) => {
  'id': 't1',
  'status': status,
  'provider_document_id': null,
  'attempts': 1,
  'next_try_at': next,
  'error_code': code,
  'last_error': error,
  'created_at': '2026-12-21T10:00:00Z',
  'updated_at': '2026-12-21T10:00:00Z',
};

Map<String, Object?> _connection([Map<String, Object?> extra = const {}]) => {
  'provider': 'recommand',
  'provider_company_id': '',
  'secret_ref': '',
  'test_account': false,
  'active': false,
  'auto_send': false,
  'checked_at': null,
  'last_ok_at': null,
  'last_error': null,
  'needs_test_account': false,
  ...extra,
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
    // It was posted before the account was kept, so there is nothing to warn about.
    expect(find.byKey(const ValueKey('billing-no-iban')), findsNothing);
  });

  for (final (status, reference, message) in [
    ('draft', null, 'No valid IBAN is set'),
    ('posted', '+++202/7000/00122+++', 'posted without an IBAN'),
  ]) {
    testWidgets('a $status invoice without an account says so', (t) async {
      await _pump(t, _opener, {
        'GET /api/v1/customer-invoices/d1': (_) => {
          ..._document(status: status),
          'payment_reference': reference,
        },
        'GET /api/v1/customer-invoices/d1/einvoice': (_) => _state(),
      });
      await t.tap(find.text('OPEN'));
      await t.pumpAndSettle();
      expect(find.textContaining(message), findsOneWidget);
    });
  }

  testWidgets('a posted invoice shows how to pay it', (t) async {
    await _pump(t, _opener, {
      'GET /api/v1/customer-invoices/d1': (_) => {
        ..._document(status: 'posted'),
        'payment_reference': '+++202/7000/00122+++',
        'payment_iban': 'BE68539007547034',
      },
      'GET /api/v1/customer-invoices/d1/einvoice': (_) => _state(),
    });
    await t.tap(find.text('OPEN'));
    await t.pumpAndSettle();
    expect(find.textContaining('+++202/7000/00122+++'), findsOneWidget);
    expect(find.textContaining('BE68539007547034'), findsOneWidget);
    expect(find.byKey(const ValueKey('billing-no-iban')), findsNothing);
  });

  testWidgets('settings and unit codes are saved', (t) async {
    final http = await _pump(
      t,
      const FinancePage(),
      permissions: ['einvoicing.admin'],
      {
        'GET /api/v1/finance/einvoice-settings': (_) => _settings(),
        'GET /api/v1/finance/einvoice-settings/connection': (_) =>
            _connection(),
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
    await t.enterText(
      find.byKey(const ValueKey('einvoice-iban')),
      'BE68 5390 0754 7034',
    );
    await t.tap(find.byKey(const ValueKey('einvoice-save')));
    await t.pumpAndSettle();
    expect(http.bodies['PUT /api/v1/finance/einvoice-settings'], {
      'required_to_post': true,
      'iban': 'BE68 5390 0754 7034',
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

  testWidgets('a posted invoice is sent and withdrawn', (t) async {
    const path = '/api/v1/customer-invoices/d1/einvoice';
    final http = await _pump(t, _opener, {
      'GET /api/v1/customer-invoices/d1': (_) => _document(status: 'posted'),
      'GET $path': (_) => _state(connected: true, canSend: true),
      'POST $path/send': (_) => _state(
        connected: true,
        transmission: _sent('queued', next: '2026-12-21T10:01:00Z'),
      ),
      'POST $path/resolve': (_) => _state(
        connected: true,
        canSend: true,
        transmission: _sent('failed', code: 'withdrawn'),
      ),
    });
    await t.tap(find.text('OPEN'));
    await t.pumpAndSettle();
    expect(find.text('Not sent'), findsOneWidget);
    await t.tap(find.byKey(const ValueKey('einvoice-send')));
    await t.pumpAndSettle();
    expect(http.bodies['POST $path/send'], {'recipient_id': '0208:0403170701'});
    expect(find.text('Waiting to be sent'), findsOneWidget);
    expect(find.byKey(const ValueKey('einvoice-send')), findsNothing);
    expect(find.byKey(const ValueKey('einvoice-record-other')), findsNothing);

    await t.tap(find.byKey(const ValueKey('einvoice-withdraw')));
    await t.pumpAndSettle();
    expect(http.bodies['POST $path/resolve'], {
      'outcome': 'not_sent',
      'transmission_id': 't1',
    });
    expect(find.text('Not sent, withdrawn'), findsOneWidget);
    expect(find.text('Send again'), findsOneWidget);
    await t.tap(find.text('History'));
    await t.pumpAndSettle();
    expect(find.textContaining('Ann'), findsOneWidget);
  });

  testWidgets('a changed address is shown before it is sent there', (t) async {
    const path = '/api/v1/customer-invoices/d1/einvoice';
    var address = '0208:0403170701';
    final http = await _pump(t, _opener, {
      'GET /api/v1/customer-invoices/d1': (_) => _document(status: 'posted'),
      'GET $path': (_) => {
        ..._state(connected: true, canSend: true),
        'recipient_id': address,
      },
      'POST $path/send': (_) => FakeStatus(409, {
        'error': 'conflict',
        'message': 'the Peppol address of the customer is now $address',
      }),
    });
    await t.tap(find.text('OPEN'));
    await t.pumpAndSettle();
    address = '0088:5412345000013';
    await t.tap(find.byKey(const ValueKey('einvoice-send')));
    await t.pumpAndSettle();
    expect(find.textContaining('is now 0088:5412345000013'), findsOneWidget);
    await t.tap(find.byKey(const ValueKey('einvoice-send')));
    await t.pumpAndSettle();
    expect(http.bodies['POST $path/send'], {'recipient_id': address});
  });

  testWidgets('a customer without Peppol gets it in another way', (t) async {
    const path = '/api/v1/customer-invoices/d1/einvoice';
    final http = await _pump(t, _opener, {
      'GET /api/v1/customer-invoices/d1': (_) => _document(status: 'posted'),
      'GET $path': (_) => _state(
        connected: true,
        canSend: true,
        transmission: _sent(
          'failed',
          code: 'recipient_not_found',
          error: 'Not registered.',
        ),
      ),
      'POST $path/record-delivery': (_) => _state(
        connected: true,
        transmission: _sent('failed', code: 'recipient_not_found'),
        other: {
          'method': 'post',
          'delivered_on': '2026-12-21',
          'note': 'Registered letter',
          'recorded_at': '2026-12-21T10:00:00Z',
        },
      ),
    });
    await t.tap(find.text('OPEN'));
    await t.pumpAndSettle();
    expect(find.text('Not registered.'), findsOneWidget);
    expect(find.textContaining('cannot receive this over Peppol'), findsOne);
    await t.tap(find.byKey(const ValueKey('einvoice-record-other')));
    await t.pumpAndSettle();
    await t.tap(find.text('By e-mail'));
    await t.pumpAndSettle();
    await t.tap(find.text('By post').last);
    await t.pumpAndSettle();
    await t.enterText(
      find.byKey(const ValueKey('einvoice-note')),
      'Registered letter',
    );
    await t.tap(find.byKey(const ValueKey('einvoice-other-save')));
    await t.pumpAndSettle();
    final body =
        http.bodies['POST $path/record-delivery']! as Map<String, Object?>;
    expect(body['method'], 'post');
    expect(body['delivered_on'], startsWith('20'));
    expect(find.textContaining('Registered letter'), findsOneWidget);
    expect(
      find.textContaining('cannot receive this over Peppol'),
      findsNothing,
    );
  });

  testWidgets('an unknown fate is for who may post', (t) async {
    for (final permissions in [
      _all,
      ['billing.read'],
    ]) {
      await _pump(t, _opener, permissions: permissions, {
        'GET /api/v1/customer-invoices/d1': (_) => _document(status: 'posted'),
        'GET /api/v1/customer-invoices/d1/einvoice': (_) =>
            _state(connected: true, transmission: _sent('unknown')),
      });
      await t.tap(find.text('OPEN'));
      await t.pumpAndSettle();
      expect(find.text('Not known whether it was sent'), findsOneWidget);
      final offered = permissions == _all ? findsOneWidget : findsNothing;
      for (final key in ['retry', 'arrived', 'not-arrived']) {
        expect(find.byKey(ValueKey('einvoice-$key')), offered);
      }
      await t.pumpWidget(const SizedBox());
    }
  });

  testWidgets('the list shows the status and filters on it', (t) async {
    final http = await _pump(t, const Scaffold(body: CustomerBillingPage()), {
      'GET /api/v1/customer-invoices': (_) => [
        {
          ..._document(status: 'posted')['document']! as Map<String, Object?>,
          'einvoice_status': 'rejected',
          'einvoice_attention': true,
        },
      ],
    });
    expect(
      find.textContaining('Electronic invoice: Did not arrive'),
      findsOneWidget,
    );
    expect(http.queries.last.containsKey('einvoice_attention'), isFalse);
    await t.tap(find.byKey(const ValueKey('einvoice-attention')));
    await t.pumpAndSettle();
    expect(http.queries.last['einvoice_attention'], true);
  });

  testWidgets('the connection is saved and reports its problem', (t) async {
    const path = '/api/v1/finance/einvoice-settings';
    final http = await _pump(
      t,
      const FinancePage(),
      permissions: ['einvoicing.admin'],
      {
        'GET $path': (_) => _settings(),
        'GET $path/units': (_) => <Object?>[],
        'GET $path/connection': (_) =>
            _connection({'needs_test_account': true}),
        'PUT $path/connection': (body) => _connection({
          ...(body! as Map<String, Object?>),
          'needs_test_account': true,
          'last_error': 'no such key',
        }),
      },
    );
    expect(find.textContaining('only sends to a test account'), findsOneWidget);
    await t.enterText(
      find.byKey(const ValueKey('einvoice-provider-company')),
      'c_1',
    );
    await t.enterText(
      find.byKey(const ValueKey('einvoice-secret-ref')),
      'PEPPOL_TEST',
    );
    await t.pumpAndSettle();
    expect(find.textContaining('EINVOICE_BIND_PEPPOL_TEST'), findsOneWidget);
    await t.tap(find.byKey(const ValueKey('einvoice-active')));
    await t.pumpAndSettle();
    await t.tap(find.byKey(const ValueKey('einvoice-connection-save')));
    await t.pumpAndSettle();
    expect(http.bodies['PUT $path/connection'], {
      'provider_company_id': 'c_1',
      'secret_ref': 'PEPPOL_TEST',
      'active': true,
      'auto_send': false,
      'test_account': true,
    });
    expect(find.text('no such key'), findsOneWidget);
  });

  testWidgets('stored XML stays available when a setting is gone', (t) async {
    await _pump(t, _opener, {
      'GET /api/v1/customer-invoices/d1': (_) => _document(status: 'posted'),
      'GET /api/v1/customer-invoices/d1/einvoice': (_) => {
        ..._state(
          connected: true,
          problems: [_problem('line_unit_invalid', 'units', 'box')],
        ),
        'written_at': '2026-12-21T10:00:00Z',
      },
    });
    await t.tap(find.text('OPEN'));
    await t.pumpAndSettle();
    expect(find.byKey(const ValueKey('einvoice-xml')), findsOneWidget);
  });
}
