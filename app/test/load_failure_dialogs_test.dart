import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:tradocraft_app/app/api.dart';
import 'package:tradocraft_app/features/customers/rebates_dialog.dart';
import 'package:tradocraft_app/features/products/serials_tab.dart';
import 'package:tradocraft_app/l10n/app_localizations.dart';

import 'fake_http.dart';

Future<void> _pump(WidgetTester tester, FakeHttp http, Widget dialog) async {
  await tester.pumpWidget(
    ProviderScope(
      overrides: [dioProvider.overrideWithValue(fakeDio(http))],
      child: MaterialApp(
        locale: const Locale('en'),
        localizationsDelegates: [
          AppLocalizations.delegate,
          ...GlobalMaterialLocalizations.delegates,
        ],
        supportedLocales: AppLocalizations.supportedLocales,
        home: Scaffold(body: dialog),
      ),
    ),
  );
  await tester.pumpAndSettle();
}

const _down = FakeStatus(500, {'error': 'internal', 'message': 'down'});

void main() {
  testWidgets('a rebate list that cannot be read offers a retry', (
    tester,
  ) async {
    var fail = true;
    final http = FakeHttp({
      'GET /api/v1/me': (_) => meJson(['rebates.read']),
      'GET /api/v1/customers/c2/rebates': (_) => fail ? _down : <Object?>[],
    });
    await _pump(
      tester,
      http,
      RebatesDialog(customer: Customer.fromJson(customerJson())),
    );
    expect(find.byType(LinearProgressIndicator), findsNothing);
    expect(find.textContaining('down'), findsOneWidget);
    fail = false;
    await tester.tap(find.text('Retry'));
    await tester.pumpAndSettle();
    expect(find.textContaining('down'), findsNothing);
    expect(find.text('Retry'), findsNothing);
  });

  testWidgets('a serial unit that cannot be read offers a retry', (
    tester,
  ) async {
    final http = FakeHttp({
      'GET /api/v1/me': (_) => meJson(['serials.read']),
      'GET /api/v1/serials/s1': (_) => _down,
    });
    await _pump(tester, http, const SerialUnitDialog(id: 's1'));
    expect(find.byType(CircularProgressIndicator), findsNothing);
    expect(find.textContaining('down'), findsOneWidget);
    expect(find.text('Retry'), findsOneWidget);
  });
}
