import 'dart:async';

import 'package:material_ui/material_ui.dart';
import 'package:flutter/services.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_riverpod/misc.dart' show Override;
import 'package:flutter_test/flutter_test.dart';
import 'package:go_router/go_router.dart';
import 'package:tradocraft_app/app/api.dart';
import 'package:tradocraft_app/app/workspace.dart';
import 'package:tradocraft_app/features/accounting/account_ledger_page.dart';
import 'package:tradocraft_app/features/accounting/accounting_page.dart';
import 'package:tradocraft_app/features/accounting/asset_screen.dart';
import 'package:tradocraft_app/features/accounting/bank_page.dart';
import 'package:tradocraft_app/features/accounting/entry_screen.dart';
import 'package:tradocraft_app/l10n/app_localizations.dart';
import 'package:tradocraft_app/shared/file_export.dart';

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
  List<Override> overrides = const [],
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
        path: '/accounting/assets/:id',
        builder: (_, s) => AssetScreen(id: s.pathParameters['id']!),
      ),
      GoRoute(
        path: '/accounting/accounts/:id/ledger',
        builder: (_, s) => AccountLedgerPage(
          accountId: s.pathParameters['id']!,
          from: DateTime.tryParse(s.uri.queryParameters['from'] ?? ''),
          to: DateTime.tryParse(s.uri.queryParameters['to'] ?? ''),
        ),
      ),
    ],
  );
  await tester.pumpWidget(
    ProviderScope(
      overrides: [dioProvider.overrideWithValue(fakeDio(http)), ...overrides],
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
  bankTests();
  postingTests();
  exportTests();
  openItemTests();
  agedTests();
  reportTests();
  assetTests();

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
    await tester.tap(find.text('Bank').last);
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

  testWidgets('saving a draft keeps the line fields the editor does not show', (
    tester,
  ) async {
    Map<String, Object?> draft() {
      final e = _entry();
      final first = (e['lines']! as List).first as Map<String, Object?>;
      first
        ..['partner_type'] = 'supplier'
        ..['partner_id'] = 's1'
        ..['tax_code'] = 'V21'
        ..['tax_tags'] = ['base']
        ..['due_date'] = '2027-05-01'
        ..['analytics'] = [
          {
            'dimension_id': 'd1',
            'dimension_code': 'DEPT',
            'analytic_account_id': 'n1',
            'analytic_code': 'SALES',
            'analytic_name': 'Sales',
          },
        ];
      return e;
    }

    final http = FakeHttp({
      ..._routes(_all),
      'GET /api/v1/accounting/entries/e1': (_) => draft(),
      'PUT /api/v1/accounting/entries/e1': (_) => draft(),
    });
    await _app(tester, http, initial: '/accounting/entries/e1');
    await tester.enterText(
      find.byKey(const ValueKey('acc-entry-memo')),
      'Office chairs, two',
    );
    await tester.tap(find.byKey(const ValueKey('acc-entry-save')));
    await tester.pumpAndSettle();
    final body = http.bodies['PUT /api/v1/accounting/entries/e1']! as Map;
    expect(body['memo'], 'Office chairs, two');
    final first = (body['lines']! as List).first as Map;
    expect(first['partner_type'], 'supplier');
    expect(first['partner_id'], 's1');
    expect(first['tax_code'], 'V21');
    expect(first['tax_tags'], ['base']);
    expect(first['due_date'] as String, startsWith('2027-05-01'));
    expect(first['analytics'], ['n1']);
    final second = (body['lines']! as List)[1] as Map;
    expect(second.containsKey('partner_id'), isFalse);
  });

  testWidgets('an amount that is not a number or an edited account blocks '
      'the save', (tester) async {
    final http = FakeHttp(_routes(_all));
    await _app(tester, http, initial: '/accounting/entries/new');
    final account = find.descendant(
      of: find.byKey(const ValueKey('acc-line-account-0')),
      matching: find.byType(TextField),
    );
    await tester.enterText(account, '600');
    await tester.pumpAndSettle();
    await tester.tap(find.text('600000  Purchases').last);
    await tester.pumpAndSettle();
    await tester.enterText(
      find.byKey(const ValueKey('acc-line-debit-0')),
      '100',
    );
    await tester.enterText(
      find.byKey(const ValueKey('acc-line-credit-0')),
      '1..2',
    );
    await tester.pumpAndSettle();
    await tester.tap(find.byKey(const ValueKey('acc-entry-save')));
    await tester.pumpAndSettle();
    expect(
      find.text('An amount is not a number; correct it or clear it.'),
      findsOneWidget,
    );
    expect(http.requests, isNot(contains('POST /api/v1/accounting/entries')));

    // Clearing the amount fixes that; changing the account text drops the account.
    await tester.enterText(find.byKey(const ValueKey('acc-line-credit-0')), '');
    await tester.enterText(account, '600000  Purch');
    await tester.pumpAndSettle();
    ScaffoldMessenger.of(tester.element(find.byType(EntryScreen)))
        .removeCurrentSnackBar();
    await tester.tap(find.byKey(const ValueKey('acc-entry-save')));
    await tester.pumpAndSettle();
    expect(
      find.text('Every line with an amount needs an account.'),
      findsOneWidget,
    );
    expect(http.requests, isNot(contains('POST /api/v1/accounting/entries')));
  });

  testWidgets('the ledger reads the period that is picked', (tester) async {
    final http = FakeHttp({
      ..._routes(_all),
      'GET /api/v1/accounting/accounts/a1/ledger': (_) => {
        'account_id': 'a1',
        'code': '550000',
        'name': 'Bank',
        'opening': '0',
        'closing': '0',
        'truncated': true,
        'lines': <Object>[],
      },
    });
    await _app(tester, http, initial: '/accounting/accounts/a1/ledger');
    expect(http.queries.last.containsKey('from'), isFalse);
    await tester.tap(find.byKey(const ValueKey('acc-ledger-from')));
    await tester.pumpAndSettle();
    await tester.tap(find.text('OK'));
    await tester.pumpAndSettle();
    expect(http.queries.last['from'], isNotNull);
    expect(
      find.byKey(const ValueKey('acc-ledger-clear-period')),
      findsOneWidget,
    );
  });

  testWidgets('no line is added while a save runs', (tester) async {
    final answer = Completer<Object?>();
    final http = FakeHttp({
      ..._routes(_all),
      'GET /api/v1/accounting/entries/e1': (_) => _entry(),
      'PUT /api/v1/accounting/entries/e1': (_) => answer.future,
    });
    await _app(tester, http, initial: '/accounting/entries/e1');
    await tester.tap(find.byKey(const ValueKey('acc-entry-save')));
    await tester.pump();
    final add = find.byKey(const ValueKey('acc-entry-add-line'));
    expect(tester.widget<TextButton>(add).onPressed, isNull);
    await tester.sendKeyDownEvent(LogicalKeyboardKey.controlLeft);
    await tester.sendKeyEvent(LogicalKeyboardKey.keyL);
    await tester.sendKeyUpEvent(LogicalKeyboardKey.controlLeft);
    await tester.pump();
    expect(find.byKey(const ValueKey('acc-line-credit-2')), findsNothing);
    answer.complete(_entry());
    await tester.pumpAndSettle();
    expect(tester.widget<TextButton>(add).onPressed, isNotNull);
  });

  testWidgets('the reload banner stays until the entry is reloaded', (
    tester,
  ) async {
    var saves = 0;
    final http = FakeHttp({
      ..._routes(_all),
      'GET /api/v1/accounting/entries/e1': (_) => _entry(),
      'PUT /api/v1/accounting/entries/e1': (_) => ++saves == 1
          ? const FakeStatus(409, {
              'error': 'conflict',
              'code': 'record_changed',
              'message': 'changed',
            })
          : const FakeStatus(500, {'error': 'internal', 'message': 'boom'}),
    });
    await _app(tester, http, initial: '/accounting/entries/e1');
    final save = find.byKey(const ValueKey('acc-entry-save'));
    final banner = find.byType(MaterialBanner);
    await tester.tap(save);
    await tester.pumpAndSettle();
    expect(banner, findsOneWidget);
    // A later failure for another reason keeps it.
    await tester.tap(save);
    await tester.pumpAndSettle();
    expect(saves, 2);
    expect(banner, findsOneWidget);
    await tester.tap(find.text('Reload'));
    await tester.pumpAndSettle();
    expect(banner, findsNothing);
  });
}

Map<String, Object?> _mapping(
  String id,
  String role,
  Map<String, Object?> account, {
  String? familyId,
}) => {
  'id': id,
  'role': role,
  'account_id': account['id'],
  'account_code': account['code'],
  'account_name': account['name'],
  'product_family_id': familyId,
  'product_id': null,
  'version': 1,
};

Map<String, Object? Function(Object?)> _postingRoutes(
  List<String> perms, {
  required List<Map<String, Object?>> Function() settings,
  Object? Function(Object?)? putSettings,
}) => {
  ..._routes(perms),
  'GET /api/v1/accounting/settings': (_) => settings().last,
  'PUT /api/v1/accounting/settings': putSettings ?? (_) => settings().last,
  'GET /api/v1/accounting/posting-roles': (_) => [
    {'code': 'stock', 'description': 'Stock on hand', 'per_product': true},
    {'code': 'payable', 'description': 'Suppliers', 'per_product': false},
  ],
  'GET /api/v1/accounting/account-mappings': (_) => [
    _mapping('m1', 'stock', _accounts[0]),
    _mapping('m2', 'stock', _accounts[1], familyId: 'f1'),
  ],
  'GET /api/v1/accounting/tax-mappings': (_) => [
    {
      'id': 't1',
      'direction': 'sales',
      'vat_regime': 'domestic',
      'vat_rate': '21',
      'account_id': 'a1',
      'tax_code': 'S21',
      'base_tags': ['03'],
      'tax_tags': ['54'],
      'due_tags': <String>[],
      'version': 3,
    },
    {
      'id': 't2',
      'direction': 'purchase',
      'vat_regime': 'intra_eu',
      'vat_rate': '21',
      'account_id': 'a1',
      'due_account_id': 'a2',
      'tax_code': '',
      'base_tags': <String>[],
      'tax_tags': ['59'],
      'due_tags': <String>[],
      'version': 1,
    },
  ],
  'GET /api/v1/product-families': (_) => [
    {
      'id': 'f1',
      'code': 'FR',
      'name': 'Frames',
      'active': true,
      'product_count': 4,
    },
  ],
};

void postingTests() {
  Map<String, Object? Function(Object?)> unset(
    List<String> perms, {
    List<Object?> Function()? mappings,
  }) => {
    ..._postingRoutes(
      perms,
      settings: () => [
        {
          'mode': 'export',
          'lock_date': null,
          'automatic_posting': false,
          'automatic_depreciation': false,
          'country_code': 'BE',
        },
      ],
    ),
    'GET /api/v1/accounting/account-mappings': (_) =>
        mappings?.call() ?? <Object>[],
  };

  testWidgets('a company without accounts is set up with one button', (
    tester,
  ) async {
    var done = false;
    final http = FakeHttp({
      ...unset(
        _all,
        mappings: () => [if (done) _mapping('m1', 'stock', _accounts[0])],
      ),
      'POST /api/v1/accounting/setup': (_) {
        done = true;
        return {
          'accounts_created': 32,
          'journals_created': 8,
          'dimensions_created': 3,
          'mappings_created': 21,
          'tax_mappings_created': 14,
          'fiscal_year_id': 'fy1',
        };
      },
    });
    await _app(tester, http, initial: '/accounting');
    await tester.tap(find.text('Posting').first);
    await tester.pumpAndSettle();
    await tester.tap(find.byKey(const ValueKey('acc-setup')));
    await tester.pumpAndSettle();
    expect(
      find.text('Accounting is set up: 32 accounts and 8 journals added.'),
      findsOneWidget,
    );
    expect(
      find.byKey(const ValueKey('acc-setup')),
      findsNothing,
      reason: 'the offer goes away once there are accounts',
    );
  });

  testWidgets('only an accounting administrator can set up the accounts', (
    tester,
  ) async {
    final http = FakeHttp(
      unset(_all.where((p) => p != 'accounting.admin').toList()),
    );
    await _app(tester, http, initial: '/accounting');
    await tester.tap(find.text('Posting').first);
    await tester.pumpAndSettle();
    final button = tester.widget<FilledButton>(
      find.byKey(const ValueKey('acc-setup')),
    );
    expect(button.onPressed, isNull);
  });

  testWidgets('the posting settings show the roles, overrides and taxes and '
      'switch automatic posting on', (tester) async {
    final settings = [
      {
        'mode': 'export',
        'lock_date': '2027-01-31',
        'automatic_posting': false,
        'automatic_depreciation': false,
        'country_code': 'BE',
      },
    ];
    final http = FakeHttp(
      _postingRoutes(
        _all,
        settings: () => settings,
        putSettings: (body) {
          settings.add({
            'mode': 'export',
            'lock_date': '2027-01-31',
            'automatic_posting': true,
            'automatic_depreciation': false,
            'country_code': 'BE',
          });
          return settings.last;
        },
      ),
    );
    await _app(tester, http, initial: '/accounting');
    await tester.tap(find.text('Posting').first);
    await tester.pumpAndSettle();
    expect(find.text('Stock on hand'), findsOneWidget);
    expect(find.text('550000  Bank'), findsOneWidget);
    // A role without a company account says so.
    expect(find.text('No account'), findsOneWidget);
    expect(find.text('Product family: Frames'), findsOneWidget);
    expect(find.textContaining('· 21%'), findsNWidgets(2));
    expect(find.textContaining('S21'), findsOneWidget);

    await tester.tap(find.byKey(const ValueKey('acc-automatic-posting')));
    await tester.pumpAndSettle();
    final sent = http.bodies['PUT /api/v1/accounting/settings']! as Map;
    expect(sent['automatic_posting'], true);
    // Only the switch is sent: the mode and lock date stay as they are on the server, even if
    // another administrator changed them since the page loaded.
    expect(sent.keys, ['automatic_posting']);
    expect(
      tester
          .widget<SwitchListTile>(
            find.byKey(const ValueKey('acc-automatic-posting')),
          )
          .value,
      isTrue,
    );
  });

  testWidgets('a company mapping changes its account', (tester) async {
    final settings = [
      {
        'mode': 'export',
        'lock_date': null,
        'automatic_posting': false,
        'automatic_depreciation': false,
        'country_code': 'BE',
      },
    ];
    final http = FakeHttp({
      ..._postingRoutes(_all, settings: () => settings),
      'PUT /api/v1/accounting/account-mappings/m1': (_) =>
          _mapping('m1', 'stock', _accounts[1]),
    });
    await _app(tester, http, initial: '/accounting');
    await tester.tap(find.text('Posting').first);
    await tester.pumpAndSettle();
    await tester.tap(find.byKey(const ValueKey('acc-role-stock')));
    await tester.pumpAndSettle();
    final field = find.descendant(
      of: find.byKey(const ValueKey('acc-mapping-account')),
      matching: find.byType(TextField),
    );
    await tester.enterText(field, '6000');
    await tester.pumpAndSettle();
    await tester.tap(find.text('600000  Purchases').last);
    await tester.pumpAndSettle();
    await tester.tap(find.byKey(const ValueKey('acc-mapping-save')));
    await tester.pumpAndSettle();
    final sent =
        http.bodies['PUT /api/v1/accounting/account-mappings/m1']! as Map;
    expect(sent['account_id'], 'a2');
    expect(sent['role'], 'stock');
    expect(sent['version'], 1);
    expect(sent.containsKey('product_id'), isFalse);
  });

  testWidgets('a reverse charge has an account and tags for the VAT due', (
    tester,
  ) async {
    final settings = [
      {
        'mode': 'export',
        'lock_date': null,
        'automatic_posting': true,
        'automatic_depreciation': false,
        'country_code': 'BE',
      },
    ];
    final http = FakeHttp({
      ..._postingRoutes(_all, settings: () => settings),
      'PUT /api/v1/accounting/tax-mappings/t2': (body) => {
        ...body! as Map<String, Object?>,
        'id': 't2',
        'version': 2,
      },
    });
    await _app(tester, http, initial: '/accounting');
    await tester.tap(find.text('Posting').first);
    await tester.pumpAndSettle();
    final row = find.textContaining('Another EU country, no VAT charged');
    await tester.ensureVisible(row);
    await tester.tap(row);
    await tester.pumpAndSettle();
    expect(find.byKey(const ValueKey('acc-tax-due-account')), findsOneWidget);
    await tester.enterText(
      find.byKey(const ValueKey('acc-tax-due-tags')),
      '55, 86',
    );
    await tester.tap(find.byKey(const ValueKey('acc-tax-save')));
    await tester.pumpAndSettle();
    final sent = http.bodies['PUT /api/v1/accounting/tax-mappings/t2']! as Map;
    expect(sent['due_account_id'], 'a2');
    expect(sent['due_tags'], ['55', '86']);
    expect(sent['tax_tags'], ['59']);
  });

  testWidgets('without accounting.admin the posting settings are read only', (
    tester,
  ) async {
    final settings = [
      {
        'mode': 'export',
        'lock_date': null,
        'automatic_posting': true,
        'automatic_depreciation': false,
        'country_code': 'BE',
      },
    ];
    final http = FakeHttp(
      _postingRoutes(['accounting.read'], settings: () => settings),
    );
    await _app(tester, http, initial: '/accounting');
    await tester.tap(find.text('Posting').first);
    await tester.pumpAndSettle();
    expect(
      tester
          .widget<SwitchListTile>(
            find.byKey(const ValueKey('acc-automatic-posting')),
          )
          .onChanged,
      isNull,
    );
    expect(find.byKey(const ValueKey('acc-mapping-add')), findsNothing);
    expect(find.byKey(const ValueKey('acc-tax-add')), findsNothing);
    expect(
      tester
          .widget<OutlinedButton>(find.byKey(const ValueKey('acc-backfill')))
          .onPressed,
      isNull,
    );
  });

  testWidgets('earlier documents are posted after a preview', (tester) async {
    final settings = [
      {
        'mode': 'export',
        'lock_date': null,
        'automatic_posting': true,
        'automatic_depreciation': false,
        'country_code': 'BE',
      },
    ];
    final runs = <bool>[];
    final http = FakeHttp({
      ..._postingRoutes(_all, settings: () => settings),
      'POST /api/v1/accounting/backfill': (body) {
        final dry = (body! as Map)['dry_run'] == true;
        runs.add(dry);
        return {
          'dry_run': dry,
          'entries': 3,
          'kinds': [
            {'source_type': 'customer_invoice', 'documents': 2, 'entries': 2},
            {'source_type': 'stock_move', 'documents': 1, 'entries': 1},
          ],
          'blocked': <Object>[],
        };
      },
    });
    await _app(tester, http, initial: '/accounting');
    await tester.tap(find.text('Posting').first);
    await tester.pumpAndSettle();
    await tester.tap(find.byKey(const ValueKey('acc-backfill')));
    await tester.pumpAndSettle();
    // The dry run shows what would be posted; nothing is posted yet.
    expect(runs, [true]);
    expect(find.textContaining('3 entries would be posted'), findsOneWidget);
    expect(find.text('Customer invoices: 2'), findsOneWidget);
    expect(find.text('Stock moves: 1'), findsOneWidget);
    await tester.tap(find.byKey(const ValueKey('acc-backfill-run')));
    await tester.pumpAndSettle();
    expect(runs, [true, false]);
    expect(find.text('3 entries posted.'), findsOneWidget);
  });

  testWidgets('what the run itself could not post is named after it', (
    tester,
  ) async {
    final settings = [
      {
        'mode': 'export',
        'lock_date': null,
        'automatic_posting': true,
        'automatic_depreciation': false,
        'country_code': 'BE',
      },
    ];
    final http = FakeHttp({
      ..._postingRoutes(_all, settings: () => settings),
      'POST /api/v1/accounting/backfill': (body) {
        final dry = (body! as Map)['dry_run'] == true;
        return {
          'dry_run': dry,
          'entries': 2,
          'kinds': [
            {'source_type': 'customer_invoice', 'documents': 2, 'entries': 2},
          ],
          'blocked': [
            if (!dry)
              {
                'id': '0192f0c0-0000-7000-8000-000000000001',
                'source_type': 'landed_cost',
                'label': 'Sea freight',
                'blocked_by': 'SI2027-00001',
              },
          ],
        };
      },
    });
    await _app(tester, http, initial: '/accounting');
    await tester.tap(find.text('Posting').first);
    await tester.pumpAndSettle();
    await tester.tap(find.byKey(const ValueKey('acc-backfill')));
    await tester.pumpAndSettle();
    expect(find.textContaining('SI2027-00001'), findsNothing);
    await tester.tap(find.byKey(const ValueKey('acc-backfill-run')));
    await tester.pumpAndSettle();
    expect(find.text('2 entries posted.'), findsOneWidget);
    expect(find.textContaining('Sea freight (SI2027-00001)'), findsOneWidget);
    await tester.tap(find.text('Close'));
    await tester.pumpAndSettle();
    expect(find.textContaining('SI2027-00001'), findsNothing);
  });

  testWidgets('what earlier documents cannot be posted is named', (
    tester,
  ) async {
    final settings = [
      {
        'mode': 'export',
        'lock_date': null,
        'automatic_posting': true,
        'automatic_depreciation': false,
        'country_code': 'BE',
      },
    ];
    final http = FakeHttp({
      ..._postingRoutes(_all, settings: () => settings),
      'POST /api/v1/accounting/backfill': (_) => {
        'dry_run': true,
        'entries': 0,
        'kinds': <Object>[],
        'blocked': [
          {
            'id': '0192f0c0-0000-7000-8000-000000000001',
            'source_type': 'landed_cost',
            'label': 'Sea freight',
            'blocked_by': 'SI2027-00001',
          },
        ],
      },
    });
    await _app(tester, http, initial: '/accounting');
    await tester.tap(find.text('Posting').first);
    await tester.pumpAndSettle();
    await tester.tap(find.byKey(const ValueKey('acc-backfill')));
    await tester.pumpAndSettle();
    expect(find.textContaining('Book them by hand'), findsOneWidget);
    expect(find.textContaining('Sea freight (SI2027-00001)'), findsOneWidget);
    expect(find.byKey(const ValueKey('acc-backfill-run')), findsNothing);
  });

  testWidgets('the entry of a customer invoice opens the invoice', (
    tester,
  ) async {
    final http = FakeHttp({
      ..._routes(_all),
      'GET /api/v1/accounting/entries/e1': (_) => {
        ..._entry(status: 'posted', number: 'SAL/2027/0001', version: 2),
        'source_type': 'customer_invoice',
        'source_id': 'i1',
      },
      'GET /api/v1/customer-invoices/i1': (_) => {
        'document': {
          'id': 'i1',
          'kind': 'invoice',
          'status': 'posted',
          'number': 'INV-7',
          'customer_name': 'Alpha',
          'document_date': '2027-04-02',
          'currency': 'EUR',
          'gross_total': '121.00',
          'reason': '',
          'is_legacy': false,
        },
        'lines': <Object>[],
      },
    });
    await _app(tester, http, initial: '/accounting/entries/e1');
    await tester.tap(find.byKey(const ValueKey('acc-entry-source')));
    await tester.pumpAndSettle();
    expect(http.requests, contains('GET /api/v1/customer-invoices/i1'));
    expect(find.textContaining('INV-7'), findsOneWidget);
  });

  testWidgets('without access to product families the page still opens', (
    tester,
  ) async {
    final settings = [
      {
        'mode': 'export',
        'lock_date': null,
        'automatic_posting': false,
        'automatic_depreciation': false,
        'country_code': 'BE',
      },
    ];
    final http = FakeHttp({
      ..._postingRoutes(_all, settings: () => settings),
      'GET /api/v1/product-families': (_) =>
          const FakeStatus(403, {'code': 'forbidden', 'message': 'no'}),
    });
    await _app(tester, http, initial: '/accounting');
    await tester.tap(find.text('Posting').first);
    await tester.pumpAndSettle();
    expect(find.byKey(const ValueKey('acc-automatic-posting')), findsOneWidget);
    // The override shows the family id instead of its name.
    expect(find.text('Product family: f1'), findsOneWidget);
  });

  testWidgets('an override saves only the product the field shows', (
    tester,
  ) async {
    final settings = [
      {
        'mode': 'export',
        'lock_date': null,
        'automatic_posting': false,
        'automatic_depreciation': false,
        'country_code': 'BE',
      },
    ];
    final http = FakeHttp({
      ..._postingRoutes(_all, settings: () => settings),
      'GET /api/v1/products': (_) => {
        'total': 1,
        'items': [_product],
      },
    });
    await _app(tester, http, initial: '/accounting');
    await tester.tap(find.text('Posting').first);
    await tester.pumpAndSettle();
    await tester.tap(find.byKey(const ValueKey('acc-mapping-add')));
    await tester.pumpAndSettle();
    await tester.tap(find.byKey(const ValueKey('acc-mapping-role')));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Stock on hand').last);
    await tester.pumpAndSettle();
    final productField = find.descendant(
      of: find.byKey(const ValueKey('acc-mapping-product')),
      matching: find.byType(TextField),
    );
    await tester.enterText(productField, 'FR');
    await tester.pumpAndSettle();
    await tester.tap(find.text('FR-1 · Frame').last);
    await tester.pumpAndSettle();
    final accountField = find.descendant(
      of: find.byKey(const ValueKey('acc-mapping-account')),
      matching: find.byType(TextField),
    );
    await tester.enterText(accountField, '6000');
    await tester.pumpAndSettle();
    await tester.tap(find.text('600000  Purchases').last);
    await tester.pumpAndSettle();
    FilledButton save() => tester.widget<FilledButton>(
      find.byKey(const ValueKey('acc-mapping-save')),
    );
    expect(save().onPressed, isNotNull);
    // Typing over the product drops it.
    await tester.enterText(productField, 'something else');
    await tester.pumpAndSettle();
    expect(save().onPressed, isNull);
    // Picked again, it is kept through a switch to family scope and back.
    await tester.enterText(productField, 'FR');
    await tester.pumpAndSettle();
    await tester.tap(find.text('FR-1 · Frame').last);
    await tester.pumpAndSettle();
    await tester.tap(find.text('Product family').last);
    await tester.pumpAndSettle();
    await tester.tap(find.text('Product').last);
    await tester.pumpAndSettle();
    expect(find.text('FR-1 · Frame'), findsOneWidget);
    expect(save().onPressed, isNotNull);
  });

  test('entries of stock and customer documents lead to them', () {
    expect(sourceLocation('goods_receipt', 'g1'), '/goods-receipts/g1');
    expect(sourceLocation('delivery_note', 'd1'), '/delivery/d1');
    expect(sourceLocation('production_order', 'p1'), '/production/p1');
    expect(sourceLocation('stock_count', 'c1'), '/stock/counts/c1');
    expect(sourceLocation('stock_move', 'm1'), isNull);
    expect(sourceLocation('customer_invoice', 'i1'), isNull);
  });
}

final _product = {
  'id': 'p1',
  'code': 'FR-1',
  'name': 'Frame',
  'description': '',
  'unit': 'pcs',
  'product_type': 'purchased',
  'tracking': 'none',
  ...pricingFlags('list'),
  'vat_rate': '21',
  'active': true,
};

Map<String, Object?> _ledgerExport(int number) => {
  'id': 'x$number',
  'number': number,
  'format': 'csv',
  'date_from': null,
  'date_to': null,
  'journal_ids': ['j1'],
  'entries': 4,
  'lines': 9,
  'total': '120.00',
  'created_by_name': 'Ann',
  'created_at': '2027-04-03T10:00:00Z',
  'filename': 'ledger-export-$number.csv',
};

void exportTests() {
  testWidgets('an export takes the journals picked and is saved', (
    tester,
  ) async {
    final exports = <Map<String, Object?>>[];
    final written = <String>[];
    final http = FakeHttp({
      ..._routes(_all),
      'GET /api/v1/accounting/exports/pending': (_) => exports.isEmpty
          ? {
              'entries': 4,
              'lines': 9,
              'total': '120.00',
              'first_date': '2027-04-01',
              'last_date': '2027-04-02',
            }
          : {
              'entries': 0,
              'lines': 0,
              'total': '0',
              'first_date': null,
              'last_date': null,
            },
      'GET /api/v1/accounting/exports': (_) => exports,
      'POST /api/v1/accounting/exports': (_) {
        exports.insert(0, _ledgerExport(1));
        return exports.first;
      },
      'GET /api/v1/accounting/exports/x1/file': (_) =>
          Uint8List.fromList('entry_number\r\n'.codeUnits),
    });
    await _app(
      tester,
      http,
      initial: '/accounting',
      overrides: [
        fileExportProvider.overrideWithValue(
          FileExport(
            downloads: () async => '/dl',
            fallback: (_, _) async => true,
            writer: (base, rel, bytes) async {
              written.add(rel);
              return '$base/$rel';
            },
          ),
        ),
      ],
    );
    await tester.tap(find.text('Exports').first);
    await tester.pumpAndSettle();
    expect(find.textContaining('4 entries to export'), findsOneWidget);
    expect(find.text('No exports yet.'), findsOneWidget);

    await tester.tap(find.byKey(const ValueKey('acc-export-journal-GEN')));
    await tester.pumpAndSettle();
    expect(http.queries.last['journal_id'], 'j1');

    await tester.tap(find.byKey(const ValueKey('acc-export-run')));
    await tester.pumpAndSettle();
    final sent = http.bodies['POST /api/v1/accounting/exports']! as Map;
    expect(sent['format'], 'csv');
    expect(sent['journal_ids'], ['j1']);
    expect(written, ['ledger-export-1.csv']);
    expect(find.byKey(const ValueKey('acc-export-1')), findsOneWidget);
    expect(
      find.text('There are no posted entries left to export.'),
      findsOneWidget,
    );
    expect(
      tester
          .widget<FilledButton>(find.byKey(const ValueKey('acc-export-run')))
          .onPressed,
      isNull,
    );
  });

  testWidgets('without accounting.post an earlier export can still be '
      'downloaded', (tester) async {
    final http = FakeHttp({
      ..._routes(['accounting.read']),
      'GET /api/v1/accounting/exports/pending': (_) => {
        'entries': 2,
        'lines': 4,
        'total': '10',
        'first_date': null,
        'last_date': null,
      },
      'GET /api/v1/accounting/exports': (_) => [_ledgerExport(1)],
    });
    await _app(tester, http, initial: '/accounting');
    await tester.tap(find.text('Exports').first);
    await tester.pumpAndSettle();
    expect(
      tester
          .widget<FilledButton>(find.byKey(const ValueKey('acc-export-run')))
          .onPressed,
      isNull,
    );
    expect(find.byKey(const ValueKey('acc-export-download-1')), findsOneWidget);
  });
}

Map<String, Object?> _openItem(
  String line,
  String residual, {
  String partner = 'c1',
}) => {
  'line_id': line,
  'entry_id': 'e-$line',
  'entry_number': 'SAL/2027/$line',
  'entry_date': '2027-04-01',
  'journal_code': 'SAL',
  'reference': '',
  'label': '',
  'source_type': null,
  'source_id': null,
  'account_id': 'a1100',
  'account_code': '1100',
  'partner_type': 'customer',
  'partner_id': partner,
  'partner_name': partner == 'c1' ? 'Alpha' : 'Beta',
  'due_date': '2027-04-30',
  'amount': residual,
  'residual': residual,
  'currency': null,
  'amount_currency': null,
  'residual_currency': null,
};

void openItemTests() {
  Map<String, Object? Function(Object?)> routes(
    List<Map<String, Object?>> items,
  ) => {..._routes(_all), 'GET /api/v1/accounting/open-items': (_) => items};

  testWidgets('a payment settles the items picked', (tester) async {
    final items = [_openItem('1', '100.00'), _openItem('2', '50.00')];
    final http = FakeHttp({
      ...routes(items),
      'GET /api/v1/accounting/journals': (_) => [
        {
          'id': 'jb',
          'code': 'BNK',
          'name': 'Bank',
          'kind': 'bank',
          'default_account_id': 'a1000',
          'active': true,
          'version': 1,
        },
      ],
      'POST /api/v1/accounting/payments': (_) {
        items.clear();
        return {
          'entry_id': 'p1',
          'entry_number': 'BNK/2027/00001',
          'reconciliation': null,
        };
      },
    });
    await _app(tester, http, initial: '/accounting');
    await tester.tap(find.text('Open items').first);
    await tester.pumpAndSettle();
    expect(
      tester
          .widget<FilledButton>(
            find.byKey(const ValueKey('acc-register-payment')),
          )
          .onPressed,
      isNull,
    );
    await tester.tap(find.byKey(const ValueKey('acc-open-1')));
    await tester.tap(find.byKey(const ValueKey('acc-open-2')));
    await tester.pumpAndSettle();
    await tester.tap(find.byKey(const ValueKey('acc-register-payment')));
    await tester.pumpAndSettle();
    expect(
      tester
          .widget<TextField>(find.byKey(const ValueKey('acc-payment-amount')))
          .controller!
          .text,
      '150',
    );
    await tester.enterText(
      find.byKey(const ValueKey('acc-payment-reference')),
      'Transfer 17',
    );
    await tester.tap(find.byKey(const ValueKey('acc-payment-save')));
    await tester.pumpAndSettle();
    final sent = http.bodies['POST /api/v1/accounting/payments']! as Map;
    expect(sent['journal_id'], 'jb');
    expect(sent['partner_id'], 'c1');
    expect(sent['line_ids'], ['1', '2']);
    expect(sent['reference'], 'Transfer 17');
    expect(find.text('BNK/2027/00001 is registered.'), findsOneWidget);
    expect(find.text('Nothing is open.'), findsOneWidget);
  });

  testWidgets('items of two partners do not reconcile', (tester) async {
    final http = FakeHttp(
      routes([
        _openItem('1', '100.00'),
        _openItem('2', '-40.00', partner: 'c2'),
      ]),
    );
    await _app(tester, http, initial: '/accounting');
    await tester.tap(find.text('Open items').first);
    await tester.pumpAndSettle();
    await tester.tap(find.byKey(const ValueKey('acc-open-1')));
    await tester.tap(find.byKey(const ValueKey('acc-open-2')));
    await tester.pumpAndSettle();
    expect(find.text('Select items of one partner.'), findsOneWidget);
    expect(
      tester
          .widget<FilledButton>(find.byKey(const ValueKey('acc-reconcile')))
          .onPressed,
      isNull,
    );
  });
}

Map<String, Object?> _bankLine(
  String id,
  String amount, {
  String status = 'open',
  Map<String, Object?>? proposal,
  String? entry,
  String? duplicateDate,
  String? maybeDate,
}) => {
  'id': id,
  'position': 1,
  'booking_date': '2027-04-02',
  'value_date': null,
  'amount': amount,
  'bank_reference': '',
  'counterparty_name': 'Alpha NV',
  'counterparty_account': 'NL91ABNA0417164300',
  'reference': '',
  'communication': 'text of $id',
  'details': <Object>[],
  'status': status,
  'entry_id': entry == null ? null : 'e-$id',
  'entry_number': entry,
  'duplicate_date': duplicateDate,
  'possible_duplicate_date': maybeDate,
  'possible_duplicate_of': maybeDate == null ? null : 'earlier',
  'proposal': proposal,
};

Map<String, Object?> _bankProposal(
  String confidence,
  String reason,
  String amount,
) => {
  'confidence': confidence,
  'reason': reason,
  'ledger_line_id': null,
  'entry_number': null,
  'parts': [
    {
      'amount': amount,
      'partner_type': 'customer',
      'partner_id': 'c1',
      'partner_name': 'Alpha',
      'line_ids': ['1'],
      'documents': ['INV-2027-000001'],
      'currency': null,
      'amount_currency': null,
    },
  ],
};

/// The bank of one company: what the server keeps, changed by the calls of the app.
class _FakeBank {
  _FakeBank(this.lines, {this.accounts = 1});

  List<Map<String, Object?>> lines;
  int accounts;
  bool imported = false;

  /// The journal of the bank account is in use.
  bool journalActive = true;
  int version = 1;

  /// Purchase accounts need a cost centre.
  bool costCentres = false;

  Map<String, Object?> get statement => {
    'id': 's1',
    'bank_account_id': 'b1',
    'account_name': 'Main',
    'iban': 'BE68539007547034',
    'currency': 'EUR',
    'format': 'coda',
    'file_name': 'april.cod',
    'number': '12',
    'statement_date': '2027-04-02',
    'opening_balance': '1000.00',
    'closing_balance': '1096.50',
    'gap': true,
    'imported_at': '2027-04-03T08:00:00Z',
    'lines': lines.length,
    'open_lines': lines.where((l) => l['status'] == 'open').length,
    'duplicate_lines': lines.where((l) => l['status'] == 'duplicate').length,
  };

  Map<String, Object?> get detail => {'statement': statement, 'lines': lines};

  Object? _book(int line) {
    lines[line] = _bankLine(
      lines[line]['id']! as String,
      lines[line]['amount']! as String,
      status: 'booked',
      entry: 'BNK/2027/0000$line',
    );
    return detail;
  }

  late final FakeHttp http = FakeHttp({
    ..._routes(_all),
    'GET /api/v1/accounting/bank-accounts': (_) => [
      for (var i = 0; i < accounts; i++)
        {
          'id': 'b1',
          'iban': 'BE68539007547034',
          'currency': 'EUR',
          'name': 'Main',
          'journal_id': 'jb',
          'journal_code': 'BNK',
          'active': true,
          'version': version,
          'last_statement_date': null,
          'last_balance': null,
        },
    ],
    'POST /api/v1/accounting/bank-accounts': (_) {
      accounts = 1;
      return ((http.routes['GET /api/v1/accounting/bank-accounts']!)(null)!
              as List)
          .first;
    },
    'GET /api/v1/accounting/journals': (_) => [
      ..._journals,
      {
        'id': 'jb',
        'code': 'BNK',
        'name': 'Bank',
        'kind': 'bank',
        'default_account_id': 'a1',
        'active': journalActive,
        'version': 1,
      },
    ],
    'GET /api/v1/accounting/bank-statements': (_) => [if (imported) statement],
    'POST /api/v1/accounting/bank-statements': (_) {
      imported = true;
      return [statement];
    },
    'GET /api/v1/accounting/bank-statements/s1': (_) => detail,
    'POST /api/v1/accounting/bank-statements/s1/confirm': (_) => _book(0),
    'POST /api/v1/accounting/bank-lines/m1/book': (_) => _book(1),
    'POST /api/v1/accounting/bank-lines/m2/book': (_) => _book(2),
    'POST /api/v1/accounting/bank-lines/m1/duplicate': (_) {
      lines[1] = _bankLine(
        'm1',
        '38.00',
        status: 'duplicate',
        duplicateDate: '2027-04-01',
      );
      return detail;
    },
    'POST /api/v1/accounting/bank-lines/m0/undo': (_) {
      lines[0] = _bankLine('m0', '100.00');
      return detail;
    },
    'GET /api/v1/accounting/analytic-dimensions': (_) => [
      if (costCentres)
        {'id': 'd1', 'code': 'CC', 'name': 'Cost centre', 'active': true},
    ],
    'GET /api/v1/accounting/analytic-accounts': (_) => [
      if (costCentres)
        {
          'id': 'cc1',
          'dimension_id': 'd1',
          'dimension_code': 'CC',
          'code': 'ADM',
          'name': 'Administration',
          'active': true,
        },
    ],
    'GET /api/v1/accounting/analytic-requirements': (_) => [
      if (costCentres)
        {
          'id': 'r1',
          'dimension_id': 'd1',
          'dimension_code': 'CC',
          'account_id': 'a2',
          'account_kind': null,
          'account_code': '600000',
        },
    ],
    'GET /api/v1/accounting/open-items': (_) => [
      _openItem('1', '40.00'),
      _openItem('2', '5.00', partner: 'c2'),
    ],
  });
}

void bankTests() {
  Finder key(String k) => find.byKey(ValueKey(k));
  bool enabled(WidgetTester tester, Finder f) =>
      tester.widget<ButtonStyleButton>(f).onPressed != null;

  Future<void> open(WidgetTester tester, _FakeBank bank) async {
    await _app(
      tester,
      bank.http,
      initial: '/accounting',
      overrides: [
        bankFilePickerProvider.overrideWithValue(
          () async => (name: 'april.cod', bytes: Uint8List.fromList([48, 233])),
        ),
      ],
    );
    await tester.tap(find.text('Bank').first);
    await tester.pumpAndSettle();
  }

  testWidgets('the bank account comes before its first statement', (
    tester,
  ) async {
    final bank = _FakeBank([], accounts: 0);
    await open(tester, bank);
    expect(enabled(tester, key('acc-bank-import')), isFalse);
    await tester.tap(key('acc-bank-accounts'));
    await tester.pumpAndSettle();
    await tester.tap(key('acc-bank-account-new'));
    await tester.pumpAndSettle();
    expect(enabled(tester, key('acc-bank-account-save')), isFalse);
    await tester.enterText(key('acc-bank-iban'), 'BE68 5390 0754 7034');
    await tester.pumpAndSettle();
    await tester.tap(key('acc-bank-account-save'));
    await tester.pumpAndSettle();
    final sent =
        bank.http.bodies['POST /api/v1/accounting/bank-accounts']! as Map;
    // The only bank journal is filled in.
    expect(sent['journal_id'], 'jb');
    expect(sent['iban'], 'BE68 5390 0754 7034');
    await tester.tap(find.text('Close'));
    await tester.pumpAndSettle();
    expect(enabled(tester, key('acc-bank-import')), isTrue);
  });

  testWidgets('a statement is imported, confirmed and undone', (tester) async {
    final bank = _FakeBank([
      _bankLine(
        'm0',
        '100.00',
        proposal: _bankProposal('certain', 'reference', '100.00'),
      ),
      _bankLine(
        'm1',
        '40.00',
        proposal: _bankProposal('likely', 'invoice_number', '40.00'),
      ),
      _bankLine('m2', '-3.50'),
    ]);
    await open(tester, bank);
    await tester.tap(key('acc-bank-import'));
    await tester.pumpAndSettle();
    // The file is sent as it is.
    expect(bank.http.bodies['POST /api/v1/accounting/bank-statements'], [
      48,
      233,
    ]);
    expect(find.text('Statements imported: 1'), findsOneWidget);
    expect(
      find.text('A statement before this one is missing.'),
      findsOneWidget,
    );
    expect(find.textContaining('Balance 1'), findsOneWidget);
    expect(find.text('Certain (payment reference)'), findsOneWidget);
    expect(
      find.text('Check this (invoice number in the text)'),
      findsOneWidget,
    );
    expect(key('acc-bank-confirm-m2'), findsNothing);
    expect(key('acc-bank-delete'), findsOneWidget);

    await tester.tap(key('acc-bank-confirm-all'));
    await tester.pumpAndSettle();
    expect(find.text('Booked as BNK/2027/00000'), findsOneWidget);
    expect(
      bank.http.bodies['POST /api/v1/accounting/bank-statements/s1/confirm'],
      {
        'lines': [
          {
            'id': 'm0',
            'line_ids': ['1'],
          },
        ],
      },
    );
    expect(key('acc-bank-confirm-all'), findsNothing);
    expect(key('acc-bank-delete'), findsNothing);

    await tester.tap(key('acc-bank-confirm-m1'));
    await tester.pumpAndSettle();
    final sent =
        bank.http.bodies['POST /api/v1/accounting/bank-lines/m1/book']! as Map;
    final part = (sent['parts'] as List).single as Map;
    expect(part['amount'], '40.00');
    expect(part['partner_id'], 'c1');
    expect(part['line_ids'], ['1']);

    await tester.tap(key('acc-bank-undo-m0'));
    await tester.pumpAndSettle();
    await tester.tap(key('acc-bank-yes'));
    await tester.pumpAndSettle();
    expect(find.text('Booked as BNK/2027/00000'), findsNothing);
    expect(bank.http.bodies['POST /api/v1/accounting/bank-lines/m0/undo'], {
      'entry_id': 'e-m0',
    });
    await tester.tap(key('acc-bank-back'));
    await tester.pumpAndSettle();
    expect(find.text('2 of 3 to do'), findsOneWidget);
  });

  testWidgets('a movement is matched with an item and an account', (
    tester,
  ) async {
    final bank = _FakeBank([
      _bankLine('m0', '100.00'),
      _bankLine('m1', '38.00'),
      _bankLine('m2', '-3.50'),
    ])..imported = true;
    await open(tester, bank);
    await tester.tap(key('acc-bank-statement-s1'));
    await tester.pumpAndSettle();

    await tester.tap(key('acc-bank-match-m1'));
    await tester.pumpAndSettle();
    expect(enabled(tester, key('acc-bank-book')), isFalse);
    // Items of another partner replace the picked ones.
    await tester.tap(key('acc-bank-item-2'));
    await tester.tap(key('acc-bank-item-1'));
    await tester.pumpAndSettle();
    expect(enabled(tester, key('acc-bank-book')), isTrue);
    await tester.enterText(key('acc-bank-amount'), '40');
    await tester.pumpAndSettle();
    expect(key('acc-bank-rest'), findsOneWidget);
    expect(enabled(tester, key('acc-bank-book')), isFalse);
    await tester.enterText(
      find.descendant(
        of: key('acc-bank-account'),
        matching: find.byType(TextField),
      ),
      '600',
    );
    await tester.pumpAndSettle();
    await tester.tap(find.text('600000  Purchases').last);
    await tester.pumpAndSettle();
    await tester.tap(key('acc-bank-book'));
    await tester.pumpAndSettle();
    final sent =
        bank.http.bodies['POST /api/v1/accounting/bank-lines/m1/book']! as Map;
    final parts = (sent['parts'] as List).cast<Map<dynamic, dynamic>>();
    expect(parts, hasLength(2));
    expect(parts[0]['amount'], '40');
    expect(parts[0]['line_ids'], ['1']);
    expect(parts[0]['partner_id'], 'c1');
    expect(parts[1]['amount'], '-2');
    expect(parts[1]['account_id'], 'a2');

    // Money that went out, on an account alone.
    await tester.tap(key('acc-bank-match-m2'));
    await tester.pumpAndSettle();
    await tester.enterText(
      find.descendant(
        of: key('acc-bank-account'),
        matching: find.byType(TextField),
      ),
      '600',
    );
    await tester.pumpAndSettle();
    await tester.tap(find.text('600000  Purchases').last);
    await tester.enterText(key('acc-bank-label'), 'Costs');
    await tester.pumpAndSettle();
    await tester.tap(key('acc-bank-book'));
    await tester.pumpAndSettle();
    final costs =
        bank.http.bodies['POST /api/v1/accounting/bank-lines/m2/book']! as Map;
    final only = (costs['parts'] as List).single as Map;
    expect(only['amount'], '-3.5');
    expect(only['label'], 'Costs');
    expect(find.text('1 of 3 to do'), findsNothing);
    expect(find.text('Booked as BNK/2027/00002'), findsOneWidget);
  });

  testWidgets('a person says that a payment is the same', (tester) async {
    final bank = _FakeBank([
      _bankLine('m0', '100.00'),
      _bankLine('m1', '38.00', maybeDate: '2027-04-01'),
    ])..imported = true;
    await open(tester, bank);
    await tester.tap(key('acc-bank-statement-s1'));
    await tester.pumpAndSettle();
    expect(find.textContaining('Is it the same payment?'), findsOneWidget);
    expect(key('acc-bank-same-m0'), findsNothing);
    await tester.tap(key('acc-bank-same-m1'));
    await tester.pumpAndSettle();
    expect(
      bank.http.bodies['POST /api/v1/accounting/bank-lines/m1/duplicate'],
      {'duplicate_of': 'earlier'},
    );
    expect(find.textContaining('Nothing to do.'), findsOneWidget);
    expect(key('acc-bank-same-m1'), findsNothing);
  });

  testWidgets('the dialog stays while a movement is being booked', (
    tester,
  ) async {
    final bank = _FakeBank([
      _bankLine('m0', '100.00'),
      _bankLine('m1', '40.00'),
    ])..imported = true;
    final answer = Completer<Object?>();
    bank.http.routes['POST /api/v1/accounting/bank-lines/m1/book'] = (_) =>
        answer.future;
    await open(tester, bank);
    await tester.tap(key('acc-bank-statement-s1'));
    await tester.pumpAndSettle();
    await tester.tap(key('acc-bank-match-m1'));
    await tester.pumpAndSettle();
    await tester.tap(key('acc-bank-item-1'));
    await tester.pumpAndSettle();
    await tester.tap(key('acc-bank-book'));
    await tester.pump();
    // Neither beside the dialog nor with Cancel.
    await tester.tapAt(const Offset(4, 4));
    await tester.tap(find.text('Cancel'), warnIfMissed: false);
    await tester.pump(const Duration(seconds: 1));
    expect(key('acc-bank-book'), findsOneWidget);
    answer.complete(bank._book(1));
    await tester.pumpAndSettle();
    expect(key('acc-bank-book'), findsNothing);
    expect(find.text('Booked as BNK/2027/00001'), findsOneWidget);
  });

  testWidgets('an import does not change the statement that is deleted', (
    tester,
  ) async {
    final bank = _FakeBank([_bankLine('m0', '100.00')])..imported = true;
    final answer = Completer<Object?>();
    bank.http.routes['POST /api/v1/accounting/bank-statements'] = (_) =>
        answer.future;
    bank.http.routes['DELETE /api/v1/accounting/bank-statements/s1'] = (_) =>
        null;
    await open(tester, bank);
    await tester.tap(key('acc-bank-import'));
    await tester.pump();
    await tester.tap(key('acc-bank-statement-s1'));
    await tester.pumpAndSettle();
    await tester.tap(key('acc-bank-delete'));
    await tester.pumpAndSettle();
    answer.complete([
      {...bank.statement, 'id': 's2'},
    ]);
    await tester.pumpAndSettle();
    await tester.tap(key('acc-bank-yes'));
    await tester.pumpAndSettle();
    expect(bank.http.requests.where((r) => r.startsWith('DELETE')), [
      'DELETE /api/v1/accounting/bank-statements/s1',
    ]);
  });

  testWidgets('an amount that cannot be read is said', (tester) async {
    final bank = _FakeBank([
      _bankLine('m0', '100.00'),
      _bankLine('m1', '38.00'),
    ])..imported = true;
    await open(tester, bank);
    await tester.tap(key('acc-bank-statement-s1'));
    await tester.pumpAndSettle();
    await tester.tap(key('acc-bank-match-m1'));
    await tester.pumpAndSettle();
    await tester.tap(key('acc-bank-item-1'));
    await tester.pumpAndSettle();
    for (final wrong in ['1,234.56', '1.234,56', 'x', '-2', '']) {
      await tester.enterText(key('acc-bank-amount'), wrong);
      await tester.pumpAndSettle();
      expect(find.text('Enter a valid amount.'), findsOneWidget, reason: wrong);
      expect(enabled(tester, key('acc-bank-book')), isFalse, reason: wrong);
      expect(key('acc-bank-rest'), findsNothing, reason: wrong);
    }
    await tester.enterText(key('acc-bank-amount'), '38,00');
    await tester.pumpAndSettle();
    expect(enabled(tester, key('acc-bank-book')), isTrue);
  });

  testWidgets('nothing is booked while the dimensions are not known', (
    tester,
  ) async {
    final bank = _FakeBank([_bankLine('m0', '100.00')])..imported = true;
    bank.http.routes['GET /api/v1/accounting/analytic-dimensions'] = (_) =>
        const FakeStatus(500, {'error': 'x', 'message': 'no dimensions'});
    await open(tester, bank);
    await tester.tap(key('acc-bank-statement-s1'));
    await tester.pumpAndSettle();
    await tester.tap(key('acc-bank-match-m0'));
    await tester.pumpAndSettle();
    await tester.enterText(
      find.descendant(
        of: key('acc-bank-account'),
        matching: find.byType(TextField),
      ),
      '600',
    );
    await tester.pumpAndSettle();
    await tester.tap(find.text('600000  Purchases').last);
    await tester.pumpAndSettle();
    expect(find.textContaining('no dimensions'), findsOneWidget);
    expect(enabled(tester, key('acc-bank-book')), isFalse);
  });

  testWidgets('an account whose journal is off can be switched off', (
    tester,
  ) async {
    final bank = _FakeBank([])..journalActive = false;
    const put = 'PUT /api/v1/accounting/bank-accounts/b1';
    // Somebody else changed it first.
    bank.http.routes[put] = (_) {
      bank.version = 2;
      return const FakeStatus(409, {
        'error': 'x',
        'message': 'changed by somebody else',
      });
    };
    await open(tester, bank);
    await tester.tap(key('acc-bank-accounts'));
    await tester.pumpAndSettle();
    await tester.tap(key('acc-bank-account-new'));
    await tester.pumpAndSettle();
    expect(find.textContaining('There is no bank journal'), findsOneWidget);
    await tester.tap(find.text('Cancel'));
    await tester.pumpAndSettle();

    Future<void> switchOff() async {
      await tester.tap(key('acc-bank-account-b1'));
      await tester.pumpAndSettle();
      expect(
        find.textContaining('This journal is switched off'),
        findsOneWidget,
      );
      expect(enabled(tester, key('acc-bank-account-save')), isFalse);
      await tester.tap(key('acc-bank-account-active'));
      await tester.pumpAndSettle();
      await tester.tap(key('acc-bank-account-save'));
      await tester.pumpAndSettle();
      expect(key('acc-bank-account-save'), findsNothing);
    }

    await switchOff();
    bank.http.routes[put] = (_) =>
        ((bank.http.routes['GET /api/v1/accounting/bank-accounts']!)(null)!
                as List)
            .first;
    await switchOff();
    final sent = bank.http.bodies[put]! as Map;
    expect((sent['active'], sent['version']), (false, 2));
  });

  testWidgets('a discount is sent as it is seen, or not at all', (
    tester,
  ) async {
    final bank = _FakeBank([
      _bankLine('m0', '100.00'),
      _bankLine('m1', '38.00'),
    ])..imported = true;
    await open(tester, bank);
    await tester.tap(key('acc-bank-statement-s1'));
    await tester.pumpAndSettle();
    await tester.tap(key('acc-bank-match-m1'));
    await tester.pumpAndSettle();
    await tester.tap(key('acc-bank-item-1'));
    await tester.pumpAndSettle();
    // Text that is no amount is said, and keeps the movement from being booked without it.
    for (final wrong in ['1.234,34', 'x', '-2', '0,005']) {
      await tester.enterText(key('acc-bank-discount'), wrong);
      await tester.pumpAndSettle();
      expect(find.text('Enter a valid amount.'), findsOneWidget, reason: wrong);
      expect(enabled(tester, key('acc-bank-book')), isFalse, reason: wrong);
    }
    await tester.enterText(key('acc-bank-discount'), '2,00');
    await tester.pumpAndSettle();
    expect(enabled(tester, key('acc-bank-book')), isTrue);
    // It goes with the item it was typed for.
    String discount() =>
        tester.widget<TextField>(key('acc-bank-discount')).controller!.text;
    await tester.tap(key('acc-bank-item-2'));
    await tester.pumpAndSettle();
    expect(discount(), '');
    await tester.enterText(key('acc-bank-discount'), '1');
    await tester.tap(key('acc-bank-item-2'));
    await tester.pumpAndSettle();
    expect(key('acc-bank-discount'), findsNothing);
    await tester.tap(key('acc-bank-item-1'));
    await tester.pumpAndSettle();
    expect(discount(), '');
    await tester.enterText(key('acc-bank-discount'), '2,00');
    await tester.pumpAndSettle();
    await tester.tap(key('acc-bank-book'));
    await tester.pumpAndSettle();
    final sent =
        bank.http.bodies['POST /api/v1/accounting/bank-lines/m1/book']! as Map;
    expect(((sent['parts'] as List).single as Map)['discount'], '2');
  });

  testWidgets('an account that needs a cost centre gets one', (tester) async {
    final bank =
        _FakeBank([
            _bankLine('m0', '100.00'),
            _bankLine('m1', '38.00'),
            _bankLine('m2', '-3.50'),
          ])
          ..imported = true
          ..costCentres = true;
    await open(tester, bank);
    await tester.tap(key('acc-bank-statement-s1'));
    await tester.pumpAndSettle();
    await tester.tap(key('acc-bank-match-m2'));
    await tester.pumpAndSettle();
    await tester.enterText(
      find.descendant(
        of: key('acc-bank-account'),
        matching: find.byType(TextField),
      ),
      '600',
    );
    await tester.pumpAndSettle();
    await tester.tap(find.text('600000  Purchases').last);
    await tester.pumpAndSettle();
    expect(find.text('Cost centre *'), findsOneWidget);
    expect(enabled(tester, key('acc-bank-book')), isFalse);
    await tester.tap(key('acc-bank-analytic-CC'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('ADM  Administration').last);
    await tester.pumpAndSettle();
    await tester.tap(key('acc-bank-book'));
    await tester.pumpAndSettle();
    final sent =
        bank.http.bodies['POST /api/v1/accounting/bank-lines/m2/book']! as Map;
    expect(((sent['parts'] as List).single as Map)['analytics'], ['cc1']);
  });

  testWidgets('a movement of another statement is nothing to do', (
    tester,
  ) async {
    final bank = _FakeBank([
      _bankLine(
        'm0',
        '100.00',
        status: 'duplicate',
        duplicateDate: '2027-04-01',
      ),
    ])..imported = true;
    await open(tester, bank);
    expect(find.textContaining('1 also on another statement'), findsOneWidget);
    expect(find.text('Done'), findsOneWidget);
    await tester.tap(key('acc-bank-statement-s1'));
    await tester.pumpAndSettle();
    expect(
      find.text('Also on the statement of 01/04/2027. Nothing to do.'),
      findsOneWidget,
    );
    // Somebody who knows better can still book it, and the statement can go.
    expect(key('acc-bank-match-m0'), findsOneWidget);
    expect(key('acc-bank-delete'), findsOneWidget);
  });

  testWidgets('a payment of a payment run is booked with the run', (
    tester,
  ) async {
    Map<String, Object?> run(String confidence) => {
      'confidence': confidence,
      'reason': 'payment_run',
      'ledger_line_id': null,
      'entry_number': null,
      'parts': <Object>[],
      'payment_run': {
        'id': 'run1',
        'number': 'PAY2027-00012',
        'execution_date': '2027-04-02',
        'payment_count': 2,
      },
    };
    final bank = _FakeBank([
      _bankLine('m0', '-181.50', proposal: run('certain')),
      _bankLine('m1', '-60.00', proposal: run('likely')),
    ])..imported = true;
    await open(tester, bank);
    await tester.tap(key('acc-bank-statement-s1'));
    await tester.pumpAndSettle();
    expect(
      find.text('Certain (payment run PAY2027-00012, 2 transfers)'),
      findsOneWidget,
    );
    expect(
      find.text('Check this (payment run PAY2027-00012, 2 transfers)'),
      findsOneWidget,
    );

    // A certain run is confirmed with the statement, without items.
    await tester.tap(key('acc-bank-confirm-all'));
    await tester.pumpAndSettle();
    expect(
      bank.http.bodies['POST /api/v1/accounting/bank-statements/s1/confirm'],
      {
        'lines': [
          {'id': 'm0', 'line_ids': <Object>[], 'payment_run_id': 'run1'},
        ],
      },
    );
    // Another is booked with the run when a person confirms it.
    await tester.tap(key('acc-bank-confirm-m1'));
    await tester.pumpAndSettle();
    final sent =
        bank.http.bodies['POST /api/v1/accounting/bank-lines/m1/book']! as Map;
    expect(sent['payment_run_id'], 'run1');
    expect(sent['parts'], isEmpty);
  });
}

void agedTests() {
  Map<String, Object?> aged(String day, {String balance = '167.00'}) => {
    'day': day,
    'currency': 'EUR',
    'days': [30, 60, 90],
    'partners': [
      {
        'partner_type': 'customer',
        'partner_id': 'c1',
        'partner_name': 'Alpha',
        'not_due': '90.00',
        'overdue': ['-20.00', '30.00', '0', '0'],
        'total': '100.00',
      },
      {
        'partner_type': null,
        'partner_id': null,
        'partner_name': null,
        'not_due': '0',
        'overdue': ['0', '0', '67.00', '0'],
        'total': '67.00',
      },
    ],
    'not_due': '90.00',
    'overdue': ['-20.00', '30.00', '67.00', '0'],
    'total': '167.00',
    'accounts': [
      {
        'account_id': 'a1100',
        'code': '1100',
        'name': 'Trade receivables',
        'open': '167.00',
        'balance': balance,
      },
    ],
  };
  final item = {
    'line_id': 'l1',
    'entry_id': 'e1',
    'entry_number': 'SAL/2027/1',
    'entry_date': '2027-01-10',
    'reference': 'INV-1',
    'label': '',
    'account_id': 'a1100',
    'partner_type': 'customer',
    'partner_id': 'c1',
    'revaluation': false,
    'due_date': '2027-02-09',
    'amount': '100.00',
    'open': '30.00',
  };
  Map<String, Object? Function(Object?)> routes(List<String> perms) => {
    ..._routes(perms),
    'GET /api/v1/accounting/aged-balances': (_) => aged('2027-03-31'),
    'GET /api/v1/accounting/aged-balances/items': (_) => [item],
  };

  Future<void> open(WidgetTester tester, FakeHttp http) async {
    await _app(tester, http, initial: '/accounting');
    await tester.tap(find.text('Aged balances'));
    await tester.pumpAndSettle();
  }

  testWidgets('the aged balances show the columns and mail a statement', (
    tester,
  ) async {
    final http = FakeHttp({
      ...routes(_all),
      'GET /api/v1/accounting/customer-statements/c1': (_) => {
        'customer_id': 'c1',
        'customer_name': 'Alpha',
        'email': 'books@alpha.example',
        'language': 'en',
        'day': '2027-03-31',
        'currencies': <Object>[],
      },
      'POST /api/v1/accounting/customer-statements/c1/send': (_) => {
        'to': 'ann@alpha.example',
      },
    });
    await open(tester, http);
    for (final text in [
      'Not due',
      '1-30 days',
      '31-60 days',
      '61-90 days',
      '> 90 days',
      'Total (EUR)',
      'Alpha',
      'Without customer or supplier',
      'The total is the balance of 1100 Trade receivables on that day.',
    ]) {
      expect(find.text(text), findsOneWidget, reason: text);
    }
    await tester.tap(find.text('Alpha'));
    await tester.pumpAndSettle();
    expect(find.text('SAL/2027/1 · INV-1'), findsOneWidget);
    await tester.tap(find.byKey(const ValueKey('acc-statement-mail')));
    await tester.pumpAndSettle();
    expect(find.text('books@alpha.example'), findsOneWidget);
    await tester.enterText(
      find.byKey(const ValueKey('acc-statement-to')),
      'ann@alpha.example',
    );
    await tester.tap(find.byKey(const ValueKey('acc-statement-send')));
    await tester.pumpAndSettle();
    final sent =
        http.bodies['POST /api/v1/accounting/customer-statements/c1/send']!
            as Map;
    expect(sent['to'], 'ann@alpha.example');
    expect(
      find.text('The statement is on its way to ann@alpha.example.'),
      findsOneWidget,
    );
  });

  testWidgets('a balance that differs is said, and a reader cannot mail', (
    tester,
  ) async {
    final http = FakeHttp({
      ...routes(['accounting.read']),
      'GET /api/v1/accounting/aged-balances': (_) =>
          aged('2027-03-31', balance: '170.00'),
    });
    await open(tester, http);
    expect(find.textContaining('but the balance is'), findsOneWidget);
    await tester.tap(find.text('Alpha'));
    await tester.pumpAndSettle();
    expect(find.byKey(const ValueKey('acc-statement-pdf')), findsOneWidget);
    expect(find.byKey(const ValueKey('acc-statement-mail')), findsNothing);
  });

  testWidgets('a revaluation is booked as shown and can be undone', (
    tester,
  ) async {
    Map<String, Object?>? booked;
    final http = FakeHttp({
      ...routes(_all),
      'GET /api/v1/accounting/revaluations/preview': (_) => {
        'day': '2027-03-31',
        'currency': 'EUR',
        'balances': [
          {
            'account_id': 'a1100',
            'account_code': '1100',
            'account_name': 'Trade receivables',
            'currency': 'USD',
            'open': '200',
            'booked': '189.00',
            'rate': '0.95',
            'rate_date': '2027-03-30',
            'value': '190.00',
            'gain': '5.00',
            'loss': '4.00',
          },
        ],
        'gain': '5.00',
        'loss': '4.00',
        'booked_id': booked?['id'],
      },
      'GET /api/v1/accounting/revaluations': (_) => [?booked],
      'POST /api/v1/accounting/revaluations': (_) => booked = {
        'id': 'r1',
        'day': '2027-03-31',
        'entry_id': 'e5',
        'entry_number': 'GEN/2027/5',
        'reversal_id': 'e6',
        'gain': '5.00',
        'loss': '4.00',
        'rates': {'USD': '0.95'},
        'created_at': '2027-04-02T08:00:00Z',
        'undone_at': null,
      },
      'DELETE /api/v1/accounting/revaluations/r1': (_) {
        booked = null;
        return null;
      },
    });
    await open(tester, http);
    await tester.tap(find.byKey(const ValueKey('acc-revalue')));
    await tester.pumpAndSettle();
    expect(find.text('Gain 5 EUR, loss 4 EUR'), findsOneWidget);
    final book = find.byKey(const ValueKey('acc-revalue-book'));
    await tester.tap(book);
    await tester.pump();
    // It cannot be closed before the answer is there.
    final close = find.byKey(const ValueKey('acc-revalue-close'));
    expect(tester.widget<TextButton>(close).onPressed, isNull);
    await tester.pumpAndSettle();
    expect(tester.widget<TextButton>(close).onPressed, isNotNull);
    final sent = http.bodies['POST /api/v1/accounting/revaluations']! as Map;
    expect(sent['gain'], '5.00');
    expect(sent['loss'], '4.00');
    // Booked: not twice.
    expect(
      find.textContaining('This day is revalued already.'),
      findsOneWidget,
    );
    expect(tester.widget<FilledButton>(book).onPressed, isNull);
    await tester.tap(find.byKey(const ValueKey('acc-revalue-undo-r1')));
    await tester.pumpAndSettle();
    await tester.tap(find.byKey(const ValueKey('acc-revalue-undo-yes')));
    await tester.pumpAndSettle();
    expect(tester.widget<FilledButton>(book).onPressed, isNotNull);
  });
}

void reportTests() {
  final year = {
    'id': 'y1',
    'name': '2027',
    'start_date': '2027-01-01',
    'end_date': '2027-12-31',
    'periods': [
      for (final (n, end) in [(1, '01-31'), (2, '02-28')])
        {
          'id': 'p$n',
          'fiscal_year_id': 'y1',
          'number': n,
          'start_date': '2027-0$n-01',
          'end_date': '2027-$end',
          'status': 'open',
        },
    ],
  };
  Map<String, Object?> line(
    String code,
    String label,
    String type,
    List<String> amounts, [
    List<Object> accounts = const [],
  ]) => {
    'code': code,
    'label': label,
    'line_type': type,
    'level': type == 'accounts' ? 1 : 0,
    'amounts': amounts,
    'accounts': accounts,
  };
  final statement = {
    'kind': 'profit_loss',
    'layout_id': null,
    'layout_name': 'Generic',
    'fiscal_year_id': 'y1',
    'currency': 'EUR',
    'language': 'en',
    'columns': [
      {
        'from_date': '2027-01-01',
        'to_date': '2027-02-28',
        'column_type': 'period',
      },
    ],
    'lines': [
      line(
        'revenue',
        'Revenue',
        'accounts',
        ['1300.00'],
        [
          {
            'account_id': 'a1',
            'code': '4000',
            'name': 'Sales of goods',
            'amounts': ['1300.00'],
          },
        ],
      ),
      line('result', 'Result', 'total', ['1300.00']),
    ],
    'unassigned': <Object>[],
    'result': ['1300.00'],
  };
  Map<String, Object? Function(Object?)> routes() => {
    ..._routes(_all),
    'GET /api/v1/accounting/settings': (_) => {
      'mode': 'export',
      'lock_date': null,
      'automatic_posting': false,
      'automatic_depreciation': false,
      'country_code': 'BE',
    },
    'GET /api/v1/accounting/fiscal-years': (_) => [year],
    'GET /api/v1/accounting/report-layouts': (_) => <Object>[],
    'GET /api/v1/accounting/analytic-dimensions': (_) => <Object>[],
    'GET /api/v1/accounting/analytic-accounts': (_) => <Object>[],
    'GET /api/v1/accounting/reports/statement': (_) => statement,
    'GET /api/v1/accounting/reports/vat': (_) => {
      'fiscal_year_id': 'y1',
      'from_date': '2027-01-01',
      'to_date': '2027-12-31',
      'currency': 'EUR',
      'grids': [
        {
          'tag': '54',
          'debit': '0',
          'credit': '21.00',
          'balance': '-21.00',
          'line_count': 1,
        },
      ],
      'untagged': [
        {
          'account_id': 'a2100',
          'code': '2100',
          'name': 'VAT payable',
          'debit': '18.90',
          'credit': '0',
          'balance': '18.90',
          'line_count': 1,
        },
      ],
    },
    'GET /api/v1/accounting/reports/vat/lines': (_) => {
      'truncated': false,
      'lines': [
        {
          'line_id': 'l1',
          'entry_id': 'e1',
          'number': 'SAL/2027/00001',
          'entry_date': '2027-01-15',
          'reference': 'INV-1',
          'label': 'VAT 21%',
          'account_code': '2100',
          'account_name': 'VAT payable',
          'tax_code': 'S21',
          'debit': '0',
          'credit': '21.00',
        },
      ],
    },
  };

  Future<void> open(WidgetTester tester, FakeHttp http) async {
    await _app(tester, http, initial: '/accounting');
    await tester.tap(find.text('Financial reports'));
    await tester.pumpAndSettle();
  }

  testWidgets('the cash flow statement ends with the cash', (tester) async {
    final http = FakeHttp({
      ...routes(),
      'GET /api/v1/accounting/reports/statement': (_) => {
        ...statement,
        'kind': 'cash_flow',
        'lines': [
          line('result', 'Result', 'result_year', ['1300.00']),
          line(
            'cash_opening',
            'Cash at the start',
            'cash_opening',
            ['65.00'],
            [
              {
                'account_id': 'bank',
                'code': '1000',
                'name': 'Bank',
                'amounts': ['65.00'],
              },
            ],
          ),
          line(
            'cash_closing',
            'Cash at the end',
            'cash_closing',
            ['75.00'],
            [
              {
                'account_id': 'bank',
                'code': '1000',
                'name': 'Bank',
                'amounts': ['75.00'],
              },
            ],
          ),
        ],
      },
    });
    await open(tester, http);
    await tester.tap(find.byKey(const ValueKey('acc-report-cash_flow')));
    await tester.pumpAndSettle();
    expect(find.text('Cash at the end'), findsOneWidget);
    expect(find.text('1000  Bank'), findsNWidgets(2));
    // The statement starts with the result of the ledger, so it is not repeated below.
    expect(
      find.byKey(const ValueKey('acc-report-ledger-result')),
      findsNothing,
    );
    expect(
      find.byWidgetPredicate((w) => '${w.key}'.contains('acc-report-compare-')),
      findsOneWidget,
    );
  });

  testWidgets('the profit and loss account opens the ledger of an account', (
    tester,
  ) async {
    final http = FakeHttp({
      ...routes(),
      'GET /api/v1/accounting/accounts/a1/ledger': (_) => {
        'account_id': 'a1',
        'code': '4000',
        'name': 'Sales of goods',
        'opening': '0',
        'closing': '-1300.00',
        'truncated': false,
        'lines': <Object>[],
      },
    });
    await open(tester, http);
    expect(find.text('Revenue'), findsOneWidget);
    expect(find.text('Result'), findsOneWidget);
    expect(find.text('4000  Sales of goods'), findsOneWidget);
    await tester.tap(find.byKey(const ValueKey('acc-report-accounts')));
    await tester.pumpAndSettle();
    expect(find.text('4000  Sales of goods'), findsNothing);
    await tester.tap(find.byKey(const ValueKey('acc-report-accounts')));
    await tester.pumpAndSettle();
    await tester.tap(find.text('4000  Sales of goods'));
    await tester.pumpAndSettle();
    // The ledger opens with the days of the report.
    expect(find.textContaining('28/02/2027'), findsOneWidget);
    expect(find.textContaining('01/01/2027'), findsOneWidget);
  });

  testWidgets('an amount opens the ledger of its own column', (tester) async {
    final compared = {
      ...statement,
      'columns': [
        for (final y in [2027, 2026])
          {
            'from_date': '$y-01-01',
            'to_date': '$y-02-28',
            'column_type': 'period',
          },
      ],
      'lines': [
        line(
          'revenue',
          'Revenue',
          'accounts',
          ['1300.00', '800.00'],
          [
            {
              'account_id': 'a1',
              'code': '4000',
              'name': 'Sales of goods',
              'amounts': ['1300.00', '799.00'],
            },
          ],
        ),
      ],
      'result': ['580.00', '-100.00'],
    };
    final http = FakeHttp({
      ...routes(),
      'GET /api/v1/accounting/reports/statement': (_) => compared,
      'GET /api/v1/accounting/accounts/a1/ledger': (_) => {
        'account_id': 'a1',
        'code': '4000',
        'name': 'Sales of goods',
        'opening': '0',
        'closing': '-799.00',
        'truncated': false,
        'lines': <Object>[],
      },
    });
    await open(tester, http);
    // The result of the ledger is next to what the layout adds up.
    expect(find.text('Result in the ledger'), findsOneWidget);
    expect(find.text('580'), findsOneWidget);
    await tester.tap(find.text('799'));
    await tester.pumpAndSettle();
    expect(find.textContaining('28/02/2026'), findsOneWidget);
    expect(find.textContaining('01/01/2026'), findsOneWidget);
    final asked =
        http.queries[http.requests.lastIndexOf(
          'GET /api/v1/accounting/accounts/a1/ledger',
        )];
    expect('${asked['from']}', startsWith('2026-01-01'));
    expect('${asked['to']}', startsWith('2026-02-28'));
  });

  testWidgets(
    'the note on the ledger is there while an account can be opened',
    (tester) async {
      var unassigned = <Object>[
        {
          'account_id': 'a9',
          'code': '7999',
          'name': 'Odd costs',
          'amounts': ['-5.00'],
        },
      ];
      final http = FakeHttp({
        ...routes(),
        'GET /api/v1/accounting/analytic-dimensions': (_) => [
          {'id': 'd1', 'code': 'CC', 'name': 'Cost centre', 'active': true},
        ],
        'GET /api/v1/accounting/analytic-accounts': (_) => [
          for (final (code, name) in [('ADM', 'Office'), ('OPS', 'Workshop')])
            {
              'id': code,
              'dimension_id': 'd1',
              'dimension_code': 'CC',
              'code': code,
              'name': name,
              'active': true,
            },
        ],
        'GET /api/v1/accounting/reports/statement': (_) => {
          ...statement,
          'unassigned': unassigned,
        },
      });
      await open(tester, http);
      final note = find.textContaining('not only those of the analytic value');
      expect(note, findsNothing);
      Future<void> choose(String value) async {
        // The key ends with what is chosen now.
        await tester.tap(
          find.byWidgetPredicate(
            (w) => '${w.key}'.contains('acc-report-analytic-'),
          ),
        );
        await tester.pumpAndSettle();
        await tester.tap(find.text(value).last);
        await tester.pumpAndSettle();
      }

      await choose('ADM Office');
      expect(note, findsOneWidget);
      // Without the accounts of the lines, those outside the layout can still be opened.
      await tester.tap(find.byKey(const ValueKey('acc-report-accounts')));
      await tester.pumpAndSettle();
      expect(find.textContaining('Odd costs'), findsOneWidget);
      expect(note, findsOneWidget);
      unassigned = [];
      await choose('OPS Workshop');
      expect(note, findsNothing);
    },
  );

  testWidgets('VAT shows the grids, what has none, and the lines behind', (
    tester,
  ) async {
    await open(tester, FakeHttp(routes()));
    await tester.tap(find.byKey(const ValueKey('acc-report-vat')));
    await tester.pumpAndSettle();
    expect(find.text('54'), findsOneWidget);
    expect(find.text('2100  VAT payable'), findsOneWidget);
    await tester.tap(find.text('54'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('SAL/2027/00001 · INV-1 · VAT 21%'));
    await tester.pumpAndSettle();
    expect(find.byType(EntryScreen), findsOneWidget);
  });

  testWidgets('a Belgian company sees its VAT return and what to correct', (
    tester,
  ) async {
    var amount = '100.00';
    final http = FakeHttp({
      ...routes(),
      'GET /api/v1/accounting/reports/belgian-vat-return/intervat': (_) =>
          FakeStatus(422, {
            'error': 'validation',
            'message': 'No VAT to pay out.',
          }),
      'GET /api/v1/accounting/reports/belgian-vat-return': (_) => {
        'fiscal_year_id': 'y1',
        'from_date': '2027-01-01',
        'to_date': '2027-12-31',
        'currency': 'EUR',
        'grids': [
          {'grid': '03', 'name': 'Sales at 21%', 'amount': amount},
          {'grid': '54', 'name': 'VAT on sales', 'amount': '21.00'},
          {'grid': '71', 'name': 'VAT to pay', 'amount': '21.00'},
        ],
        'due': '21.00',
        'deductible': '0',
        'balance': '21.00',
        'problems': [
          {'code': 'period', 'message': 'Choose one month.'},
        ],
      },
      'GET /api/v1/accounting/reports/belgian-vat-return/lines': (_) => {
        'truncated': false,
        'lines': [
          {
            'entry_id': 'e1',
            'number': 'SAL/2027/00001',
            'entry_date': '2027-01-15',
            'reference': 'INV-1',
            'memo': 'Alpha',
            'amount': '100.00',
          },
        ],
      },
    });
    await open(tester, http);
    await tester.tap(
      find.byKey(const ValueKey('acc-report-belgian_vat_return')),
    );
    await tester.pumpAndSettle();
    expect(find.text('Choose one month.'), findsOneWidget);
    expect(find.text('VAT to pay'), findsOneWidget);
    // The file for Intervat says what the figures do not; a refusal is shown.
    await tester.tap(find.byKey(const ValueKey('acc-report-intervat')));
    await tester.pumpAndSettle();
    await tester.tap(find.byKey(const ValueKey('acc-intervat-refund')));
    await tester.enterText(
      find.byKey(const ValueKey('acc-intervat-replaces')),
      ' 1-0403170701-123456 ',
    );
    await tester.tap(find.byKey(const ValueKey('acc-intervat-make')));
    await tester.pumpAndSettle();
    final asked =
        http.queries[http.requests.indexOf(
          'GET /api/v1/accounting/reports/belgian-vat-return/intervat',
        )];
    expect(asked['refund'], true);
    expect(asked['replaces'], '1-0403170701-123456');
    expect(asked.containsKey('no_client_listing'), isFalse);
    expect(find.text('No VAT to pay out.'), findsOneWidget);
    await tester.tap(find.text('Sales at 21%'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('SAL/2027/00001 · INV-1 · Alpha'));
    await tester.pumpAndSettle();
    expect(find.byType(EntryScreen), findsOneWidget);
    // The entry may have been reversed there: the report reads its figures again.
    amount = '90.00';
    await tester.pageBack();
    await tester.pumpAndSettle();
    expect(find.text('90'), findsOneWidget);
  });

  testWidgets('a Belgian company sees its two listings', (tester) async {
    var asked = 0;
    final http = FakeHttp({
      ...routes(),
      'GET /api/v1/accounting/belgian-client-listing': (_) => {
        'year': 2026 + 0 * asked++,
        'currency': 'EUR',
        'lines': [
          {
            'customer_id': 'c1',
            'name': 'Alpha',
            'vat_number': 'BE0403170701',
            'turnover': '1000.00',
            'vat': '210.00',
          },
        ],
        'turnover': '1000.00',
        'vat': '210.00',
        'problems': [
          {'code': 'no_number', 'message': 'Without a number: Beta.'},
        ],
      },
      'GET /api/v1/accounting/belgian-intra-eu-listing': (_) => {
        'from_date': '2027-01-01',
        'to_date': '2027-01-31',
        'currency': 'EUR',
        'lines': [
          {
            'customer_id': 'c2',
            'name': 'Gamma',
            'vat_number': 'DE136695976',
            'code': 'L',
            'corrects': '2026-12',
            'amount': '-50.00',
          },
        ],
        'total': '-50.00',
        'problems': <Object>[],
      },
    });
    await open(tester, http);
    await tester.tap(
      find.byKey(const ValueKey('acc-report-belgian_client_listing')),
    );
    await tester.pumpAndSettle();
    expect(find.text('BE0403170701'), findsOneWidget);
    expect(find.text('Without a number: Beta.'), findsOneWidget);
    // It is of a calendar year, not of fiscal periods.
    expect(find.text('Calendar year'), findsOneWidget);
    expect(find.text('From period'), findsNothing);
    // Back from the tab of a customer it is read again: the VAT number may have changed.
    final workspace = ProviderScope.containerOf(
      tester.element(find.text('BE0403170701')),
    ).read(workspaceProvider.notifier);
    final before = asked;
    workspace.open('/customers/c1');
    await tester.pump();
    workspace.focusHome();
    await tester.pumpAndSettle();
    expect(asked, before + 1);
    await tester.tap(
      find.byKey(const ValueKey('acc-report-belgian_intra_eu_listing')),
    );
    await tester.pumpAndSettle();
    expect(find.text('DE136695976'), findsOneWidget);
    expect(find.text('2026-12'), findsOneWidget);
    expect(find.text('From period'), findsOneWidget);
    await tester.tap(find.byKey(const ValueKey('acc-report-intervat')));
    await tester.pumpAndSettle();
    expect(find.byKey(const ValueKey('acc-intervat-replaces')), findsOneWidget);
    // Only the VAT return asks for money back.
    expect(find.byKey(const ValueKey('acc-intervat-refund')), findsNothing);
  });

  testWidgets('a company elsewhere has no Belgian VAT return', (tester) async {
    final http = FakeHttp({
      ...routes(),
      'GET /api/v1/accounting/settings': (_) => {
        'mode': 'export',
        'lock_date': null,
        'automatic_posting': false,
        'automatic_depreciation': false,
        'country_code': 'NL',
      },
    });
    await open(tester, http);
    expect(find.byKey(const ValueKey('acc-report-vat')), findsOneWidget);
    expect(
      find.byKey(const ValueKey('acc-report-belgian_vat_return')),
      findsNothing,
    );
    expect(
      find.byKey(const ValueKey('acc-report-belgian_client_listing')),
      findsNothing,
    );
  });

  testWidgets('the general ledger is only a file', (tester) async {
    await open(tester, FakeHttp(routes()));
    await tester.tap(find.byKey(const ValueKey('acc-report-general_ledger')));
    await tester.pumpAndSettle();
    expect(find.textContaining('This report can be long'), findsOneWidget);
    expect(find.byKey(const ValueKey('acc-report-file-pdf')), findsOneWidget);
    expect(find.byKey(const ValueKey('acc-report-accounts')), findsNothing);
  });
}

Map<String, Object?> _asset({
  String status = 'draft',
  String name = 'Lathe',
  int months = 0,
}) => {
  'id': 'as1',
  'number': 'FA2027-00001',
  'name': name,
  'notes': '',
  'category_id': 'c1',
  'category_name': 'Machines',
  'status': status,
  'value': '1200.00',
  'salvage_value': '0.00',
  'start_date': '2027-01-01',
  'method': 'declining_balance',
  'life_months': 24,
  'declining_rate': '40',
  'proration': 'day',
  'prior_depreciation': '0.00',
  'prior_until': null,
  'source_type': null,
  'source_id': null,
  'source_line_id': null,
  'from_account_id': 'a2',
  'acquisition_entry_id': status == 'active' ? 'e1' : null,
  'depreciated': '${months * 40}.00',
  'book_value': '${1200 - months * 40}.00',
  'depreciated_until': null,
  'asset_account_id': 'a1',
  'depreciation_account_id': 'a1',
  'expense_account_id': 'a2',
  'version': 3,
  'analytics': <Object>[],
  'posted': [
    for (var m = 1; m <= months; m++)
      {
        'id': 'd$m',
        'month_end': '2027-0$m-28',
        'amount': '40.00',
        'entry_id': 'e$m',
        'entry_number': 'GEN/2027/000$m',
        'entry_date': '2027-0$m-28',
      },
  ],
  'disposal': status == 'disposed'
      ? {
          'id': 'x1',
          'disposed_on': '2027-03-10',
          'proceeds': '500.00',
          'book_value': '600.00',
          'result': '-100.00',
          'entry_id': 'e9',
          'entry_number': 'GEN/2027/0009',
        }
      : null,
  'planned': [
    {'month_end': '2027-09-30', 'amount': '40.00', 'book_value': '1160.00'},
  ],
};

void assetTests() {
  const category = {
    'id': 'c1',
    'name': 'Machines',
    'asset_account_id': 'a1',
    'depreciation_account_id': 'a1',
    'expense_account_id': 'a2',
    'method': 'declining_balance',
    'life_months': 24,
    'declining_rate': '40',
    'proration': 'day',
    'active': true,
    'version': 1,
  };
  Map<String, Object? Function(Object?)> routes(
    List<String> perms, {
    Map<String, Object?> Function()? asset,
  }) => {
    ..._routes(perms),
    'GET /api/v1/accounting/asset-categories': (_) => [category],
    'GET /api/v1/accounting/analytic-dimensions': (_) => <Object>[],
    'GET /api/v1/accounting/analytic-accounts': (_) => <Object>[],
    'GET /api/v1/accounting/assets': (_) => {
      'total': 1,
      'items': [(asset ?? _asset)()],
    },
    'GET /api/v1/accounting/assets/as1': (_) => (asset ?? _asset)(),
  };
  Future<void> openRegister(WidgetTester tester, FakeHttp http) async {
    await _app(tester, http, initial: '/accounting');
    await tester.tap(find.text('Fixed assets'));
    await tester.pumpAndSettle();
  }

  testWidgets('a new asset takes the terms of its category', (tester) async {
    final http = FakeHttp({
      ...routes(_all),
      'POST /api/v1/accounting/assets': (_) => _asset(),
    });
    await openRegister(tester, http);
    expect(find.text('FA2027-00001'), findsOneWidget);
    await tester.tap(find.text('New asset'));
    await tester.pumpAndSettle();
    final save = find.byKey(const ValueKey('acc-asset-save'));
    await tester.enterText(
      find.byKey(const ValueKey('acc-asset-name')),
      'Lathe',
    );
    await tester.enterText(
      find.byKey(const ValueKey('acc-asset-value')),
      '1200',
    );
    await tester.pumpAndSettle();
    // Not without a category.
    expect(tester.widget<FilledButton>(save).onPressed, isNull);
    await tester.tap(find.byKey(const ValueKey('acc-asset-category')));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Machines').last);
    await tester.pumpAndSettle();
    // An amount that cannot be read is not dropped.
    final salvage = find.byKey(const ValueKey('acc-asset-salvage'));
    await tester.enterText(salvage, 'x');
    await tester.pumpAndSettle();
    expect(tester.widget<FilledButton>(save).onPressed, isNull);
    await tester.enterText(salvage, '');
    await tester.pumpAndSettle();
    await tester.tap(save);
    await tester.pumpAndSettle();
    final sent = http.bodies['POST /api/v1/accounting/assets']! as Map;
    expect(sent['category_id'], 'c1');
    expect(sent['method'], 'declining_balance');
    expect(sent['life_months'], 24);
    expect(sent['declining_rate'], '40');
    expect(sent['proration'], 'day');
    expect(sent['salvage_value'], '0');
    // It opens on its own screen.
    expect(find.byType(AssetScreen), findsOneWidget);
  });

  testWidgets('an asset is activated and its last month undone', (
    tester,
  ) async {
    var asset = _asset();
    final http = FakeHttp({
      ...routes(_all, asset: () => asset),
      'POST /api/v1/accounting/assets/as1/activate': (_) =>
          asset = _asset(status: 'active', months: 2),
      'POST /api/v1/accounting/assets/as1/undo-depreciation': (_) =>
          asset = _asset(status: 'active', months: 1),
    });
    await _app(tester, http, initial: '/accounting/assets/as1');
    await tester.tap(find.byKey(const ValueKey('acc-asset-activate')));
    await tester.pumpAndSettle();
    await tester.tap(find.byKey(const ValueKey('acc-asset-ask-yes')));
    await tester.pumpAndSettle();
    final sent =
        http.bodies['POST /api/v1/accounting/assets/as1/activate']! as Map;
    expect(sent['version'], 3);
    expect(find.text('GEN/2027/0002'), findsOneWidget);
    // With depreciation it is not taken back to draft or deleted.
    expect(find.byKey(const ValueKey('acc-asset-to-draft')), findsNothing);
    expect(find.byKey(const ValueKey('acc-asset-delete')), findsNothing);
    await tester.tap(find.byKey(const ValueKey('acc-asset-undo')));
    await tester.pumpAndSettle();
    expect(find.textContaining('28/02/2027'), findsWidgets);
    await tester.tap(find.byKey(const ValueKey('acc-asset-ask-yes')));
    await tester.pumpAndSettle();
    expect(find.text('GEN/2027/0002'), findsNothing);
    expect(find.text('GEN/2027/0001'), findsOneWidget);
  });

  testWidgets('an asset is sold with its loss, and that is undone', (
    tester,
  ) async {
    var asset = _asset(status: 'active', months: 2);
    late final FakeHttp http;
    http = FakeHttp({
      ...routes(_all, asset: () => asset),
      'GET /api/v1/accounting/assets/as1/disposal': (_) {
        final proceeds = http.queries.last['proceeds'];
        return {
          'depreciation': '20.00',
          'book_value': '600.00',
          'result': proceeds == '500' ? '-100.00' : '-600.00',
        };
      },
      'POST /api/v1/accounting/assets/as1/disposal': (_) =>
          asset = _asset(status: 'disposed', months: 2),
      'POST /api/v1/accounting/assets/as1/undo-disposal': (_) =>
          asset = _asset(status: 'active', months: 2),
    });
    await _app(tester, http, initial: '/accounting/assets/as1');
    await tester.tap(find.byKey(const ValueKey('acc-asset-dispose')));
    await tester.pumpAndSettle();
    final save = find.byKey(const ValueKey('acc-disposal-save'));
    // Thrown away needs no account; a price does.
    expect(tester.widget<FilledButton>(save).onPressed, isNotNull);
    final price = find.byKey(const ValueKey('acc-disposal-proceeds'));
    await tester.enterText(price, 'x');
    await tester.pumpAndSettle();
    expect(tester.widget<FilledButton>(save).onPressed, isNull);
    await tester.enterText(price, '500');
    await tester.pumpAndSettle();
    expect(tester.widget<FilledButton>(save).onPressed, isNull);
    final account = find.byKey(const ValueKey('acc-disposal-account'));
    await tester.enterText(
      find.descendant(of: account, matching: find.byType(TextField)),
      '550000',
    );
    await tester.pumpAndSettle();
    await tester.testTextInput.receiveAction(TextInputAction.done);
    await tester.pumpAndSettle();
    await tester.tap(save);
    await tester.pumpAndSettle();
    final sent =
        http.bodies['POST /api/v1/accounting/assets/as1/disposal']! as Map;
    expect(sent['proceeds'], '500');
    expect(sent['proceeds_account_id'], isNotNull);
    expect(sent['version'], 3);

    // Nothing but undoing is left.
    expect(find.text('Sold or disposed of'), findsOneWidget);
    for (final key in ['dispose', 'edit', 'undo', 'to-draft']) {
      expect(find.byKey(ValueKey('acc-asset-$key')), findsNothing);
    }
    await tester.tap(find.byKey(const ValueKey('acc-asset-undo-disposal')));
    await tester.pumpAndSettle();
    await tester.tap(find.byKey(const ValueKey('acc-asset-ask-yes')));
    await tester.pumpAndSettle();
    expect(find.byKey(const ValueKey('acc-asset-dispose')), findsOneWidget);
  });

  testWidgets('a reader sees an asset without its actions', (tester) async {
    final http = FakeHttp(routes(['accounting.read']));
    await _app(tester, http, initial: '/accounting/assets/as1');
    expect(find.textContaining('Lathe'), findsOneWidget);
    for (final key in ['activate', 'edit', 'delete', 'dispose']) {
      expect(find.byKey(ValueKey('acc-asset-$key')), findsNothing);
    }
  });

  testWidgets('the depreciation is posted until nothing is left', (
    tester,
  ) async {
    var runs = 0;
    var automatic = false;
    final http = FakeHttp({
      ...routes(_all),
      'GET /api/v1/accounting/depreciation': (_) => {
        'through': '2027-03-31',
        'due': [
          if (runs == 0)
            {
              'asset_id': 'as1',
              'number': 'FA2027-00001',
              'name': 'Lathe',
              'months': 3,
              'until': '2027-03-31',
              'amount': '120.00',
            },
        ],
        'amount': runs == 0 ? '120.00' : '0',
        'automatic': automatic,
        'automatic_problem': '',
      },
      'POST /api/v1/accounting/depreciation': (_) {
        runs++;
        return {
          'posted': runs == 1 ? 2 : 1,
          'amount': '40.00',
          'more': runs == 1,
          'problems': [
            if (runs == 2)
              {
                'asset_id': 'as2',
                'number': 'FA2027-00002',
                'message': 'the account is not active',
              },
          ],
        };
      },
      'PUT /api/v1/accounting/settings': (_) {
        automatic = true;
        return {
          'mode': 'native',
          'lock_date': null,
          'automatic_posting': false,
          'automatic_depreciation': true,
          'country_code': 'BE',
        };
      },
    });
    await openRegister(tester, http);
    await tester.tap(find.byKey(const ValueKey('acc-asset-depreciation')));
    await tester.pumpAndSettle();
    expect(find.text('Total: 120'), findsOneWidget);
    expect(find.text('3 months'), findsOneWidget);
    final post = find.byKey(const ValueKey('acc-depreciation-post'));
    await tester.tap(post);
    await tester.pumpAndSettle();
    expect(runs, 2);
    expect(find.text('3 entries posted'), findsOneWidget);
    expect(
      find.text('FA2027-00002: the account is not active'),
      findsOneWidget,
    );
    expect(tester.widget<FilledButton>(post).onPressed, isNull);
    final toggle = find.byKey(const ValueKey('acc-depreciation-automatic'));
    await tester.tap(toggle);
    await tester.pumpAndSettle();
    expect(tester.widget<SwitchListTile>(toggle).value, isTrue);
    // Only the switch is sent.
    final sent = http.bodies['PUT /api/v1/accounting/settings']! as Map;
    expect(sent['automatic_depreciation'], true);
    expect(sent['mode'], isNull);
  });
}
