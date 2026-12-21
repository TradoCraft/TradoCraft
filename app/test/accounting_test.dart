import 'package:material_ui/material_ui.dart';
import 'package:flutter/services.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:go_router/go_router.dart';
import 'package:tradocraft_app/app/api.dart';
import 'package:tradocraft_app/features/accounting/account_ledger_page.dart';
import 'package:tradocraft_app/features/accounting/accounting_page.dart';
import 'package:tradocraft_app/features/accounting/entry_screen.dart';
import 'package:tradocraft_app/l10n/app_localizations.dart';

import 'fake_http.dart';

Map<String, Object?> _account(
  String id,
  String code,
  String name, {
  String kind = 'asset',
}) => {
  'id': id,
  'code': code,
  'name': name,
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

final _accounts = [
  _account('a1', '550000', 'Bank'),
  _account('a2', '600000', 'Purchases', kind: 'expense'),
];

final _journals = [
  {
    'id': 'j1',
    'code': 'GEN',
    'name': 'General',
    'kind': 'general',
    'active': true,
    'default_account_id': null,
    'version': 1,
  },
];

Map<String, Object?> _entry({
  String status = 'draft',
  String? number,
  int version = 1,
}) => {
  'id': 'e1',
  'journal_id': 'j1',
  'journal_code': 'GEN',
  'entry_date': '2027-04-02',
  'number': number,
  'reference': 'R1',
  'memo': 'Office chairs',
  'purpose': '',
  'status': status,
  'period_id': null,
  'source_type': null,
  'source_id': null,
  'reversed_of': null,
  'reversed_by': null,
  'total_debit': '100.00',
  'total_credit': '100.00',
  'created_by': 'u1',
  'created_at': '2027-04-02T00:00:00Z',
  'posted_by': null,
  'posted_at': null,
  'updated_at': '2027-04-02T00:00:00Z',
  'version': version,
  'lines': [
    _entryLine(1, 'a2', '600000', 'Purchases', debit: '100.00'),
    _entryLine(2, 'a1', '550000', 'Bank', credit: '100.00'),
  ],
};

Map<String, Object?> _entryLine(
  int n,
  String accountId,
  String code,
  String name, {
  String debit = '0',
  String credit = '0',
}) => {
  'id': 'l$n',
  'line_no': n,
  'account_id': accountId,
  'account_code': code,
  'account_name': name,
  'label': '',
  'debit': debit,
  'credit': credit,
  'currency': null,
  'amount_currency': null,
  'rate': null,
  'partner_type': null,
  'partner_id': null,
  'tax_code': null,
  'tax_tags': <String>[],
  'due_date': null,
  'analytics': <Object>[],
};

const _all = [
  'accounting.read',
  'accounting.write',
  'accounting.post',
  'accounting.admin',
];

Future<void> _app(
  WidgetTester tester,
  FakeHttp http, {
  required String initial,
}) async {
  tester.view.physicalSize = const Size(1400, 1600);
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
        path: '/accounting/entries/new',
        builder: (_, _) => const EntryScreen(),
      ),
      GoRoute(
        path: '/accounting/entries/:id',
        builder: (_, s) => EntryScreen(id: s.pathParameters['id']),
      ),
      GoRoute(
        path: '/accounting/accounts/:id/ledger',
        builder: (_, s) =>
            AccountLedgerPage(accountId: s.pathParameters['id']!),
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

Map<String, Object? Function(Object?)> _routes(List<String> perms) => {
  'GET /api/v1/me': (_) => meJson(perms),
  'GET /api/v1/accounting/accounts': (_) => _accounts,
  'GET /api/v1/accounting/journals': (_) => _journals,
  'GET /api/v1/accounting/entries': (_) => {
    'total': 1,
    'items': [
      {
        'id': 'e1',
        'journal_id': 'j1',
        'journal_code': 'GEN',
        'entry_date': '2027-04-02',
        'number': 'GEN/2027/0001',
        'reference': 'R1',
        'memo': 'Office chairs',
        'status': 'posted',
        'source_type': null,
        'source_id': null,
        'reversed_of': null,
        'total_debit': '100.00',
        'total_credit': '100.00',
        'version': 2,
      },
    ],
  },
};

void main() {
  testWidgets('the section lists entries and switches to the chart', (
    tester,
  ) async {
    final http = FakeHttp(_routes(_all));
    await _app(tester, http, initial: '/accounting');
    expect(find.text('GEN/2027/0001'), findsOneWidget);
    expect(find.text('Office chairs'), findsOneWidget);
    await tester.tap(find.text('Chart of accounts').first);
    await tester.pumpAndSettle();
    expect(find.text('550000'), findsOneWidget);
    expect(find.text('Purchases'), findsOneWidget);
    expect(find.text('New account'), findsWidgets);
  });

  testWidgets('the chart is read only without accounting.admin', (
    tester,
  ) async {
    final http = FakeHttp(_routes(['accounting.read']));
    await _app(tester, http, initial: '/accounting');
    await tester.tap(find.text('Chart of accounts').first);
    await tester.pumpAndSettle();
    expect(find.text('New account'), findsNothing);
    await tester.tap(find.text('Bank'));
    await tester.pumpAndSettle();
    expect(find.byKey(const ValueKey('acc-account-save')), findsNothing);
    expect(find.byKey(const ValueKey('acc-account-ledger')), findsOneWidget);
  });

  testWidgets('a new entry shows its balance as it is typed and posts', (
    tester,
  ) async {
    var posted = false;
    Map<String, Object?> current() => posted
        ? _entry(status: 'posted', number: 'GEN/2027/0001', version: 2)
        : _entry();
    final http = FakeHttp({
      ..._routes(_all),
      'POST /api/v1/accounting/entries': (_) => _entry(),
      'GET /api/v1/accounting/entries/e1': (_) => current(),
      'POST /api/v1/accounting/entries/e1/post': (_) {
        posted = true;
        return current();
      },
    });
    await _app(tester, http, initial: '/accounting/entries/new');
    final post = find.byKey(const ValueKey('acc-entry-post'));
    expect(tester.widget<FilledButton>(post).onPressed, isNull);

    // Account by code, then the amount.
    await tester.enterText(
      find.descendant(
        of: find.byKey(const ValueKey('acc-line-account-0')),
        matching: find.byType(TextField),
      ),
      '600',
    );
    await tester.pumpAndSettle();
    await tester.tap(find.text('600000  Purchases').last);
    await tester.pumpAndSettle();
    await tester.enterText(
      find.byKey(const ValueKey('acc-line-debit-0')),
      '100',
    );
    await tester.pumpAndSettle();
    expect(find.text('Out of balance by 100'), findsOneWidget);

    await tester.enterText(
      find.descendant(
        of: find.byKey(const ValueKey('acc-line-account-1')),
        matching: find.byType(TextField),
      ),
      'bank',
    );
    await tester.pumpAndSettle();
    await tester.tap(find.text('550000  Bank').last);
    await tester.pumpAndSettle();
    await tester.enterText(
      find.byKey(const ValueKey('acc-line-credit-1')),
      '100',
    );
    await tester.pumpAndSettle();
    expect(find.text('Balanced'), findsOneWidget);
    expect(tester.widget<FilledButton>(post).onPressed, isNotNull);

    await tester.tap(post);
    await tester.pumpAndSettle();
    expect(http.requests, contains('POST /api/v1/accounting/entries'));
    expect(http.requests, contains('POST /api/v1/accounting/entries/e1/post'));
    final body = http.bodies['POST /api/v1/accounting/entries']! as Map;
    expect(body['journal_id'], 'j1');
    final lines = body['lines']! as List;
    expect(lines, hasLength(2));
    expect((lines[0] as Map)['account_id'], 'a2');
    expect((lines[0] as Map)['debit'], '100');
    expect((lines[1] as Map)['account_id'], 'a1');
    expect((lines[1] as Map)['credit'], '100');
    expect(find.text('GEN/2027/0001'), findsOneWidget);
    expect(find.byKey(const ValueKey('acc-entry-reverse')), findsOneWidget);
  });

  testWidgets('Ctrl+L adds a line that takes the open difference', (
    tester,
  ) async {
    final http = FakeHttp(_routes(_all));
    await _app(tester, http, initial: '/accounting/entries/new');
    await tester.enterText(
      find.byKey(const ValueKey('acc-line-debit-0')),
      '40',
    );
    await tester.pumpAndSettle();
    await tester.sendKeyDownEvent(LogicalKeyboardKey.controlLeft);
    await tester.sendKeyEvent(LogicalKeyboardKey.keyL);
    await tester.sendKeyUpEvent(LogicalKeyboardKey.controlLeft);
    await tester.pumpAndSettle();
    expect(find.byKey(const ValueKey('acc-line-credit-2')), findsOneWidget);
    final credit = tester.widget<TextField>(
      find.byKey(const ValueKey('acc-line-credit-2')),
    );
    expect(credit.controller!.text, '40');
  });

  testWidgets('a posted entry is read only', (tester) async {
    final http = FakeHttp({
      ..._routes(['accounting.read']),
      'GET /api/v1/accounting/entries/e1': (_) =>
          _entry(status: 'posted', number: 'GEN/2027/0001', version: 2),
    });
    await _app(tester, http, initial: '/accounting/entries/e1');
    expect(find.text('GEN/2027/0001'), findsOneWidget);
    expect(find.byKey(const ValueKey('acc-entry-save')), findsNothing);
    expect(find.byKey(const ValueKey('acc-entry-post')), findsNothing);
    expect(find.byKey(const ValueKey('acc-entry-reverse')), findsNothing);
    expect(find.text('600000  Purchases'), findsOneWidget);
  });

  testWidgets('the ledger shows the running balance and opens an entry', (
    tester,
  ) async {
    final http = FakeHttp({
      ..._routes(_all),
      'GET /api/v1/accounting/accounts/a1/ledger': (_) => {
        'account_id': 'a1',
        'code': '550000',
        'name': 'Bank',
        'opening': '10.00',
        'closing': '-90.00',
        'truncated': false,
        'lines': [
          {
            'line_id': 'l2',
            'entry_id': 'e1',
            'entry_date': '2027-04-02',
            'journal_code': 'GEN',
            'number': 'GEN/2027/0001',
            'reference': 'R1',
            'label': 'Chairs',
            'debit': '0',
            'credit': '100.00',
            'balance': '-90.00',
            'currency': null,
            'amount_currency': null,
            'partner_type': null,
            'partner_id': null,
            'source_type': 'supplier_invoice',
            'source_id': 'i1',
          },
        ],
      },
      'GET /api/v1/accounting/entries/e1': (_) =>
          _entry(status: 'posted', number: 'GEN/2027/0001', version: 2),
    });
    await _app(tester, http, initial: '/accounting/accounts/a1/ledger');
    expect(find.text('Ledger: 550000  Bank'), findsOneWidget);
    expect(
      tester
          .widget<Text>(find.byKey(const ValueKey('acc-ledger-opening')))
          .data,
      '10',
    );
    expect(
      tester
          .widget<Text>(find.byKey(const ValueKey('acc-ledger-closing')))
          .data,
      '-90',
    );
    expect(find.byTooltip('Source document'), findsOneWidget);
    await tester.tap(find.byKey(const ValueKey('acc-ledger-line-l2')));
    await tester.pumpAndSettle();
    expect(find.byKey(const ValueKey('acc-entry-status')), findsOneWidget);
  });
}
