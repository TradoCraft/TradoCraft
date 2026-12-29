import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';
import 'package:tradocraft_app/app/api.dart';
import 'package:tradocraft_app/features/mrp/forecasts_page.dart';
import 'package:tradocraft_app/l10n/app_localizations.dart';

import 'fake_http.dart';

Map<String, Object?> _forecast(
  String id, {
  String start = '2027-01-01',
  String end = '2027-01-31',
}) => {
  'id': id,
  'product_id': 'p1',
  'product_code': 'FRAME-A',
  'product_name': 'Frame',
  'period_start': start,
  'period_end': end,
  'quantity': '1200.0000',
  'sold': '40.0000',
  'remaining': '1160.0000',
  'notes': '',
};

Map<String, Object?> _product({String? cost}) => {
  'id': 'p1',
  'code': 'FRAME-A',
  'name': 'Frame assembly',
  'description': '',
  'unit': 'pcs',
  'product_type': 'manufactured',
  'vat_rate': '21',
  'tracking': 'none',
  'family_id': null,
  'family_code': null,
  ...pricingFlags('list'),
  'active': true,
  'standard_cost': cost,
  'reorder_min': '5',
  'reorder_max': null,
  'lead_time_days': 14,
  'barcodes': [
    {'code': '5412345678908', 'uom_code': null},
  ],
};

FakeHttp _server({List<String> permissions = const ['purchasing.write']}) =>
    FakeHttp({
      'GET /api/v1/me': (_) => meJson(permissions),
      'GET /api/v1/mrp/forecasts': (_) => [
        _forecast('a'),
        _forecast('b', start: '2027-02-01', end: '2027-02-07'),
      ],
      'POST /api/v1/mrp/forecasts': (_) => <Object?>[],
      'PUT /api/v1/mrp/forecasts/a': (_) => _forecast('a'),
      'DELETE /api/v1/mrp/forecasts/a': (_) => null,
      'GET /api/v1/products': (_) => {
        'total': 1,
        'items': [
          {..._product(), 'id': 'p1', 'code': 'FRAME-A', 'name': 'Frame'},
        ],
      },
    });

Future<void> _pump(WidgetTester tester, FakeHttp http) async {
  tester.view.physicalSize = const Size(1200, 900);
  tester.view.devicePixelRatio = 1;
  addTearDown(tester.view.reset);
  await tester.pumpWidget(
    ProviderScope(
      overrides: [dioProvider.overrideWithValue(fakeDio(http))],
      child: MaterialApp.router(
        routerConfig: GoRouter(
          routes: [
            GoRoute(path: '/', builder: (_, _) => const ForecastsPage()),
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

Finder _key(String k) => find.byKey(ValueKey(k));

void main() {
  testWidgets('lists what is expected and what was ordered', (tester) async {
    final http = _server(permissions: const ['production.read']);
    await _pump(tester, http);
    expect(find.text('FRAME-A · Frame'), findsNWidgets(2));
    expect(
      find.text('January 2027 · Ordered: 40 · Still expected: 1.160'),
      findsOneWidget,
    );
    expect(find.textContaining('01/02/2027 – 07/02/2027'), findsOneWidget);
    // Only to read.
    expect(_key('forecast-new'), findsNothing);
    expect(_key('forecast-delete-a'), findsNothing);
    await tester.tap(_key('forecast-a'));
    await tester.pumpAndSettle();
    expect(find.byType(AlertDialog), findsNothing);
    // The periods that are over are asked for.
    await tester.tap(_key('forecast-past'));
    await tester.pumpAndSettle();
    expect(http.queries.last['past'], true);
  });

  testWidgets('enters the same quantity for months in a row', (tester) async {
    final http = _server();
    await _pump(tester, http);
    await tester.tap(_key('forecast-new'));
    await tester.pumpAndSettle();
    await tester.tap(_key('forecast-save'));
    await tester.pumpAndSettle();
    expect(find.textContaining('Choose a product'), findsOneWidget);

    await tester.enterText(find.byType(TextField).first, 'FRAME');
    await tester.pumpAndSettle(const Duration(seconds: 1));
    await tester.tap(find.text('FRAME-A · Frame').last);
    await tester.pumpAndSettle();
    await tester.enterText(_key('forecast-count'), '3');
    await tester.enterText(_key('forecast-quantity'), '12,5');
    await tester.tap(_key('forecast-save'));
    await tester.pumpAndSettle();
    expect(find.byType(AlertDialog), findsNothing);

    final body = http.bodies['POST /api/v1/mrp/forecasts'] as Map;
    expect(body['product_id'], 'p1');
    final periods = (body['periods'] as List).cast<Map<String, dynamic>>();
    expect(periods.map((p) => p['quantity']), ['12.5', '12.5', '12.5']);
    final now = DateTime.now();
    for (var n = 0; n < 3; n++) {
      expect(
        DateTime.parse(periods[n]['period_start'] as String),
        DateTime.utc(now.year, now.month + n),
      );
      // The day before the next one starts.
      expect(
        DateTime.parse(periods[n]['period_end'] as String),
        DateTime.utc(now.year, now.month + n + 1, 0),
      );
    }
  });

  testWidgets('enters weeks from Monday to Sunday', (tester) async {
    final http = _server();
    await _pump(tester, http);
    await tester.tap(_key('forecast-new'));
    await tester.pumpAndSettle();
    await tester.enterText(find.byType(TextField).first, 'FRAME');
    await tester.pumpAndSettle(const Duration(seconds: 1));
    await tester.tap(find.text('FRAME-A · Frame').last);
    await tester.pumpAndSettle();
    await tester.tap(find.text('Per week'));
    await tester.pumpAndSettle();
    await tester.enterText(_key('forecast-quantity'), '4');
    await tester.tap(_key('forecast-save'));
    await tester.pumpAndSettle();
    final body = http.bodies['POST /api/v1/mrp/forecasts'] as Map;
    final p = (body['periods'] as List).single as Map<String, dynamic>;
    final start = DateTime.parse(p['period_start'] as String);
    expect(start.weekday, DateTime.monday);
    expect(
      DateTime.parse(p['period_end'] as String),
      start.add(const Duration(days: 6)),
    );
  });

  testWidgets('changes and removes a forecast; a refusal is shown', (
    tester,
  ) async {
    final http = _server();
    await _pump(tester, http);
    await tester.tap(_key('forecast-a'));
    await tester.pumpAndSettle();
    await tester.enterText(_key('forecast-quantity'), '0');
    await tester.tap(_key('forecast-save'));
    await tester.pumpAndSettle();
    expect(find.text('Enter a quantity above 0.'), findsOneWidget);
    await tester.enterText(_key('forecast-quantity'), '900');
    http.routes['PUT /api/v1/mrp/forecasts/a'] = (_) =>
        FakeStatus(409, {'error': 'conflict', 'message': 'Already planned'});
    await tester.tap(_key('forecast-save'));
    await tester.pumpAndSettle();
    expect(find.text('Already planned'), findsOneWidget);
    http.routes['PUT /api/v1/mrp/forecasts/a'] = (_) => _forecast('a');
    await tester.tap(_key('forecast-save'));
    await tester.pumpAndSettle();
    expect(find.byType(AlertDialog), findsNothing);
    final body = http.bodies['PUT /api/v1/mrp/forecasts/a'] as Map;
    expect(body['quantity'], '900');
    expect(body['period_start'], startsWith('2027-01-01'));

    http.routes['GET /api/v1/mrp/forecasts'] = (_) => <Object?>[];
    await tester.tap(_key('forecast-delete-a'));
    await tester.pumpAndSettle();
    expect(find.text('No forecasts yet.'), findsOneWidget);
  });

  test('a proposal names the period of a forecast', () {
    expect(forecastPegPeriod('2027-01-01/2027-01-31', 'en'), 'January 2027');
    expect(forecastPegPeriod('odd', 'en'), 'odd');
  });
}
