import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';
import 'package:tradocraft_app/app/api.dart';
import 'package:tradocraft_app/features/accounting/fiscal_years_page.dart';
import 'package:tradocraft_app/l10n/app_localizations.dart';

import 'fake_http.dart';

const _all = ['accounting.read', 'accounting.post', 'accounting.admin'];

/// A year of two months: open, closed or locked.
Map<String, Object?> _year(
  String status, {
  Map<int, String> months = const {},
}) => {
  'id': 'y1',
  'name': '2026',
  'start_date': '2026-01-01',
  'end_date': '2026-02-28',
  'closed_at': status == 'open' ? null : '2027-01-05T00:00:00Z',
  'closing_entry_id': status == 'open' ? null : 'e1',
  'closing_entry_number': status == 'open' ? null : 'CLS/2026/00001',
  'result': status == 'open' ? null : '-50.00',
  'periods': [
    for (final (n, end) in [(1, '01-31'), (2, '02-28')])
      {
        'id': 'p$n',
        'fiscal_year_id': 'y1',
        'number': n,
        'start_date': '2026-0$n-01',
        'end_date': '2026-$end',
        'status': months[n] ?? status,
      },
  ],
};

Map<String, Object?> _preview({
  List<Object> problems = const [],
  String result = '-50.00',
}) => {
  'fiscal_year_id': 'y1',
  'currency': 'EUR',
  'income': '100.00',
  'expenses': '150.00',
  'result': result,
  'account_id': 'a1',
  'account_code': '3100',
  'account_name': 'Retained earnings',
  'lines': <Object>[],
  'problems': problems,
  'warnings': [
    {'code': 'posting_off', 'message': 'server text'},
    {'code': 'something_new', 'message': 'A newer warning'},
  ],
};

Future<FakeHttp> _page(
  WidgetTester tester, {
  required Map<String, Object?> Function() year,
  List<String> perms = _all,
  String mode = 'book_of_record',
  Map<String, Object? Function(Object?)> more = const {},
}) async {
  tester.view.physicalSize = const Size(1200, 1400);
  tester.view.devicePixelRatio = 1;
  addTearDown(tester.view.reset);
  Map<String, Object?> settings(Object? _) => {
    'mode': mode,
    'lock_date': null,
    'automatic_posting': true,
    'automatic_depreciation': false,
    'country_code': 'BE',
    'depreciation_problem': '',
  };
  final http = FakeHttp({
    'GET /api/v1/me': (_) => meJson(perms),
    'GET /api/v1/accounting/settings': settings,
    'PUT /api/v1/accounting/settings': settings,
    'GET /api/v1/accounting/fiscal-years': (_) => [year()],
    ...more,
  });
  await tester.pumpWidget(
    ProviderScope(
      overrides: [dioProvider.overrideWithValue(fakeDio(http))],
      child: MaterialApp.router(
        locale: const Locale('en'),
        localizationsDelegates: AppLocalizations.localizationsDelegates,
        supportedLocales: AppLocalizations.supportedLocales,
        routerConfig: GoRouter(
          routes: [
            GoRoute(
              path: '/',
              builder: (_, _) => const Scaffold(body: FiscalYearsPage()),
            ),
            GoRoute(
              path: '/accounting/entries/:id',
              builder: (_, s) => Text('entry ${s.pathParameters['id']}'),
            ),
          ],
        ),
      ),
    ),
  );
  await tester.pumpAndSettle();
  return http;
}

Finder _key(String key) => find.byKey(ValueKey(key));

Future<void> _tap(WidgetTester tester, String key) async {
  await tester.tap(_key(key));
  await tester.pumpAndSettle();
}

Future<void> _open(WidgetTester tester) async {
  await tester.tap(find.textContaining(RegExp('^2026 · ')));
  await tester.pumpAndSettle();
}

void main() {
  const close = 'POST /api/v1/accounting/fiscal-years/y1/close';
  const preview = 'GET /api/v1/accounting/fiscal-years/y1/close-preview';

  testWidgets('a year is closed with the result that was shown', (
    tester,
  ) async {
    var status = 'open';
    final http = await _page(
      tester,
      year: () => _year(status),
      more: {
        preview: (_) => _preview(),
        close: (_) {
          status = 'closed';
          return _year(status);
        },
      },
    );
    await _open(tester);
    await _tap(tester, 'acc-year-close-y1');
    expect(
      tester.widget<Text>(_key('acc-year-close-result')).data,
      'Loss of € 50,00 to 3100 Retained earnings',
    );
    expect(find.textContaining('Automatic posting is off'), findsOneWidget);
    // One this version of the app does not know yet.
    expect(find.text('A newer warning'), findsOneWidget);
    await _tap(tester, 'acc-year-close-yes');
    expect(http.bodies[close], {'result': '-50.00'});
    expect(find.text('2026 · Closed'), findsOneWidget);
    expect(_key('acc-year-close-y1'), findsNothing);
    // Its months open again with the year only.
    expect(_key('acc-period-reopen-p1'), findsNothing);
    await _tap(tester, 'acc-year-entry-y1');
    expect(find.text('entry e1'), findsOneWidget);
  });

  testWidgets('a problem keeps the year open, and a refusal shows it again', (
    tester,
  ) async {
    var problems = <Object>[
      {'code': 'drafts', 'message': 'server text'},
    ];
    var result = '-50.00';
    final http = await _page(
      tester,
      year: () => _year('open'),
      more: {
        preview: (_) => _preview(problems: problems, result: result),
        close: (_) {
          result = '10.00';
          return const FakeStatus(409, {
            'error': 'conflict',
            'message': 'the result changed',
          });
        },
      },
    );
    await _open(tester);
    await _tap(tester, 'acc-year-close-y1');
    expect(_key('acc-year-issue-drafts'), findsOneWidget);
    expect(
      tester.widget<FilledButton>(_key('acc-year-close-yes')).onPressed,
      isNull,
    );
    await tester.tap(find.text('Cancel'));
    await tester.pumpAndSettle();
    problems = [];
    await _tap(tester, 'acc-year-close-y1');
    await _tap(tester, 'acc-year-close-yes');
    expect(http.requests.where((r) => r == preview), hasLength(3));
    expect(find.textContaining('Profit of € 10,00'), findsOneWidget);
  });

  testWidgets('a closed year is reopened or locked after a question', (
    tester,
  ) async {
    var status = 'closed';
    // Reopening the year leaves its months closed.
    var months = {1: 'closed', 2: 'closed'};
    Object? change(String to) {
      status = to;
      return _year(to);
    }

    final http = await _page(
      tester,
      year: () => _year(status, months: months),
      more: {
        'POST /api/v1/accounting/fiscal-years/y1/reopen': (_) => change('open'),
        'POST /api/v1/accounting/fiscal-years/y1/lock': (_) => change('locked'),
        for (final n in [1, 2])
          'POST /api/v1/accounting/periods/p$n/reopen': (_) {
            months = {...months, n: 'open'};
            return (_year('open')['periods']! as List)[n - 1];
          },
        'POST /api/v1/accounting/periods/p2/close': (_) =>
            (_year('closed')['periods']! as List).last,
      },
    );
    await _open(tester);
    await _tap(tester, 'acc-year-reopen-y1');
    await _tap(tester, 'acc-year-ask-yes');
    expect(find.text('2026 · Open'), findsOneWidget);
    expect(_key('acc-period-close-p2'), findsNothing);
    await _tap(tester, 'acc-period-reopen-p1');
    await _tap(tester, 'acc-period-reopen-p2');
    await _tap(tester, 'acc-period-close-p2');
    expect(
      http.requests,
      containsAll([
        'POST /api/v1/accounting/periods/p1/reopen',
        'POST /api/v1/accounting/periods/p2/close',
      ]),
    );

    status = 'closed';
    months = {};
    await _tap(tester, 'acc-period-close-p2');
    await _tap(tester, 'acc-year-lock-y1');
    await _tap(tester, 'acc-year-ask-yes');
    expect(find.text('2026 · Locked'), findsOneWidget);
    expect(_key('acc-year-reopen-y1'), findsNothing);
    expect(_key('acc-year-lock-y1'), findsNothing);
  });

  testWidgets('the switch for the official ledger asks first', (tester) async {
    final http = await _page(tester, year: () => _year('open'), mode: 'export');
    await _tap(tester, 'acc-book-of-record');
    await _tap(tester, 'acc-year-ask-yes');
    expect(
      http.bodies['PUT /api/v1/accounting/settings'],
      containsPair('mode', 'book_of_record'),
    );
  });

  testWidgets('who may only read the books changes nothing', (tester) async {
    await _page(
      tester,
      year: () => _year('open'),
      perms: const ['accounting.read'],
    );
    await _open(tester);
    expect(_key('acc-period-p1'), findsOneWidget);
    for (final key in [
      'acc-year-create',
      'acc-year-close-y1',
      'acc-period-close-p1',
    ]) {
      expect(_key(key), findsNothing, reason: key);
    }
    expect(
      tester.widget<SwitchListTile>(_key('acc-book-of-record')).onChanged,
      isNull,
    );
  });
}
