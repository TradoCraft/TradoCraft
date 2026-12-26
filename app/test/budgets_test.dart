import 'dart:async';

import 'package:decimal/decimal.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';
import 'package:tradocraft_app/app/api.dart';
import 'package:tradocraft_app/features/accounting/account_ledger_page.dart';
import 'package:tradocraft_app/features/accounting/accounting_page.dart';
import 'package:tradocraft_app/features/accounting/budget_line_form.dart';
import 'package:tradocraft_app/features/accounting/budget_screen.dart';
import 'package:tradocraft_app/l10n/app_localizations.dart';

import 'fake_http.dart';

const _all = ['accounting.read', 'accounting.write', 'accounting.admin'];

final _periods = [
  for (final (n, end) in [(1, '01-31'), (2, '02-28'), (3, '03-31')])
    {
      'id': 'p$n',
      'fiscal_year_id': 'y1',
      'number': n,
      'start_date': '2027-0$n-01',
      'end_date': '2027-$end',
      'status': 'open',
    },
];

Map<String, Object?> _budget({String status = 'draft', int version = 1}) => {
  'id': 'b1',
  'fiscal_year_id': 'y1',
  'fiscal_year_name': '2027',
  'name': 'First',
  'notes': '',
  'status': status,
  'approved_at': null,
  'income': '0',
  'expense': '100.00',
  'version': version,
  'updated_at': '2027-01-01T00:00:00Z',
};

final _line = {
  'id': 'l1',
  'account_id': 'a2',
  'account_code': '600000',
  'account_name': 'Purchases',
  'account_kind': 'expense',
  'analytics': [
    {
      'dimension_id': 'd1',
      'dimension_name': 'Cost centre',
      'analytic_account_id': 'c1',
      'code': 'C1',
      'name': 'Workshop',
    },
  ],
  'notes': '',
  'amounts': ['33.33', '33.34', '33.33'],
  'total': '100.00',
  'version': 4,
};

Map<String, Object?> _account(String id, String code, String kind) => {
  'id': id,
  'code': code,
  'name': id == 'a2' ? 'Purchases' : 'Bank',
  'name_translations': <String, String>{},
  'kind': kind,
  'subkind': '',
  'reconcilable': false,
  'active': true,
  'parent_id': null,
  'used': false,
  'version': 1,
  'updated_at': '2027-04-01T00:00:00Z',
};

Map<String, Object? Function(Object?)> _routes({
  List<String> perms = _all,
  Map<String, Object?> Function()? budget,
}) => {
  'GET /api/v1/me': (_) => meJson(perms),
  'GET /api/v1/accounting/journals': (_) => <Object>[],
  'GET /api/v1/accounting/entries': (_) => {'total': 0, 'items': <Object>[]},
  'GET /api/v1/accounting/accounts': (_) => [
    _account('a1', '550000', 'asset'),
    _account('a2', '600000', 'expense'),
  ],
  'GET /api/v1/accounting/fiscal-years': (_) => [
    {
      'id': 'y1',
      'name': '2027',
      'start_date': '2027-01-01',
      'end_date': '2027-03-31',
      'periods': _periods,
    },
  ],
  'GET /api/v1/accounting/report-layouts': (_) => <Object>[],
  'GET /api/v1/accounting/analytic-dimensions': (_) => [
    {'id': 'd1', 'code': 'cost_centre', 'name': 'Cost centre', 'active': true},
  ],
  'GET /api/v1/accounting/analytic-accounts': (_) => [
    {
      'id': 'c1',
      'dimension_id': 'd1',
      'dimension_code': 'cost_centre',
      'code': 'C1',
      'name': 'Workshop',
      'active': true,
    },
  ],
  'GET /api/v1/accounting/budgets': (_) => [(budget ?? _budget)()],
  'GET /api/v1/accounting/budgets/b1': (_) => {
    'budget': (budget ?? _budget)(),
    'periods': _periods,
    'lines': [_line],
  },
};

Future<void> _app(
  WidgetTester tester,
  FakeHttp http, {
  required String initial,
}) async {
  tester.view.physicalSize = const Size(1600, 1600);
  tester.view.devicePixelRatio = 1;
  addTearDown(tester.view.reset);
  final router = GoRouter(
    initialLocation: initial,
    routes: [
      GoRoute(
        path: '/accounting',
        builder: (_, _) => const Scaffold(body: AccountingPage()),
      ),
      GoRoute(
        path: '/accounting/budgets/:id',
        builder: (_, s) => BudgetScreen(id: s.pathParameters['id']!),
      ),
      GoRoute(
        path: '/accounting/accounts/:id/ledger',
        builder: (_, s) => AccountLedgerPage(
          accountId: s.pathParameters['id']!,
          analytic: s.uri.queryParameters['analytic'],
          withoutDimension: s.uri.queryParameters['without'],
          withoutClosing: s.uri.queryParameters['closing'] == '0',
        ),
      ),
    ],
  );
  await tester.pumpWidget(
    ProviderScope(
      overrides: [dioProvider.overrideWithValue(fakeDio(http))],
      child: MaterialApp.router(
        routerConfig: router,
        locale: const Locale('en'),
        localizationsDelegates: AppLocalizations.localizationsDelegates,
        supportedLocales: AppLocalizations.supportedLocales,
      ),
    ),
  );
  await tester.pumpAndSettle();
}

Finder _key(String key) => find.byKey(ValueKey(key));

void main() {
  test('a year amount is spread to the cent', () {
    Decimal d(String s) => Decimal.parse(s);
    expect(spreadYear(d('1200'), 12), List.filled(12, d('100')));
    // As the server divides it.
    expect(spreadYear(d('100'), 3), [d('33.33'), d('33.34'), d('33.33')]);
    expect(spreadYear(d('0.05'), 2), [d('0.02'), d('0.03')]);
    for (final amount in [d('100'), d('-1000.01'), d('0.05')]) {
      final parts = spreadYear(amount, 7);
      expect(parts.reduce((a, b) => a + b), amount);
      expect(parts.length, 7);
    }
  });

  testWidgets('a budget is copied from another one', (tester) async {
    final http = FakeHttp({
      ..._routes(),
      'POST /api/v1/accounting/budgets': (_) => {
        'budget': _budget(),
        'periods': _periods,
        'lines': [_line],
      },
    });
    await _app(tester, http, initial: '/accounting');
    await tester.tap(find.text('Budgets'));
    await tester.pumpAndSettle();
    expect(find.text('First'), findsOneWidget);
    await tester.tap(find.text('New budget'));
    await tester.pumpAndSettle();
    await tester.enterText(_key('acc-budget-name'), 'Revised');
    expect(_key('acc-budget-percentage'), findsNothing);
    await tester.tap(_key('acc-budget-copy-from'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('2027 · First').last);
    await tester.pumpAndSettle();
    await tester.enterText(_key('acc-budget-percentage'), '2,5');
    await tester.pump();
    await tester.tap(_key('acc-budget-save'));
    await tester.pumpAndSettle();
    final sent = http.bodies['POST /api/v1/accounting/budgets']! as Map;
    expect(sent['fiscal_year_id'], 'y1');
    expect(sent['name'], 'Revised');
    expect(sent['copy_from_id'], 'b1');
    expect(sent['percentage'], '2.5');
    expect(find.byType(BudgetScreen), findsOneWidget);
  });

  testWidgets('a line is added by the year or per period', (tester) async {
    final http = FakeHttp({
      ..._routes(),
      'POST /api/v1/accounting/budgets/b1/lines': (_) => _line,
      'PUT /api/v1/accounting/budgets/b1/lines/l1': (_) => _line,
    });
    await _app(tester, http, initial: '/accounting/budgets/b1');
    await tester.tap(_key('acc-budget-add-line'));
    await tester.pumpAndSettle();
    FilledButton save() => tester.widget(_key('acc-budget-line-save'));
    expect(save().onPressed, isNull);
    // Only income and expense accounts can be chosen.
    final account = find.descendant(
      of: _key('acc-budget-account'),
      matching: find.byType(TextField),
    );
    await tester.enterText(account, '5500');
    await tester.pumpAndSettle();
    expect(find.text('550000  Bank'), findsNothing);
    await tester.enterText(account, '6000');
    await tester.pumpAndSettle();
    await tester.tap(find.text('600000  Purchases').last);
    await tester.pumpAndSettle();
    await tester.enterText(_key('acc-budget-year-amount'), '100');
    await tester.pump();
    await tester.tap(find.text('Per period'));
    await tester.pumpAndSettle();
    expect(find.text('Total: 100'), findsOneWidget);
    await tester.tap(find.text('Per year'));
    await tester.pumpAndSettle();
    await tester.tap(_key('acc-budget-line-save'));
    await tester.pumpAndSettle();
    final sent =
        http.bodies['POST /api/v1/accounting/budgets/b1/lines']! as Map;
    expect(sent['account_id'], 'a2');
    expect(sent['year_amount'], '100');
    expect(sent['amounts'], isNull);

    // An existing line opens per period, with its version.
    await tester.tap(find.text('600000  Purchases'));
    await tester.pumpAndSettle();
    await tester.enterText(_key('acc-budget-amount-1'), '50');
    await tester.enterText(_key('acc-budget-amount-2'), '');
    await tester.pump();
    await tester.tap(_key('acc-budget-line-save'));
    await tester.pumpAndSettle();
    final changed =
        http.bodies['PUT /api/v1/accounting/budgets/b1/lines/l1']! as Map;
    expect(changed['amounts'], ['50', '0', '33.33']);
    expect(changed['analytics'], ['c1']);
    expect(changed['version'], 4);
  });

  testWidgets('an approved budget can only be copied or reopened', (
    tester,
  ) async {
    var budget = _budget(version: 3);
    final http = FakeHttp({
      ..._routes(budget: () => budget),
      'POST /api/v1/accounting/budgets/b1/approve': (_) =>
          budget = _budget(status: 'approved', version: 4),
    });
    await _app(tester, http, initial: '/accounting/budgets/b1');
    await tester.tap(_key('acc-budget-approve'));
    await tester.pumpAndSettle();
    await tester.tap(_key('acc-budget-ask-yes'));
    await tester.pumpAndSettle();
    final sent =
        http.bodies['POST /api/v1/accounting/budgets/b1/approve']! as Map;
    expect(sent['version'], 3);
    expect(find.text('Approved'), findsOneWidget);
    for (final gone in ['add-line', 'approve', 'edit', 'delete']) {
      expect(_key('acc-budget-$gone'), findsNothing);
    }
    expect(_key('acc-budget-copy'), findsOneWidget);
    expect(_key('acc-budget-to-draft'), findsOneWidget);
    await tester.tap(find.text('600000  Purchases'));
    await tester.pumpAndSettle();
    expect(find.byType(BudgetLineForm), findsNothing);
  });

  testWidgets('a changed draft is not approved with its old version', (
    tester,
  ) async {
    var version = 1;
    Completer<void>? held;
    final routes = _routes(budget: () => _budget(version: version));
    final read = routes['GET /api/v1/accounting/budgets/b1']!;
    final http = FakeHttp({
      ...routes,
      'GET /api/v1/accounting/budgets/b1': (b) async {
        await held?.future;
        return read(b);
      },
      'PUT /api/v1/accounting/budgets/b1': (_) {
        version = 2;
        held = Completer();
        return _budget(version: 2);
      },
      'POST /api/v1/accounting/budgets/b1/approve': (_) =>
          _budget(status: 'approved', version: 3),
    });
    await _app(tester, http, initial: '/accounting/budgets/b1');
    final approve = find.byKey(const ValueKey('acc-budget-approve'));
    bool enabled() => tester.widget<OutlinedButton>(approve).enabled;
    expect(enabled(), isTrue);
    await tester.tap(find.byKey(const ValueKey('acc-budget-edit')));
    await tester.pumpAndSettle();
    await tester.tap(find.byKey(const ValueKey('acc-budget-save')));
    await tester.pumpAndSettle();
    // The new version is still on its way.
    expect(enabled(), isFalse);
    held!.complete();
    await tester.pumpAndSettle();
    expect(enabled(), isTrue);
    await tester.tap(approve);
    await tester.pumpAndSettle();
    await tester.tap(find.byKey(const ValueKey('acc-budget-ask-yes')));
    await tester.pumpAndSettle();
    expect(http.bodies['POST /api/v1/accounting/budgets/b1/approve'], {
      'version': 2,
    });
  });

  testWidgets('without the right to write a draft only shows', (tester) async {
    await _app(
      tester,
      FakeHttp(_routes(perms: ['accounting.read'])),
      initial: '/accounting/budgets/b1',
    );
    expect(_key('acc-budget-lines'), findsOneWidget);
    for (final gone in ['add-line', 'approve', 'copy', 'edit', 'delete']) {
      expect(_key('acc-budget-$gone'), findsNothing);
    }
  });

  testWidgets('budget against actual opens the entries of one value', (
    tester,
  ) async {
    Map<String, Object?> amounts(String b, String a, String d, String? p) => {
      'budget': b,
      'actual': a,
      'difference': d,
      'percentage': p,
    };
    final totals = {
      'income': amounts('0', '0', '0', null),
      'expense': amounts('100.00', '80.00', '-20.00', '80'),
      'result': amounts('-100.00', '-80.00', '20.00', null),
    };
    Map<String, Object?> group(String? id, String? name) => {
      'analytic_account_id': id,
      'analytic_name': name,
      'totals': totals,
      'lines': [
        {
          'account_id': 'a2',
          'code': '600000',
          'name': 'Purchases',
          'kind': 'expense',
          'amounts': totals['expense'],
        },
      ],
    };
    final http = FakeHttp({
      ..._routes(),
      'GET /api/v1/accounting/reports/statement': (_) => {
        'kind': 'profit_loss',
        'fiscal_year_id': 'y1',
        'layout_name': '',
        'language': 'en',
        'currency': 'EUR',
        'columns': [
          {
            'from_date': '2027-01-01',
            'to_date': '2027-03-31',
            'column_type': 'period',
          },
        ],
        'lines': <Object>[],
        'unassigned': <Object>[],
        'result': ['0'],
      },
      'GET /api/v1/accounting/budget-report': (_) => {
        'budget_id': 'b1',
        'budget_name': 'First',
        'budget_status': 'approved',
        'fiscal_year_id': 'y1',
        'from_date': '2027-01-01',
        'to_date': '2027-03-31',
        'currency': 'EUR',
        'dimension_id': 'd1',
        'dimension_name': 'Cost centre',
        'groups': [group('c1', 'C1 Workshop'), group(null, null)],
        'totals': totals,
      },
      'GET /api/v1/accounting/accounts/a2/ledger': (_) => {
        'account_id': 'a2',
        'code': '600000',
        'name': 'Purchases',
        'opening': '0',
        'closing': '80.00',
        'truncated': false,
        'lines': <Object>[],
      },
    });
    await _app(tester, http, initial: '/accounting');
    await tester.tap(find.text('Financial reports'));
    await tester.pumpAndSettle();
    await tester.tap(_key('acc-report-budget'));
    await tester.pumpAndSettle();
    expect(find.text('First (Approved)'), findsOneWidget);
    expect(find.text('Without value'), findsOneWidget);
    expect(find.text('80 %'), findsWidgets);
    await tester.tap(find.text('600000  Purchases').first);
    await tester.pumpAndSettle();
    expect(http.queries.last['analytic_account_id'], 'c1');
    expect(http.queries.last['without_closing'], true);
    await tester.tap(
      find.descendant(
        of: _key('acc-ledger-analytic'),
        matching: find.byType(Icon),
      ),
    );
    await tester.pumpAndSettle();
    expect(http.queries.last.containsKey('analytic_account_id'), isFalse);
    await tester.pageBack();
    await tester.pumpAndSettle();
    await tester.tap(find.text('600000  Purchases').last);
    await tester.pumpAndSettle();
    expect(http.queries.last['without_dimension_id'], 'd1');
  });

  testWidgets('the budget with orders shows what is left per value', (
    tester,
  ) async {
    Map<String, Object?> row(String id, String available) => {
      'analytic_account_id': id,
      'name': id.toUpperCase(),
      'budget': '100.00',
      'actual': '10.00',
      'received': '20.00',
      'open': '95.00',
      'available': available,
    };
    const uri = 'GET /api/v1/purchase-orders/budget-report';
    final http = FakeHttp({
      ..._routes(perms: [..._all, 'purchasing.read']),
      uri: (_) => {
        'budget_id': 'b1',
        'budget_name': 'First',
        'budget_status': 'approved',
        'fiscal_year_id': 'y1',
        'from_date': '2027-01-01',
        'to_date': '2027-03-31',
        'currency': 'EUR',
        'dimension_id': 'd1',
        'dimension_name': 'Cost centre',
        'rows': [row('c1', '-25.00'), row('c2', '70.00')],
      },
    });
    await _app(tester, http, initial: '/accounting');
    await tester.tap(find.text('Financial reports'));
    await tester.pumpAndSettle();
    await tester.tap(_key('acc-report-order_budget'));
    await tester.pumpAndSettle();
    // There is no project dimension here, so it opens with the first one.
    expect(http.queries[http.requests.lastIndexOf(uri)]['dimension_id'], 'd1');
    expect(find.text('First (Approved)'), findsOneWidget);
    expect(find.text('-25'), findsOneWidget);
    expect(tester.widget<Text>(find.text('-25')).style?.color, isNotNull);
    expect(tester.widget<Text>(find.text('70')).style?.color, isNull);
    // A whole year, only on the screen.
    expect(_key('acc-report-from-null'), findsNothing);
    expect(_key('acc-report-file-pdf'), findsNothing);
  });

  testWidgets('the budget with orders needs the right to purchasing', (
    tester,
  ) async {
    await _app(tester, FakeHttp(_routes()), initial: '/accounting');
    await tester.tap(find.text('Financial reports'));
    await tester.pumpAndSettle();
    expect(_key('acc-report-budget'), findsOneWidget);
    expect(_key('acc-report-order_budget'), findsNothing);
  });

  testWidgets('cost centres and projects are added, renamed and switched off', (
    tester,
  ) async {
    const accounts = '/api/v1/accounting/analytic-accounts';
    final routes = _routes();
    final http = FakeHttp({
      ...routes,
      'GET /api/v1/accounting/analytic-dimensions': (_) => [
        {'id': 'd1', 'code': 'cost_centre', 'name': 'Centre', 'active': true},
        {'id': 'd2', 'code': 'project', 'name': 'Project', 'active': true},
      ],
      'POST $accounts': (b) => {
        ...b! as Map<String, Object?>,
        'id': 'p1',
        'dimension_code': 'project',
      },
      'PUT $accounts/c1': (b) => {
        ...b! as Map<String, Object?>,
        'id': 'c1',
        'dimension_code': 'cost_centre',
      },
    });
    await _app(tester, http, initial: '/accounting');
    await tester.tap(find.text('Cost centres'));
    await tester.pumpAndSettle();
    expect(find.text('Workshop'), findsOneWidget);

    await tester.tap(find.text('New cost centre or project'));
    await tester.pumpAndSettle();
    FilledButton save() => tester.widget(_key('acc-analytic-save'));
    await tester.enterText(_key('acc-analytic-code'), 'P1');
    await tester.enterText(_key('acc-analytic-name'), 'Hall');
    await tester.pump();
    // It has to be of a type.
    expect(save().onPressed, isNull);
    await tester.tap(_key('acc-analytic-dimension'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Project').last);
    await tester.pumpAndSettle();
    await tester.tap(_key('acc-analytic-save'));
    await tester.pumpAndSettle();
    expect(http.bodies['POST $accounts'], {
      'dimension_id': 'd2',
      'code': 'P1',
      'name': 'Hall',
      'active': true,
    });

    await tester.tap(find.text('Workshop'));
    await tester.pumpAndSettle();
    await tester.enterText(_key('acc-analytic-name'), 'Old workshop');
    await tester.tap(_key('acc-analytic-active'));
    await tester.pump();
    await tester.tap(_key('acc-analytic-save'));
    await tester.pumpAndSettle();
    expect(http.bodies['PUT $accounts/c1'], {
      'dimension_id': 'd1',
      'code': 'C1',
      'name': 'Old workshop',
      'active': false,
    });
  });

  testWidgets('cost centres are read-only without accounting.admin', (
    tester,
  ) async {
    final http = FakeHttp(_routes(perms: ['accounting.read']));
    await _app(tester, http, initial: '/accounting');
    await tester.tap(find.text('Cost centres'));
    await tester.pumpAndSettle();
    expect(find.text('New cost centre or project'), findsNothing);
    await tester.tap(find.text('Workshop'));
    await tester.pumpAndSettle();
    expect(_key('acc-analytic-save'), findsNothing);
    expect(
      tester.widget<TextField>(_key('acc-analytic-name')).enabled,
      isFalse,
    );
  });
}
