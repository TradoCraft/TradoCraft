import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';
import 'package:tradocraft_app/app/api.dart';
import 'package:tradocraft_app/app/detail_routes.dart';
import 'package:tradocraft_app/features/customers/mail_merge_page.dart';
import 'package:tradocraft_app/features/inventory/recalls_page.dart';
import 'package:tradocraft_app/l10n/app_localizations.dart';

import 'fake_http.dart';

typedef Json = Map<String, Object?>;

const _uri = '/api/v1/inventory/recalls/r1';
const _merge = '/api/v1/customers/mail-merge';

void main() {
  late Json detail;
  late List<String> opened;
  late FakeHttp http;

  Json customer(String id, {bool handled = false, String? mail}) => {
    'customer_id': id,
    'customer_name': 'Name $id',
    'from_trace': true,
    'goods': [
      {
        'product_code': 'BOLT',
        'product_name': 'Bolt',
        'kind': 'lot',
        'number': 'B-1',
        'quantity': '30',
        'unit': 'pcs',
        'document_number': 'DN-4',
        'shipped_at': '2026-12-21T10:00:00Z',
      },
    ],
    'note': '',
    'handled_by_name': handled ? 'Admin' : null,
    'handled_at': handled ? '2026-12-29T10:00:00Z' : null,
    'mail': mail,
    'mail_error': mail == 'failed' ? 'mailbox full' : null,
    'mailed_at': mail == null ? null : '2026-12-28T10:00:00Z',
  };

  Json recall({String status = 'open', int count = 1, int handled = 0}) => {
    'id': 'r1',
    'number': 'RCL-2026-00001',
    'lot_id': 'l1',
    'serial_unit_id': null,
    'product_id': 'p1',
    'product_code': 'BOLT',
    'product_name': 'Bolt',
    'item_number': 'B-1',
    'item_status': 'available',
    'reason': 'Cracks',
    'status': status,
    'created_by_name': 'Admin',
    'created_at': '2026-12-28T10:00:00Z',
    'closed_by_name': null,
    'closed_at': null,
    'customer_count': count,
    'handled_count': handled,
  };

  setUp(() {
    opened = [];
    detail = {
      'recall': recall(),
      'customers': [customer('c1', mail: 'failed')],
      'new_customers': 0,
      'open_ends': false,
      'issues_without_customer': 0,
      'truncated': false,
    };
  });

  Future<void> pump(
    WidgetTester tester, {
    Widget screen = const RecallScreen(id: 'r1'),
    List<String> permissions = const [
      'inventory.read',
      'inventory.write',
      'customers.read',
      'customers.write',
      'kb.read',
      'mail_merge.send',
    ],
  }) async {
    http = FakeHttp({
      'GET /api/v1/me': (_) => meJson(permissions),
      'GET $_uri': (_) => detail,
      'PUT $_uri/customers/c1': (_) => detail = {
        ...detail,
        'recall': recall(handled: 1),
        'customers': [customer('c1', handled: true)],
      },
      'PUT $_uri/status': (_) =>
          detail = {...detail, 'recall': recall(status: 'closed', handled: 1)},
      'POST /api/v1/inventory/recalls': (_) => detail,
      'GET /api/v1/inventory/recalls': (_) => {
        'items': [recall()],
        'total': 1,
      },
      'GET /api/v1/kb/documents': (_) => <Object>[],
      'GET $_merge/history': (_) => [
        {
          'mailing_id': 'm1',
          'document_id': null,
          'document_title': null,
          'revision': null,
          'confirmed_at': '2026-12-28T10:00:00Z',
          'customer_name': 'Name c1',
          'language': 'en',
          'email': 'c1@example.test',
          'subject': 'Earlier',
          'pdf': '',
          'delivery': 'sent',
          'delivery_error': null,
        },
      ],
      'GET $_merge': (_) => {
        'approval_id': null,
        'draft': null,
        'audience': <Object>[],
      },
      'PUT $_merge': (body) => {
        'approval_id': 'a1',
        'draft': body,
        'audience': [
          {
            'customer_id': 'c1',
            'customer_name': 'Name c1',
            'contact_id': null,
            'contacts': <Object>[],
            'language': 'en',
            'email': 'c1@example.test',
            'subject': 'Recall',
            'body': 'Stop using it',
            'footer': null,
            'pdf': null,
            'issues': <Object>[],
          },
        ],
      },
      'POST $_merge/a1/confirm': (_) => null,
    });
    tester.view.physicalSize = const Size(420, 1800);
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
                builder: (_, _) => Scaffold(body: screen),
              ),
            ],
            onException: (_, state, _) => opened.add(state.uri.toString()),
          ),
        ),
      ),
    );
    await tester.pumpAndSettle();
  }

  Finder key(String k) => find.byKey(ValueKey(k));

  testWidgets('a customer is dealt with, then the recall can be closed', (
    tester,
  ) async {
    await pump(tester);
    expect(find.textContaining('BOLT B-1 · 30 pcs · DN-4'), findsOneWidget);
    expect(find.textContaining('Failed · mailbox full'), findsOneWidget);
    expect(find.textContaining('can still be shipped'), findsOneWidget);
    OutlinedButton button() => tester.widget(key('recall-status'));
    expect(button().onPressed, isNull);

    await tester.tap(key('recall-edit-c1'));
    await tester.pumpAndSettle();
    await tester.enterText(key('recall-note'), ' sends them back ');
    await tester.tap(key('recall-handled'));
    await tester.pump();
    await tester.tap(key('recall-save'));
    await tester.pumpAndSettle();
    expect(http.bodies['PUT $_uri/customers/c1'], {
      'handled': true,
      'note': 'sends them back',
    });
    expect(find.text('1 of 1 dealt with'), findsOneWidget);
    expect(key('recall-mail'), findsNothing);

    await tester.tap(key('recall-status'));
    await tester.pumpAndSettle();
    expect(http.bodies['PUT $_uri/status'], {'status': 'closed'});
    expect(find.text('Open again'), findsOneWidget);
    expect(key('recall-edit-c1'), findsNothing);
    expect(tester.takeException(), isNull);
  });

  testWidgets('the list hears of a change made in another tab', (tester) async {
    await pump(tester, screen: const RecallsPage());
    final container = ProviderScope.containerOf(
      tester.element(find.byType(RecallsPage)),
    );
    int loads() =>
        http.requests.where((r) => r == 'GET /api/v1/inventory/recalls').length;
    final before = loads();
    container.read(recallChangesProvider.notifier).add();
    await tester.pumpAndSettle();
    expect(loads(), before + 1);
  });

  testWidgets('customers found since keep it open', (tester) async {
    detail = {
      ...detail,
      'recall': recall(handled: 1),
      'customers': [customer('c1', handled: true)],
      'new_customers': 2,
      'open_ends': true,
    };
    await pump(tester);
    expect(find.textContaining('2 customers who received some'), findsOne);
    expect(find.textContaining('Who received those is not known'), findsOne);
    expect(
      tester.widget<OutlinedButton>(key('recall-status')).onPressed,
      isNull,
    );
  });

  testWidgets('who may only look changes nothing', (tester) async {
    await pump(tester, permissions: const ['inventory.read', 'customers.read']);
    expect(find.text('Name c1'), findsOneWidget);
    for (final k in ['recall-mail', 'recall-status', 'recall-add']) {
      expect(key(k), findsNothing);
    }
  });

  testWidgets('it is started with a reason and leads to its mail', (
    tester,
  ) async {
    await pump(
      tester,
      screen: Consumer(
        builder: (context, ref, _) => TextButton(
          onPressed: () => startRecall(context, ref, serial: true, id: 's1'),
          child: const Text('go'),
        ),
      ),
    );
    await tester.tap(find.text('go'));
    await tester.pumpAndSettle();
    await tester.tap(key('lot-confirm'));
    await tester.pumpAndSettle();
    expect(find.text('Give a reason.'), findsOneWidget);
    await tester.enterText(key('lot-reason'), 'Cracks');
    await tester.tap(key('lot-confirm'));
    await tester.pumpAndSettle();
    final sent = http.bodies['POST /api/v1/inventory/recalls'] as Map;
    expect(sent['serial_unit_id'], 's1');
    expect(sent['lot_id'], isNull);
    expect(opened, ['/stock/recalls/r1']);

    await pump(tester);
    await tester.tap(key('recall-mail'));
    await tester.pumpAndSettle();
    expect(opened.last, '/stock/recalls/r1/mail');
    expect(isDetailLocation(opened.last), isTrue);
  });

  testWidgets('the mail needs no document and goes to the recall only', (
    tester,
  ) async {
    await pump(tester, screen: const MailMergePage(recallId: 'r1'));
    expect(key('mail-merge-opt-outs'), findsNothing);
    expect(find.textContaining('{{goods}}'), findsOneWidget);
    expect(find.text('RCL-2026-00001 · BOLT B-1'), findsOneWidget);
    expect(find.textContaining('Name c1 · Earlier'), findsOneWidget);
    await tester.enterText(key('subject-en'), 'Recall');
    await tester.enterText(key('body-en'), 'Stop using it');
    await tester.pump();
    await tester.tap(find.text('Save and preview'));
    await tester.pumpAndSettle();
    expect((http.bodies['PUT $_merge'] as Map)['document_id'], isNull);
    expect(find.textContaining('unsubscribe link'), findsNothing);
    await tester.tap(find.text('Confirm mailing'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Queue mailing'));
    await tester.pumpAndSettle();
    expect(http.requests, contains('POST $_merge/a1/confirm'));
    for (final (i, r) in http.requests.indexed) {
      if (r.contains(_merge)) {
        expect(http.queries[i], {'recall_id': 'r1'}, reason: r);
      }
    }
    expect(tester.takeException(), isNull);
  });
}
