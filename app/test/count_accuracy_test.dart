import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:tradocraft_app/app/api.dart';
import 'package:tradocraft_app/features/inventory/count_accuracy_page.dart';
import 'package:tradocraft_app/l10n/app_localizations.dart';

import 'fake_http.dart';

void main() {
  Map<String, Object?> figures(int counted, int correct, {String? missing}) => {
    'counted': counted,
    'correct': correct,
    'recounted': 1,
    'surplus': missing == null ? null : '0',
    'shortage': missing,
  };

  Map<String, Object?> report({int counted = 2000, String? missing}) => {
    'from': '2027-01-01',
    'to': '2027-12-31',
    'total': figures(counted, counted == 0 ? 0 : 1999, missing: missing),
    'classes': [
      {'name': 'A', 'figures': figures(4, 3, missing: missing)},
    ],
    'months': [
      {'name': '2027-02', 'figures': figures(4, 3, missing: missing)},
    ],
    'products': [
      {
        'product_id': 'p1',
        'product_code': 'FRAME',
        'product_name': 'Frame',
        'figures': figures(4, 3, missing: missing),
      },
    ],
  };

  Future<FakeHttp> pump(WidgetTester tester, Map<String, Object?> body) async {
    tester.view.physicalSize = const Size(900, 1400);
    tester.view.devicePixelRatio = 1;
    addTearDown(tester.view.reset);
    final http = FakeHttp({
      'GET /api/v1/me': (_) => meJson(const ['inventory.read']),
      'GET /api/v1/inventory/warehouses': (_) => <Object?>[],
      'GET /api/v1/inventory/count-accuracy': (_) => body,
    });
    await tester.pumpWidget(
      ProviderScope(
        overrides: [dioProvider.overrideWithValue(fakeDio(http))],
        child: const MaterialApp(
          localizationsDelegates: AppLocalizations.localizationsDelegates,
          supportedLocales: AppLocalizations.supportedLocales,
          home: CountAccuracyPage(),
        ),
      ),
    );
    await tester.pumpAndSettle();
    return http;
  }

  testWidgets('the accuracy is shown in total, by class, month and product', (
    tester,
  ) async {
    await pump(tester, report(missing: '110.04'));
    // One wrong line of 2,000 is not 100 %.
    expect(find.text('99,9% right'), findsOneWidget);
    expect(find.text('75% right'), findsNWidgets(3));
    expect(find.textContaining('missing € 110,04'), findsNWidgets(4));
    expect(find.byKey(const ValueKey('accuracy-class-A')), findsOneWidget);
    expect(
      find.byKey(const ValueKey('accuracy-month-2027-02')),
      findsOneWidget,
    );
    expect(find.byKey(const ValueKey('accuracy-product-p1')), findsOneWidget);
  });

  testWidgets('without costs only the lines are shown; the period can change', (
    tester,
  ) async {
    final http = await pump(tester, report());
    expect(find.textContaining('missing'), findsNothing);
    await tester.tap(find.byKey(const ValueKey('accuracy-months')));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Last month').last);
    await tester.pumpAndSettle();
    final q = http.queries.last;
    final from = DateTime.parse('${q['from']}');
    final to = DateTime.parse('${q['to']}');
    // The server takes the day out of this; its own test sends the same form.
    expect('${q['to']}', endsWith('T00:00:00.000'));
    expect(to.difference(from).inDays, inInclusiveRange(28, 31));
  });

  testWidgets('a period without counts says so', (tester) async {
    await pump(tester, report(counted: 0));
    expect(find.text('Nothing was counted in this period.'), findsOneWidget);
  });
}
