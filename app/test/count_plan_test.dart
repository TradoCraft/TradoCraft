import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';
import 'package:tradocraft_app/app/api.dart';
import 'package:tradocraft_app/features/inventory/count_plan_page.dart';
import 'package:tradocraft_app/l10n/app_localizations.dart';

import 'fake_http.dart';

void main() {
  late bool configured;
  late int due;
  String? open;
  String? fixed;
  late int total;
  late int answers;

  setUp(() {
    configured = true;
    due = 3;
    open = null;
    fixed = null;
    total = 1;
    answers = 0;
  });

  Map<String, Object?> plan() => {
    'warehouse_id': 'w1',
    'configured': configured,
    'active': configured,
    'period_months': 12,
    'a_share': '80.00',
    'b_share': '95.00',
    'a_days': 30,
    'b_days': 90,
    'c_days': 365,
    'tolerance_percent': '5.00',
    'tolerance_value': '100.00',
    'classified_on': configured ? '2027-03-01' : null,
    'classes': [
      if (configured)
        for (final (c, value) in [('A', '900'), ('B', null), ('C', null)])
          {
            'class': c,
            'products': 1,
            'places': 4,
            'due': c == 'A' ? due : 0,
            'per_day': 1,
            'value': value,
          },
    ],
    'older_share': '12.5',
    'unknown_products': configured ? 1 : 0,
    'open_count_id': open,
    'open_count_number': open == null ? null : 'CNT-2027-00007',
  };

  FakeHttp server({
    List<String> rights = const [
      'inventory.read',
      'inventory.write',
      'inventory.admin',
    ],
  }) => FakeHttp({
    'GET /api/v1/me': (_) => meJson(rights),
    'GET /api/v1/inventory/warehouses': (_) => [
      {
        'id': 'w1',
        'code': 'WH1',
        'name': 'Main',
        'kind': 'warehouse',
        'assigned_user_id': null,
        'assigned_user_name': null,
        'active': true,
        'locations': <Object?>[],
      },
    ],
    'GET /api/v1/inventory/count-plans/w1': (_) => plan(),
    'PUT /api/v1/inventory/count-plans/w1': (_) {
      configured = true;
      return plan();
    },
    'POST /api/v1/inventory/count-plans/w1/counts': (_) => const FakeStatus(
      409,
      {'error': 'conflict', 'message': 'Someone was first.'},
    ),
    'GET /api/v1/inventory/count-plans/w1/products': (_) => {
      'items': [
        {
          // Every page holds another product when there are more.
          'product_id': total == 1 ? 'p1' : 'p${++answers}',
          'product_code': 'FRAME',
          'product_name': 'Frame',
          'unit': 'pcs',
          'class': fixed ?? 'C',
          'computed_class': 'C',
          'fixed_class': fixed,
          'value': null,
          'older_value': null,
          'unknown_quantity': '3.0000',
        },
      ],
      'total': total,
    },
    'PUT /api/v1/inventory/count-plans/w1/products/p1': (b) {
      fixed = (b! as Map)['class'] as String?;
      return null;
    },
  });

  Future<void> pump(WidgetTester tester, FakeHttp http) async {
    tester.view.physicalSize = const Size(900, 1800);
    tester.view.devicePixelRatio = 1;
    addTearDown(tester.view.reset);
    await tester.pumpWidget(
      ProviderScope(
        overrides: [dioProvider.overrideWithValue(fakeDio(http))],
        child: MaterialApp.router(
          localizationsDelegates: AppLocalizations.localizationsDelegates,
          supportedLocales: AppLocalizations.supportedLocales,
          routerConfig: GoRouter(
            routes: [
              GoRoute(path: '/', builder: (_, _) => const CountPlanPage()),
              GoRoute(
                path: '/stock/counts/:id',
                builder: (_, s) => Text('count ${s.pathParameters['id']}'),
              ),
            ],
          ),
        ),
      ),
    );
    await tester.pumpAndSettle();
  }

  testWidgets('an administrator sets up the plan', (tester) async {
    configured = false;
    final http = server();
    await pump(tester, http);
    expect(
      find.text('No counts are planned for this warehouse yet.'),
      findsOneWidget,
    );
    expect(find.byKey(const ValueKey('plan-now')), findsNothing);
    await tester.tap(find.byKey(const ValueKey('plan-settings')));
    await tester.pumpAndSettle();
    // Class A cannot reach further than class B.
    await tester.enterText(find.byKey(const ValueKey('plan-a-share')), '96');
    await tester.tap(find.byKey(const ValueKey('plan-save')));
    await tester.pumpAndSettle();
    expect(find.textContaining('class A is lower'), findsOneWidget);
    await tester.enterText(find.byKey(const ValueKey('plan-a-share')), '70,5');
    await tester.enterText(find.byKey(const ValueKey('plan-days-A')), '14');
    final percent = find.byKey(const ValueKey('plan-tolerance-percent'));
    await tester.ensureVisible(percent);
    await tester.enterText(percent, '101');
    await tester.enterText(
      find.byKey(const ValueKey('plan-tolerance-value')),
      '',
    );
    await tester.tap(find.byKey(const ValueKey('plan-save')));
    await tester.pumpAndSettle();
    expect(find.textContaining('a percentage up to 100'), findsOneWidget);
    await tester.enterText(percent, '2,5%');
    await tester.tap(find.byKey(const ValueKey('plan-save')));
    await tester.pumpAndSettle();
    final body = http.bodies['PUT /api/v1/inventory/count-plans/w1']! as Map;
    expect(body['active'], true);
    expect(body['a_share'], '70.5');
    expect(body['b_share'], '95');
    expect(body['tolerance_percent'], '2.5');
    expect(body['tolerance_value'], isNull);
    expect((body['a_days'], body['c_days']), (14, 365));
    expect(find.byKey(const ValueKey('plan-class-A')), findsOneWidget);
  });

  testWidgets('the classes show how far they are', (tester) async {
    await pump(tester, server());
    expect(find.textContaining('used: € 900,00'), findsOneWidget);
    expect(
      find.text('3 of 4 places due · 1 per working day · every 30 days'),
      findsOneWidget,
    );
    expect(find.textContaining('12,5% of the value'), findsOneWidget);
    expect(find.byKey(const ValueKey('plan-unknown')), findsOneWidget);
    expect(
      find.textContaining('used without a known cost: 3 pcs'),
      findsOneWidget,
    );
  });

  testWidgets('a class can be set by hand', (tester) async {
    await pump(tester, server());
    await tester.tap(find.byKey(const ValueKey('plan-class-of-p1')));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Class A').last);
    await tester.pumpAndSettle();
    expect(fixed, 'A');
    await tester.tap(find.byKey(const ValueKey('plan-class-of-p1')));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Automatic (C)').last);
    await tester.pumpAndSettle();
    expect(fixed, isNull);
  });

  testWidgets('a refusal is shown, and the open count is offered', (
    tester,
  ) async {
    await pump(tester, server());
    open = 'k7';
    await tester.tap(find.byKey(const ValueKey('plan-now')));
    await tester.pumpAndSettle();
    expect(find.text('Someone was first.'), findsOneWidget);
    expect(find.byKey(const ValueKey('plan-now')), findsNothing);
    await tester.tap(find.byKey(const ValueKey('plan-open')));
    await tester.pumpAndSettle();
    expect(find.text('count k7'), findsOneWidget);
  });

  testWidgets('nothing is made when nothing is due, and a reader only looks', (
    tester,
  ) async {
    due = 0;
    await pump(
      tester,
      server(rights: const ['inventory.read', 'inventory.write']),
    );
    final button = tester.widget<OutlinedButton>(
      find.byKey(const ValueKey('plan-now')),
    );
    expect(button.onPressed, isNull);
    expect(find.byKey(const ValueKey('plan-settings')), findsNothing);
    expect(find.byKey(const ValueKey('plan-class-of-p1')), findsNothing);
  });

  testWidgets('more products are those of the search that is shown', (
    tester,
  ) async {
    total = 3;
    final http = server();
    await pump(tester, http);
    // Typed, not searched for yet.
    await tester.enterText(find.byKey(const ValueKey('plan-search')), 'bolt');
    await tester.tap(find.text('Load more'));
    await tester.pumpAndSettle();
    expect(http.queries.last['q'], isNull);
    expect(http.queries.last['offset'], 1);
    await tester.showKeyboard(find.byKey(const ValueKey('plan-search')));
    await tester.testTextInput.receiveAction(TextInputAction.search);
    await tester.pumpAndSettle();
    expect(http.queries.last['q'], 'bolt');
    expect(http.queries.last['offset'], 0);
    await tester.tap(find.text('Load more'));
    await tester.pumpAndSettle();
    expect(http.queries.last['q'], 'bolt');
    expect(http.queries.last['offset'], 1);
  });
}
