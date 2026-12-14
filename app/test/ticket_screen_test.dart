import 'dart:async';
import 'dart:convert';
import 'dart:typed_data';

import 'package:dio/dio.dart';
import 'package:material_ui/material_ui.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:tradocraft_app/app/api.dart';
import 'package:tradocraft_app/features/helpdesk/ticket_screen.dart';
import 'package:tradocraft_app/l10n/app_localizations.dart';

import 'fake_http.dart';

Map<String, Object?> _ticket({bool internal = false}) => {
  'id': 't1',
  'number': 'T2026-00007',
  'subject': 'Frage zur Lieferzeit',
  'status': 'open',
  'priority': 'normal',
  'category': internal ? 'production_question' : 'question',
  'suggested_category': 'question',
  'language': 'de',
  'customer_id': 'c3',
  'customer_name': 'Gamma Trading GmbH',
  'contact_name': 'Klaus Weber',
  'contact_email': 'klaus@gamma.example',
  'owner_user_id': 'u1',
  'owner_name': 'Sales User',
  'internal': internal,
  'article_count': 1,
  'created_at': '2026-11-05T10:00:00Z',
  'updated_at': '2026-11-05T10:00:00Z',
  ...ticketExtras(),
};

class _Fake implements HttpClientAdapter {
  _Fake({
    this.internal = false,
    this.bundleParent = false,
    this.rejectClose = false,
  });
  final bool internal;
  final bool bundleParent;
  final bool rejectClose;
  String status = 'open';

  /// The ticket a reply answers with; null makes the reply fail.
  Map<String, Object?>? replyTicket;
  final bundleRequests = <Map<String, dynamic>>[];
  final requests = <String>[];
  Completer<void>? searchGate;

  @override
  Future<ResponseBody> fetch(
    RequestOptions o,
    Stream<Uint8List>? body,
    Future<void>? cancel,
  ) async {
    final key = '${o.method} ${o.path}';
    requests.add(key);
    if (o.path.endsWith('/prepared-answers/suggest') && searchGate != null) {
      await searchGate!.future;
    }
    if (key == 'PUT /api/v1/tickets/t1') {
      if (rejectClose) {
        return ResponseBody.fromString(
          '{"error":"conflict","code":"checklist_incomplete","message":"Finish the checklist"}',
          409,
          headers: {
            Headers.contentTypeHeader: [Headers.jsonContentType],
          },
        );
      }
      status = 'closed';
    }
    if (key == 'POST /api/v1/tickets/t1/bundle/update') {
      bundleRequests.add(
        jsonDecode(utf8.decode(await body!.expand((b) => b).toList()))
            as Map<String, dynamic>,
      );
    }
    final Object? json = switch (key) {
      'POST /api/v1/tickets/t1/replies' when replyTicket != null => {
        'ticket': replyTicket,
        ...detailExtras(),
        'articles': [],
      },
      'PUT /api/v1/tickets/t1' => {
        'ticket': {..._ticket(internal: internal), 'status': status},
        ...detailExtras(),
        'articles': [],
      },
      'GET /api/v1/tickets/t1/links' => {
        'children': [
          if (bundleParent)
            for (final (id, number, subject) in [
              ('c1', 'T1', 'Eligible'),
              ('c2', 'T2', 'Leave open'),
              ('c3', 'T3', 'Blocked'),
            ])
              {
                'link_id': 'link-$id',
                'ticket_id': id,
                'number': number,
                'subject': subject,
                'status': 'open',
                'priority': 'normal',
                'merged': false,
                'updated_at': '2026-11-05T10:00:00Z',
              },
        ],
        'related': [],
        'duplicates': [],
      },
      'POST /api/v1/tickets/t1/bundle/update' => _bundleResult(),

      'GET /api/v1/tickets/t1' => {
        'ticket': {..._ticket(internal: internal), 'status': status},
        ...detailExtras(),
        'articles': [
          {
            'id': 'a1',
            'kind': 'email_in',
            'from_address': 'klaus@gamma.example',
            'from_name': 'Klaus Weber',
            'to_addresses': ['sales@example.com'],
            'cc_addresses': <String>[],
            'subject': 'Frage zur Lieferzeit',
            'body': 'Wie lange ist die Lieferzeit?',
            'attachments': <Object?>[],
            'created_at': '2026-11-05T10:00:00Z',
          },
        ],
      },
      'GET /api/v1/me' => {
        'user_id': 'u1',
        'email': 'sales@example.com',
        'display_name': 'Sales User',
        'roles': ['sales'],
        'permissions': [
          'helpdesk.read',
          'helpdesk.write',
          'helpdesk.reply',
          'quotations.write',
          'orders.write',
        ],
        'modules': [],
        'memberships': [],
        'company': {
          'id': 'co',
          'name': 'Demo',
          'street': '',
          'postal_code': '',
          'city': '',
          'country_code': 'BE',
          'currency': 'EUR',
          'default_language': 'nl',
          'is_primary': true,
          'autosave_minutes': 5,
          'quotation_single_line_items': true,
        },
      },
      'GET /api/v1/users' => [
        {'id': 'u1', 'display_name': 'Sales User', 'technician': false},
      ],
      'GET /api/v1/quotations' => {'items': [], 'total': 0},
      'GET /api/v1/opportunities' => {'items': [], 'total': 0},
      'GET /api/v1/tickets/t1/prepared-answers/suggest' => [
        {
          'answer_id': 'p1',
          'code': 'delivery-time',
          'name': 'Delivery time',
          'score': 100,
          'kind': 'reply',
          'language': 'de',
          'subject': '',
          'body': 'Sehr geehrte(r) Klaus Weber,\nunsere Lieferzeit beträgt 6 bis 8 Wochen.',
          'fallback': false,
        },
      ],
      _ => null,
    };
    if (json == null) {
      return ResponseBody.fromString(
        '{"error":"not_found","message":"$key"}',
        404,
        headers: {
          Headers.contentTypeHeader: [Headers.jsonContentType],
        },
      );
    }
    return ResponseBody.fromString(
      jsonEncode(json),
      200,
      headers: {
        Headers.contentTypeHeader: [Headers.jsonContentType],
      },
    );
  }

  Map<String, Object?> _bundleResult() {
    final preview = bundleRequests.last['dry_run'] == true;
    return {
      'dry_run': preview,
      'updated': preview ? 2 : 0,
      'items': [
        {
          'ticket_id': 'c1',
          'number': 'T1',
          'subject': 'Eligible',
          'outcome': preview ? 'would_apply' : 'failed',
          if (!preview) 'reason': 'Checklist changed after preview',
        },
        if (preview) ...[
          {
            'ticket_id': 'c2',
            'number': 'T2',
            'subject': 'Leave open',
            'outcome': 'would_apply',
          },
          {
            'ticket_id': 'c3',
            'number': 'T3',
            'subject': 'Blocked',
            'outcome': 'failed',
            'reason': 'Checklist incomplete',
          },
        ],
      ],
    };
  }

  @override
  void close({bool force = false}) {}
}

Future<_Fake> _pump(
  WidgetTester tester, {
  required String locale,
  bool internal = false,
  bool bundleParent = false,
  bool rejectClose = false,
}) async {
  tester.view.physicalSize = const Size(1600, 1100);
  tester.view.devicePixelRatio = 1;
  addTearDown(tester.view.reset);
  final fake = _Fake(
    internal: internal,
    bundleParent: bundleParent,
    rejectClose: rejectClose,
  );
  final dio = Dio(BaseOptions(baseUrl: 'http://test'))
    ..httpClientAdapter = fake;
  await tester.pumpWidget(
    ProviderScope(
      overrides: [dioProvider.overrideWithValue(dio)],
      child: MaterialApp(
        locale: Locale(locale),
        localizationsDelegates: [
          AppLocalizations.delegate,
          ...GlobalMaterialLocalizations.delegates,
        ],
        supportedLocales: AppLocalizations.supportedLocales,
        home: const TicketScreen(id: 't1'),
      ),
    ),
  );
  await tester.pumpAndSettle();
  return fake;
}

Future<void> _saveClosed(WidgetTester tester) async {
  final status = find.byKey(const ValueKey('ticket-status-field'));
  await tester.ensureVisible(status);
  await tester.tap(status);
  await tester.pumpAndSettle();
  await tester.tap(find.text('closed').last);
  await tester.pumpAndSettle();
  final save = find.text('Save changes');
  await tester.ensureVisible(save);
  await tester.tap(save);
  await tester.pumpAndSettle();
}

void main() {
  testWidgets('closing an unbundled ticket uses the ordinary save', (
    tester,
  ) async {
    final fake = await _pump(tester, locale: 'en');
    await _saveClosed(tester);
    expect(fake.status, 'closed');
    expect(fake.bundleRequests, isEmpty);
    expect(find.byKey(const ValueKey('bundle-update-dialog')), findsNothing);
  });

  testWidgets('a bundle parent can close without touching its children', (
    tester,
  ) async {
    final fake = await _pump(tester, locale: 'en', bundleParent: true);
    await _saveClosed(tester);
    expect(fake.status, 'open');
    await tester.tap(find.byKey(const ValueKey('bundle-close-parent-only')));
    await tester.pumpAndSettle();
    expect(fake.status, 'closed');
    expect(fake.bundleRequests, isEmpty);
  });

  for (final rejectClose in [false, true]) {
    testWidgets(
      'a bundle closes selected children only after a successful parent save (reject: $rejectClose)',
      (tester) async {
        final fake = await _pump(
          tester,
          locale: 'en',
          bundleParent: true,
          rejectClose: rejectClose,
        );
        await _saveClosed(tester);
        await tester.tap(find.byKey(const ValueKey('bundle-preview')));
        await tester.pumpAndSettle();
        expect(fake.bundleRequests.single['dry_run'], true);
        expect(find.textContaining('Checklist incomplete'), findsOneWidget);
        final unselect = find.descendant(
          of: find.byKey(const ValueKey('result-c2')),
          matching: find.byType(Checkbox),
        );
        await tester.tap(unselect);
        await tester.pump();
        await tester.tap(find.byKey(const ValueKey('bundle-apply')));
        await tester.pumpAndSettle();
        if (rejectClose) {
          expect(fake.status, 'open');
          expect(fake.bundleRequests, hasLength(1));
        } else {
          expect(fake.status, 'closed');
          expect(fake.bundleRequests.last['child_ids'], ['c1']);
          expect(fake.bundleRequests.last['status'], 'closed');
          expect(
            fake.requests.lastIndexOf('POST /api/v1/tickets/t1/bundle/update'),
            greaterThan(fake.requests.indexOf('PUT /api/v1/tickets/t1')),
          );
          expect(
            find.textContaining('Checklist changed after preview'),
            findsOneWidget,
          );
        }
      },
    );
  }

  testWidgets('a failed send preserves the composer draft', (tester) async {
    final fake = await _pump(tester, locale: 'en');
    final message = find.widgetWithText(TextField, 'Message');
    await tester.enterText(message, 'Keep this reply');
    await tester.ensureVisible(find.text('Send'));
    await tester.tap(find.text('Send'));
    await tester.pumpAndSettle();
    expect(fake.requests, contains('POST /api/v1/tickets/t1/replies'));
    expect(
      tester.widget<TextField>(message).controller!.text,
      'Keep this reply',
    );
  });

  testWidgets(
    'a sent reply keeps unsaved properties and follows a new contact',
    (tester) async {
      final fake = await _pump(tester, locale: 'en');
      fake.replyTicket = {
        ..._ticket(),
        'contact_name': 'Anna Weber',
        'contact_email': 'anna@gamma.example',
      };
      final to = find.widgetWithText(TextField, 'klaus@gamma.example');
      expect(to, findsWidgets);
      await tester.enterText(
        find.widgetWithText(TextField, 'Frage zur Lieferzeit'),
        'Lieferzeit Pumpe',
      );
      await tester.enterText(
        find.widgetWithText(TextField, 'Message'),
        'Sechs Wochen.',
      );
      await tester.ensureVisible(find.text('Send'));
      await tester.tap(find.text('Send'));
      await tester.pumpAndSettle();
      expect(fake.requests, contains('POST /api/v1/tickets/t1/replies'));
      // The subject typed but not saved is still there.
      expect(
        find.widgetWithText(TextField, 'Lieferzeit Pumpe'),
        findsOneWidget,
      );
      // The reply address follows the new contact.
      expect(
        find.widgetWithText(TextField, 'anna@gamma.example'),
        findsWidgets,
      );
      expect(
        find.widgetWithText(TextField, 'klaus@gamma.example'),
        findsNothing,
      );
    },
  );

  testWidgets('previous answers cannot be selected while a new search loads', (
    tester,
  ) async {
    final fake = await _pump(tester, locale: 'en');
    await tester.tap(find.text('Insert prepared answer'));
    await tester.pumpAndSettle();
    expect(find.text('Delivery time'), findsOneWidget);
    final gate = Completer<void>();
    fake.searchGate = gate;
    await tester.enterText(find.widgetWithText(TextField, 'Search'), 'new');
    await tester.pump();
    expect(find.byKey(const ValueKey('suggest-delivery-time')), findsNothing);
    expect(find.byType(CircularProgressIndicator), findsOneWidget);
    gate.complete();
    await tester.pumpAndSettle();
    expect(find.text('Delivery time'), findsOneWidget);
  });

  testWidgets(
    'prepared answer is filled in for the ticket and stays editable',
    (tester) async {
      final fake = await _pump(tester, locale: 'en');
      expect(find.text('Wie lange ist die Lieferzeit?'), findsOneWidget);
      expect(
        find.text('Write in Deutsch'),
        findsOneWidget,
        reason: 'the agent sees which language to write in',
      );

      await tester.tap(find.text('Insert prepared answer'));
      await tester.pumpAndSettle();
      await tester.tap(find.text('Delivery time'));
      await tester.pumpAndSettle();

      expect(
        fake.requests,
        contains('GET /api/v1/tickets/t1/prepared-answers/suggest'),
      );
      final body = tester
          .widget<TextField>(find.widgetWithText(TextField, 'Message'))
          .controller!;
      expect(body.text, contains('unsere Lieferzeit beträgt 6 bis 8 Wochen'));
      await tester.enterText(
        find.widgetWithText(TextField, 'Message'),
        '${body.text}\nGruß',
      );
      expect(body.text, endsWith('Gruß'));
    },
  );

  testWidgets(
    'the screen is translated and internal questions explain the follow-up',
    (tester) async {
      await _pump(tester, locale: 'de', internal: true);
      expect(find.text('Antwort an Kunden'), findsOneWidget);
      expect(find.text('Interne Notiz'), findsWidgets);
      expect(
        find.textContaining(
          'Interne Frage. Fragen Sie den Kunden per Antwort auf Deutsch',
        ),
        findsOneWidget,
      );
      expect(find.text('Textbaustein einfügen'), findsOneWidget);
    },
  );
}
