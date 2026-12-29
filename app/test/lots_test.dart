import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';
import 'package:tradocraft_app/app/api.dart';
import 'package:tradocraft_app/features/inventory/lots_page.dart';
import 'package:tradocraft_app/l10n/app_localizations.dart';

import 'fake_http.dart';

typedef Json = Map<String, Object?>;

const _base = '/api/v1/inventory/lots';

void main() {
  late String status;
  late String reserved;
  late List<Json> history;
  late List<Json> rules;
  late List<Object?> sent;
  Object? stock;

  setUp(() {
    status = 'available';
    reserved = '0';
    history = [];
    rules = [];
    sent = [];
    stock = null;
  });

  Json lot() => {
    'id': 'l1',
    'product_id': 'p1',
    'product_code': 'BOLT',
    'product_name': 'Bolt',
    'unit': 'pcs',
    'lot_number': 'L-7',
    'expiry_date': null,
    'notes': '',
    'on_hand': '10',
    'reserved': reserved,
    'status': status,
    'status_reason': status == 'available' ? '' : 'rust',
  };
  Json detail() => {'lot': lot(), 'history': history};

  Future<FakeHttp> pump(
    WidgetTester tester,
    Widget home, {
    List<String> rights = const [
      'inventory.read',
      'inventory.write',
      'inventory.admin',
      'purchasing.read',
    ],
    Object? Function()? onSet,
    Size size = const Size(1200, 900),
  }) async {
    final http = FakeHttp({
      'GET /api/v1/me': (_) => meJson(rights),
      'GET $_base/page': (_) => {
        'items': [lot()],
        'total': 1,
      },
      'GET $_base/l1': (_) => detail(),
      'GET /api/v1/inventory/stock': (_) =>
          stock ?? {'items': <Object>[], 'total': 0},
      'PUT $_base/l1/status': (b) {
        sent.add(b);
        if (onSet != null) return onSet();
        status = (b! as Map)['to'] as String;
        history = [
          {
            'id': 'h1',
            'from_status': (b as Map)['from'],
            'to_status': status,
            'reason': b['reason'],
            'changed_by_name': 'Ann',
            'changed_at': '2026-12-28T10:00:00Z',
          },
        ];
        return detail();
      },
      'GET /api/v1/inventory/quarantine-rules': (_) => rules,
      'DELETE /api/v1/inventory/quarantine-rules/r1': (_) {
        rules = [];
        return null;
      },
    });
    tester.view.physicalSize = size;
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
              GoRoute(
                path: '/',
                builder: (_, _) => Scaffold(body: home),
              ),
            ],
          ),
        ),
      ),
    );
    await tester.pumpAndSettle();
    return http;
  }

  Future<void> tap(WidgetTester tester, String key) async {
    await tester.tap(find.byKey(ValueKey(key)));
    await tester.pumpAndSettle();
  }

  testWidgets('the list shows lots in stock and filters on the status', (
    tester,
  ) async {
    status = 'blocked';
    final http = await pump(tester, const LotsPage());
    expect(find.text('L-7'), findsOneWidget);
    expect(find.text('rust'), findsOneWidget);
    await tap(tester, 'lot-status-filter');
    await tester.tap(find.text('In quarantine').last);
    await tester.pumpAndSettle();
    final last = http.requests.lastIndexOf('GET $_base/page');
    expect(http.queries[last]['status'], 'quarantine');
    expect(http.queries[last]['in_stock'].toString(), 'true');
  });

  testWidgets('stopping a lot asks for a reason', (tester) async {
    await pump(
      tester,
      const LotScreen(id: 'l1'),
      rights: const ['inventory.read', 'inventory.write'],
      size: const Size(420, 1200),
    );
    expect(find.byKey(const ValueKey('lot-release')), findsNothing);
    await tap(tester, 'lot-quarantine');
    await tap(tester, 'lot-confirm');
    expect(find.text('Give a reason.'), findsOneWidget);
    expect(sent, isEmpty);
    await tester.enterText(find.byKey(const ValueKey('lot-reason')), ' rust ');
    await tap(tester, 'lot-confirm');
    expect(sent.single, {
      'from': 'available',
      'to': 'quarantine',
      'reason': 'rust',
    });
    expect(find.text('In quarantine · rust'), findsOneWidget);
    // Whoever only handles stock can go on to block it, not release it.
    expect(find.byKey(const ValueKey('lot-block')), findsOneWidget);
    expect(find.byKey(const ValueKey('lot-release')), findsNothing);
    expect(
      find.text('An inventory administrator can release it.'),
      findsOneWidget,
    );
  });

  testWidgets('an administrator releases a lot without a reason', (
    tester,
  ) async {
    status = 'quarantine';
    reserved = '6';
    await pump(tester, const LotScreen(id: 'l1'));
    expect(find.byKey(const ValueKey('lot-reserved')), findsOneWidget);
    await tap(tester, 'lot-release');
    await tap(tester, 'lot-confirm');
    expect((sent.single! as Map)['to'], 'available');
    expect(find.byKey(const ValueKey('lot-release')), findsNothing);
    expect(find.byKey(const ValueKey('lot-reserved')), findsNothing);
  });

  testWidgets('a status that changed meanwhile is shown', (tester) async {
    status = 'quarantine';
    await pump(
      tester,
      const LotScreen(id: 'l1'),
      onSet: () {
        status = 'blocked';
        return const FakeStatus(409, {
          'error': 'conflict',
          'message': 'the status of the lot changed meanwhile',
        });
      },
    );
    await tap(tester, 'lot-release');
    await tap(tester, 'lot-confirm');
    expect(find.textContaining('changed meanwhile'), findsOneWidget);
    expect(find.widgetWithText(Chip, 'Blocked'), findsOneWidget);
  });

  testWidgets('the new status is shown when the places cannot be read', (
    tester,
  ) async {
    await pump(tester, const LotScreen(id: 'l1'));
    stock = const FakeStatus(500, {'error': 'internal', 'message': 'no'});
    await tap(tester, 'lot-block');
    await tester.enterText(find.byKey(const ValueKey('lot-reason')), 'rust');
    await tap(tester, 'lot-confirm');
    expect(find.widgetWithText(Chip, 'Blocked'), findsOneWidget);
    expect(find.byKey(const ValueKey('lot-block')), findsNothing);
  });

  testWidgets('the list follows a change made in another tab', (tester) async {
    await pump(tester, const LotsPage());
    expect(find.text('rust'), findsNothing);
    status = 'blocked';
    ProviderScope.containerOf(tester.element(find.byType(LotsPage)))
        .read(lotChangesProvider.notifier)
        .add();
    await tester.pumpAndSettle();
    expect(find.text('rust'), findsOneWidget);
  });

  testWidgets('rules are shown to everybody and removed by an administrator', (
    tester,
  ) async {
    rules = [
      {
        'id': 'r1',
        'product_id': 'p1',
        'product_code': 'BOLT',
        'product_name': 'Bolt',
        'supplier_id': null,
        'supplier_name': null,
      },
    ];
    await pump(tester, const LotRulesPage());
    expect(find.text('BOLT · Bolt'), findsOneWidget);
    await tap(tester, 'lot-rule-delete-r1');
    expect(find.text('No lot starts in quarantine.'), findsOneWidget);
  });
}
