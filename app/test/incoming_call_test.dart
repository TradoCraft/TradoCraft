import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:tradocraft_app/app/api.dart';
import 'package:tradocraft_app/features/helpdesk/call_dialogs.dart';
import 'package:tradocraft_app/features/helpdesk/incoming_call_page.dart';
import 'package:tradocraft_app/l10n/app_localizations.dart';

import 'fake_http.dart';

Map<String, Object?> _ticket() => {
  'id': 't1',
  'number': 'T2026-00009',
  'subject': 'Pump is noisy',
  'status': 'open',
  'priority': 'normal',
  'category': 'service',
  'language': 'nl',
  'customer_id': 'c2',
  'customer_name': 'Bêta Industrie SA',
  'contact_id': 'p1',
  'contact_name': 'Luc Claes',
  'contact_email': 'luc.claes@beta.example',
  'internal': false,
  'article_count': 3,
  'created_at': '2026-11-06T10:00:00Z',
  'updated_at': '2026-11-06T10:00:00Z',
  ...ticketExtras(),
};

const _match = {
  'id': 'c2',
  'code': 'C0002',
  'name': 'Bêta Industrie SA',
  'language': 'fr',
  'matched_on': 'phone',
};

Future<FakeHttp> _pump(
  WidgetTester tester,
  Map<String, Object? Function(Object?)> routes, {
  String phone = '+32478000044',
}) async {
  tester.view.physicalSize = const Size(1200, 1000);
  tester.view.devicePixelRatio = 1;
  addTearDown(tester.view.reset);
  final http = FakeHttp({
    'GET /api/v1/me': (_) => meJson(['helpdesk.read', 'helpdesk.write']),
    ...routes,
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
        home: IncomingCallPage(phoneNumber: phone),
      ),
    ),
  );
  await tester.pumpAndSettle();
  return http;
}

void main() {
  testWidgets('a unique match shows the person and their open tickets', (
    tester,
  ) async {
    final http = await _pump(tester, {
      'GET /api/v1/contacts/lookup': (_) => {
        'contacts': [contactJson()],
        'customers': <Object?>[],
      },
      'GET /api/v1/tickets': (_) => {
        'items': [_ticket()],
        'total': 1,
      },
    });

    expect(find.text('+32478000044'), findsOneWidget);
    expect(find.text('Luc Claes · Bêta Industrie SA'), findsOneWidget);
    expect(find.text('T2026-00009 · Pump is noisy'), findsOneWidget);
    expect(find.text('New ticket'), findsOneWidget);
    // Only the open tickets of that person are asked for.
    final i = http.requests.indexOf('GET /api/v1/tickets');
    expect(http.queries[i]['contact_id'], 'p1');
    expect(http.queries[i]['status'], 'active');
  });

  testWidgets('a shared number is never resolved on its own', (tester) async {
    final http = await _pump(tester, {
      'GET /api/v1/contacts/lookup': (_) => {
        'contacts': [
          contactJson(),
          contactJson(id: 'p2', first: 'Marie', last: 'Dupont'),
        ],
        'customers': <Object?>[],
      },
      'GET /api/v1/tickets': (_) => {
        'items': [_ticket()],
        'total': 1,
      },
    });

    expect(
      find.text('Several people share this number. Who is calling?'),
      findsOneWidget,
    );
    expect(http.requests, isNot(contains('GET /api/v1/tickets')));
    expect(find.text('New ticket'), findsNothing);

    await tester.tap(find.text('Luc Claes (Bêta Industrie SA)'));
    await tester.pumpAndSettle();
    expect(http.requests, contains('GET /api/v1/tickets'));
    expect(find.text('T2026-00009 · Pump is noisy'), findsOneWidget);
    expect(find.text('New ticket'), findsOneWidget);
  });

  testWidgets('a withheld number can still start a ticket', (tester) async {
    await _pump(tester, {
      'GET /api/v1/contacts/lookup': (_) =>
          const FakeStatus(422, {'error': 'validation', 'message': 'bad'}),
    }, phone: 'anonymous');

    expect(find.text('anonymous'), findsOneWidget);
    expect(find.text('Unknown caller'), findsOneWidget);
    expect(find.text('New ticket'), findsOneWidget);
    expect(find.text('bad'), findsNothing, reason: 'not shown as an error');
  });

  testWidgets('a number nobody has says so, and still allows a ticket', (
    tester,
  ) async {
    await _pump(tester, {
      'GET /api/v1/contacts/lookup': (_) => {
        'contacts': <Object?>[],
        'customers': <Object?>[],
      },
    });

    expect(find.text('Nobody found with this number.'), findsOneWidget);
    expect(find.text('New ticket'), findsOneWidget);
  });

  testWidgets('a customer matched on its main number is offered for the call', (
    tester,
  ) async {
    await _pump(tester, {
      'GET /api/v1/contacts/lookup': (_) => {
        'contacts': <Object?>[],
        'customers': [_match],
      },
    });
    await tester.tap(find.byKey(const ValueKey('incoming-customer-c2')));
    await tester.pumpAndSettle();
    expect(find.byKey(const ValueKey('call-matched-customer')), findsOneWidget);
  });

  testWidgets('the caller lookup keeps the matched customer for the call', (
    tester,
  ) async {
    final http = FakeHttp({
      'GET /api/v1/me': (_) => meJson(['helpdesk.read', 'helpdesk.write']),
      'GET /api/v1/contacts/lookup': (_) => {
        'contacts': <Object?>[],
        'customers': [_match],
      },
      'POST /api/v1/helpdesk/calls': (_) => {
        'ticket': _ticket(),
        'articles': <Object?>[],
        ...detailExtras(),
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
          home: const Scaffold(body: CallerLookupDialog()),
        ),
      ),
    );
    final phone = find.widgetWithText(TextField, 'Phone number');
    await tester.enterText(phone, '+3242000000');
    await tester.tap(find.text('Look up'));
    await tester.pumpAndSettle();
    expect(find.text('Bêta Industrie SA'), findsOneWidget);
    // An edited number drops the matches of the old one.
    await tester.enterText(phone, '+3242000001');
    await tester.pump();
    expect(find.text('Bêta Industrie SA'), findsNothing);
    await tester.tap(find.text('Look up'));
    await tester.pumpAndSettle();
    await tester.tap(find.widgetWithText(OutlinedButton, 'Log call'));
    await tester.pumpAndSettle();
    await tester.enterText(
      find.widgetWithText(TextField, 'What was discussed'),
      'Pump is noisy',
    );
    await tester.tap(find.widgetWithText(FilledButton, 'Save'));
    await tester.pumpAndSettle();
    final body = http.bodies['POST /api/v1/helpdesk/calls']! as Map;
    expect(body['customer_id'], 'c2');
    expect(body['phone_number'], '+3242000001');
  });
}
