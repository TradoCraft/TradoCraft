import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';
import 'package:tradocraft_app/app/api.dart';
import 'package:tradocraft_app/app/detail_routes.dart';
import 'package:tradocraft_app/features/inventory/trace_screen.dart';
import 'package:tradocraft_app/l10n/app_localizations.dart';

import 'fake_http.dart';

typedef Json = Map<String, Object?>;

Json item(
  String id,
  String kind, {
  String number = '',
  String status = '',
  int level = 1,
  List<Json> links = const [],
  List<Json> events = const [],
}) => {
  'id': id,
  'kind': kind,
  'product_id': 'p-$id',
  'product_code': 'CODE-$id',
  'product_name': 'Name $id',
  'unit': 'pcs',
  'number': number,
  'status': status,
  'on_hand': kind == 'untracked' ? null : '3',
  'customer_id': null,
  'customer_name': null,
  'level': level,
  'links': links,
  'events': events,
};

Json link(String to, {String? removed, String? order = 'MO-9'}) => {
  'item_id': to,
  'production_order_id': order == null ? null : 'o9',
  'production_order_number': order,
  'quantity': '48',
  'at': '2026-12-20T10:00:00Z',
  'removed_at': removed,
};

Json event(String reason, bool outgoing, [Json more = const {}]) => {
  'outgoing': outgoing,
  'reason': reason,
  'quantity': '5',
  'at': '2026-12-21T10:00:00Z',
  'document_type': null,
  'document_id': null,
  'document_number': null,
  'supplier_id': null,
  'supplier_name': null,
  'customer_id': null,
  'customer_name': null,
  'note': '',
  ...more,
};

void main() {
  late Json trace;
  late List<String> opened;

  setUp(() {
    opened = [];
    trace = {
      'item': item(
        'l1',
        'lot',
        number: 'B-1',
        status: 'blocked',
        level: 0,
        events: [
          event('purchase_receipt', false, {
            'document_type': 'goods_receipt',
            'document_id': 'g1',
            'document_number': 'GR-1',
            'supplier_name': 'Bolts Ltd',
          }),
        ],
      ),
      'sources': <Json>[],
      'uses': <Json>[],
      'customers': <Json>[],
      'issues_without_customer': 0,
      'truncated': false,
      'hidden': false,
    };
  });

  Future<void> pump(WidgetTester tester, {bool serial = false}) async {
    final http = FakeHttp({
      'GET /api/v1/me': (_) => meJson(const ['inventory.read']),
      'GET /api/v1/inventory/lots/l1/trace': (_) => trace,
      'GET /api/v1/inventory/serial-units/l1/trace': (_) =>
          const FakeStatus(404, {'error': 'not_found', 'message': 'gone'}),
    });
    tester.view.physicalSize = const Size(420, 1600);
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
                builder: (_, _) => Scaffold(
                  body: TraceScreen(id: 'l1', serial: serial),
                ),
              ),
            ],
            onException: (_, state, _) => opened.add(state.uri.toString()),
          ),
        ),
      ),
    );
    await tester.pumpAndSettle();
  }

  testWidgets('shows where a lot came from, went, and who received it', (
    tester,
  ) async {
    trace['uses'] = [
      item(
        's1',
        'serial',
        number: 'U-1',
        status: 'delivered',
        links: [link('l1')],
        events: [
          event('shipment', true, {
            'document_type': 'delivery_note',
            'document_id': 'd1',
            'document_number': 'DN-4',
            'customer_id': 'c1',
            'customer_name': 'Alpha',
          }),
        ],
      ),
    ];
    trace['customers'] = [
      {'id': 'c1', 'name': 'Alpha'},
    ];
    await pump(tester);
    expect(find.textContaining('GR-1 · Bolts Ltd'), findsOneWidget);
    expect(
      find.textContaining(
        'Made with CODE-l1 · Lot B-1 · 48 pcs · Production order MO-9',
      ),
      findsOneWidget,
    );
    expect(find.textContaining('No customer received it'), findsNothing);
    await tester.tap(find.text('Alpha'));
    await tester.tap(find.textContaining('DN-4'));
    await tester.tap(find.textContaining('CODE-s1 · Serial number U-1'));
    await tester.pumpAndSettle();
    expect(opened, [
      '/customers/c1',
      '/delivery/d1',
      '/stock/serials/s1/trace',
    ]);
    for (final location in opened) {
      expect(isDetailLocation(location), isTrue, reason: location);
    }
  });

  testWidgets('says no customer received it only when that is certain', (
    tester,
  ) async {
    await pump(tester);
    expect(find.textContaining('No customer received it'), findsOneWidget);
  });

  testWidgets('warns when the list of customers may be too short', (
    tester,
  ) async {
    trace['uses'] = [
      item('o9', 'untracked', links: [link('l1')]),
      item(
        's2',
        'serial',
        number: 'U-2',
        status: 'in_stock',
        links: [link('l1', order: null, removed: '2026-12-22T10:00:00Z')],
      ),
    ];
    trace['issues_without_customer'] = 2;
    trace['truncated'] = true;
    trace['hidden'] = true;
    await pump(tester);
    expect(find.textContaining('No customer received it'), findsNothing);
    expect(find.textContaining('2 times without a customer'), findsOneWidget);
    expect(find.textContaining('This is not everything'), findsOneWidget);
    expect(find.textContaining('Who received those is not known'), findsOne);
    expect(find.textContaining('you may not see them'), findsOneWidget);
    expect(find.textContaining('taken out on'), findsOneWidget);
    expect(find.textContaining('cannot be followed further'), findsOneWidget);
    expect(tester.takeException(), isNull);
  });

  testWidgets('a trace that cannot be read can be tried again', (tester) async {
    await pump(tester, serial: true);
    expect(find.text('gone'), findsOneWidget);
    expect(find.text('Retry'), findsOneWidget);
  });
}
