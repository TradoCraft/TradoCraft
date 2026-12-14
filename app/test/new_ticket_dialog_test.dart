import 'dart:async';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:tradocraft_app/app/api.dart';
import 'package:tradocraft_app/features/helpdesk/tickets_page.dart';
import 'package:tradocraft_app/l10n/app_localizations.dart';

import 'fake_http.dart';

void main() {
  testWidgets('Create sends one ticket however often it is pressed', (
    tester,
  ) async {
    final gate = Completer<void>();
    final http = FakeHttp({
      'GET /api/v1/me': (_) => meJson(['helpdesk.read', 'helpdesk.write']),
      'POST /api/v1/tickets': (_) async {
        await gate.future;
        return const FakeStatus(422, {
          'error': 'validation',
          'message': 'subject required',
        });
      },
    });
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
          home: const Scaffold(body: NewTicketDialog()),
        ),
      ),
    );
    await tester.pumpAndSettle();
    final create = find.widgetWithText(FilledButton, 'Create');
    await tester.tap(create);
    await tester.pump();
    await tester.tap(create);
    await tester.pump();
    gate.complete();
    await tester.pumpAndSettle();
    expect(
      http.requests.where((r) => r == 'POST /api/v1/tickets'),
      hasLength(1),
    );
    // After a refusal the button works again.
    expect(find.textContaining('subject required'), findsOneWidget);
    expect(tester.widget<FilledButton>(create).onPressed, isNotNull);
  });
}
