import 'dart:convert';

import 'package:decimal/decimal.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:tradocraft_app/app/api.dart';
import 'package:tradocraft_app/app/environments.dart';
import 'package:tradocraft_app/features/field/offline/kv_store.dart';
import 'package:tradocraft_app/features/tutorial/api_events.dart';
import 'package:tradocraft_app/features/tutorial/controller.dart';
import 'package:tradocraft_app/features/tutorial/missions.dart';
import 'package:tradocraft_app/features/tutorial/simulated_statement.dart';

import 'fake_http.dart';

/// A container in which every chapter before [active] is done and [active] is at step 0.
ProviderContainer _boot(
  FakeHttp http, {
  required String active,
  Map<String, String> values = const {},
}) {
  final before = [
    for (final m in allMissions.takeWhile((m) => m.id != active)) m.id,
  ];
  final kv = MemoryKvStore()
    ..data['tutorial.v1.e1.dev:a@x.test'] = jsonEncode({
      'completed': before,
      'active': active,
      'step': 0,
      'values': values,
    });
  final c = ProviderContainer(
    retry: (_, _) => null,
    overrides: [
      kvStoreProvider.overrideWithValue(kv),
      tutorialScopeProvider.overrideWithValue(
        const TutorialScope(
          envId: 'e1',
          kind: EnvironmentKind.tutorial,
          who: 'dev:a@x.test',
        ),
      ),
      dioProvider.overrideWith((ref) {
        final d = fakeDio(http);
        d.interceptors.add(ApiEventInterceptor(ref.read(apiEventBusProvider)));
        return d;
      }),
    ],
  );
  addTearDown(c.dispose);
  return c;
}

Map<String, Object?> _order(String reference, String status) => {
  'id': 'so-$reference',
  'customer_reference': reference,
  'status': status,
};

Map<String, Object?> _invoice({
  String status = 'posted',
  String? payment,
  String due = '14500.00',
}) => {
  'id': 'i1',
  'number': status == 'posted' ? 'INV-1' : null,
  'kind': 'invoice',
  'status': status,
  'customer_name': 'Brightwheel Logistics BV',
  'delivery_note_id': 'd1',
  'currency': 'EUR',
  'amount_due': payment == null ? null : due,
  'payment_state': payment,
};

Map<String, Object?> _reservation(String reserved) => {
  'order_line_id': 'l1',
  'product_id': 'k1',
  'ordered': '10.0000',
  'consumed': '0',
  'reserved': reserved,
};

void main() {
  String step(ProviderContainer c) {
    final s = c.read(tutorialProvider);
    final m = allMissions.firstWhere((m) => m.id == s.activeId);
    return m.steps[s.stepIndex].id;
  }

  Future<TutorialController> start(ProviderContainer c) async {
    final t = c.read(tutorialProvider.notifier);
    await t.ready;
    await t.resume();
    await pumpEventQueue();
    return t;
  }

  group('chapter 15: delivering and invoicing', () {
    test('reserve, plan, ship, classify, draft and post', () async {
      final http = FakeHttp({
        'GET /api/v1/orders': (_) => {
          'items': [
            _order('OTHER', 'ready_for_shipping'),
            _order('TUT-PO-1', 'ready_for_shipping'),
          ],
        },
        'PUT /api/v1/inventory/order-lines/l1/reservation': (b) =>
            _reservation('${(b! as Map)['quantity']}'),
        'POST /api/v1/orders/so-TUT-PO-1/deliveries': (b) => {
          'id': (b! as Map)['id'],
          'lines': [
            if ((b as Map)['id'] == 'd1') {'id': 'dl1'},
          ],
        },
        'POST /api/v1/deliveries/d1/ship': (_) => {
          'id': 'd1',
          'status': 'shipped',
        },
        'PUT /api/v1/products/k1': (b) => {'id': 'k1', ...(b! as Map)},
        'POST /api/v1/customer-invoices': (b) => {
          'document': {
            ..._invoice(status: 'draft'),
            'delivery_note_id': (b! as Map)['delivery_note_id'],
          },
        },
        'POST /api/v1/customer-invoices/i1/post': (_) => {
          'document': _invoice(),
        },
      });
      final c = _boot(http, active: 'delivering');
      final t = await start(c);
      final dio = c.read(dioProvider);
      expect(step(c), 'openOrder', reason: 'the order of chapter 12 is found');
      expect(c.read(tutorialProvider).values['orderId'], 'so-TUT-PO-1');
      t.routeChanged('/orders/so-TUT-PO-1');
      expect(step(c), 'reserve');

      Future<void> reserve(String quantity) => dio.put<Object?>(
        '/api/v1/inventory/order-lines/l1/reservation',
        data: {'quantity': quantity},
      );
      await reserve('0');
      expect(step(c), 'reserve', reason: 'a release is the same call');
      await reserve('4');
      expect(step(c), 'reserve', reason: 'four of ten is not enough');
      await reserve('10');
      expect(step(c), 'plan');
      expect(c.read(tutorialProvider).values['cartId'], 'k1');

      Future<void> plan(String id) => dio.post<Object?>(
        '/api/v1/orders/so-TUT-PO-1/deliveries',
        data: {'id': id},
      );
      await plan('empty');
      expect(step(c), 'plan', reason: 'an empty picking list ships nothing');
      await plan('d1');
      expect(step(c), 'ship');
      await dio.post<Object?>('/api/v1/deliveries/d1/ship', data: const {});
      expect(step(c), 'turnover');
      await dio.put<Object?>(
        '/api/v1/products/k1',
        data: {'included_in_turnover': null},
      );
      expect(step(c), 'turnover');
      await dio.put<Object?>(
        '/api/v1/products/k1',
        data: {'included_in_turnover': false},
      );
      expect(step(c), 'draft', reason: 'No is an answer too');
      for (final (note, after) in [('other', 'draft'), ('d1', 'post')]) {
        await dio.post<Object?>(
          '/api/v1/customer-invoices',
          data: {'delivery_note_id': note},
        );
        expect(step(c), after);
      }
      await dio.post<Object?>('/api/v1/customer-invoices/i1/post');
      expect(step(c), 'done');
      expect(c.read(tutorialProvider).values['invoiceNumber'], 'INV-1');
    });

    test('an order that is not produced yet does not count', () async {
      final http = FakeHttp({
        'GET /api/v1/orders': (_) => {
          'items': [_order('TUT-PO-1', 'confirmed')],
        },
      });
      final c = _boot(http, active: 'delivering');
      await start(c);
      expect(step(c), 'needs');
    });

    test('what is already done is skipped', () async {
      final http = FakeHttp({
        'GET /api/v1/orders': (_) => {
          'items': [_order('TUT-PO-1', 'shipped')],
        },
        'GET /api/v1/inventory/orders/so-TUT-PO-1/availability': (_) => {
          'lines': [
            {'product_id': 'k1', 'state': 'reserved'},
          ],
        },
        'GET /api/v1/orders/so-TUT-PO-1/deliveries': (_) => [
          {'id': 'd0', 'status': 'cancelled', 'line_count': 1},
          {'id': 'd1', 'status': 'shipped', 'line_count': 1},
        ],
        'GET /api/v1/deliveries/d1': (_) => {'id': 'd1', 'status': 'shipped'},
        'GET /api/v1/products/k1': (_) => {'included_in_turnover': true},
        'GET /api/v1/customer-invoices': (_) => [_invoice()],
        'GET /api/v1/customer-invoices/i1': (_) => {'document': _invoice()},
      });
      final c = _boot(http, active: 'delivering');
      final t = await start(c);
      t.routeChanged('/orders/so-TUT-PO-1');
      // Seven probes answer one after the other.
      await pumpEventQueue(times: 200);
      expect(step(c), 'done');
      expect(c.read(tutorialProvider).values, containsPair('deliveryId', 'd1'));
    });
  });

  group('chapter 16: starting the books', () {
    test('set up, switch on, post what came before, open the entry', () async {
      final http = FakeHttp({
        'GET /api/v1/customer-invoices': (_) => [_invoice()],
        'GET /api/v1/accounting/account-mappings': (_) => <Object>[],
        'GET /api/v1/accounting/settings': (_) => {'automatic_posting': false},
        'GET /api/v1/accounting/entries': (_) => {'items': <Object>[]},
        'POST /api/v1/accounting/setup': (_) => {'accounts_created': 32},
        'PUT /api/v1/accounting/settings': (b) => b,
        'POST /api/v1/accounting/backfill': (b) => {
          'dry_run': (b! as Map)['dry_run'],
          'entries': 4,
        },
      });
      final c = _boot(http, active: 'books');
      final t = await start(c);
      final dio = c.read(dioProvider);
      expect(step(c), 'open');
      t.routeChanged('/accounting');
      await pumpEventQueue();
      expect(step(c), 'setup');
      await dio.post<Object?>('/api/v1/accounting/setup');
      await pumpEventQueue();
      expect(step(c), 'automatic');
      for (final (on, after) in [(false, 'automatic'), (true, 'earlier')]) {
        await dio.put<Object?>(
          '/api/v1/accounting/settings',
          data: {'automatic_posting': on},
        );
        await pumpEventQueue();
        expect(step(c), after);
      }
      for (final (dry, after) in [(true, 'earlier'), (false, 'entry')]) {
        await dio.post<Object?>(
          '/api/v1/accounting/backfill',
          data: {'dry_run': dry},
        );
        expect(step(c), after, reason: 'the preview posts nothing');
      }
      t.routeChanged('/accounting/entries/new');
      expect(step(c), 'entry', reason: 'a new entry is not the one asked for');
      t.routeChanged('/accounting/entries/e1');
      expect(step(c), 'read');
    });
  });

  group('chapter 17: getting paid', () {
    Map<String, Object? Function(Object?)> routes({
      required String Function() payment,
      List<Object?> Function()? accounts,
      void Function(Object? body)? statement,
    }) => {
      'GET /api/v1/customer-invoices': (_) => [_invoice(payment: payment())],
      'GET /api/v1/customer-invoices/i1': (_) => {
        'document': _invoice(payment: payment()),
        'payment_reference': '+++202/6000/00192+++',
      },
      'GET /api/v1/accounting/bank-accounts': (_) =>
          accounts?.call() ?? <Object>[],
      'GET /api/v1/accounting/bank-statements': (_) => <Object>[],
      'POST /api/v1/accounting/bank-statements': (b) {
        statement?.call(b);
        return <Object>[];
      },
      'POST /api/v1/accounting/bank-lines/bl1/book': (_) => {'id': 'bl1'},
      'POST /api/v1/accounting/bank-statements/s1/confirm': (_) => {
        'statement': {'id': 's1', 'open_lines': 0},
      },
    };

    test('the invoice has to be in the books first', () async {
      final http = FakeHttp({
        'GET /api/v1/customer-invoices': (_) => [_invoice()],
      });
      final c = _boot(http, active: 'bank');
      await start(c);
      expect(step(c), 'needs');
    });

    test(
      'the statement pays the invoice into the account of the company',
      () async {
        final sent = <Object?>[];
        final http = FakeHttp(
          routes(
            payment: () => 'not_paid',
            accounts: () => [
              {'iban': 'BE1', 'currency': 'USD', 'active': true},
              {'iban': 'BE2', 'currency': 'EUR', 'active': false},
              {
                'iban': 'BE68539007547034',
                'currency': 'EUR',
                'active': true,
                'last_balance': '100.00',
              },
            ],
            statement: sent.add,
          ),
        );
        final c = _boot(http, active: 'bank');
        final t = await start(c);
        expect(step(c), 'statement', reason: 'there is a bank account');
        await t.runAction();
        expect(c.read(tutorialProvider).actionError, isNull);
        expect(step(c), 'confirm');
        final xml = '${sent.single}';
        expect(xml, contains('<IBAN>BE68539007547034</IBAN>'));
        expect(xml, contains('<Ref>+++202/6000/00192+++</Ref>'));
        expect(xml, contains('>14600.00</Amt>'), reason: 'the closing balance');

        await c
            .read(dioProvider)
            .post<Object?>('/api/v1/accounting/bank-statements/s1/confirm');
        expect(step(c), 'paid');
        t.next();
        t.next();
        expect(c.read(tutorialProvider).completed, contains('bank'));
      },
    );

    test('a payment matched by hand finishes the step as well', () async {
      var payment = 'not_paid';
      final http = FakeHttp(
        routes(
          payment: () => payment,
          accounts: () => [
            {'iban': 'BE1', 'currency': 'EUR', 'active': true},
          ],
        ),
      );
      final c = _boot(http, active: 'bank');
      final t = await start(c);
      await t.runAction();
      await pumpEventQueue();
      expect(step(c), 'confirm');
      payment = 'paid';
      await c
          .read(dioProvider)
          .post<Object?>('/api/v1/accounting/bank-lines/bl1/book');
      await pumpEventQueue();
      expect(step(c), 'paid');
    });
  });

  test('a statement escapes names and shows a negative balance as debit', () {
    final xml = buildTutorialStatement(
      iban: 'BE1',
      currency: 'EUR',
      opening: Decimal.parse('-50'),
      amount: Decimal.parse('20.5'),
      payer: 'A & B <C>',
      reference: 'R1',
      invoiceNumber: 'INV-1',
      day: DateTime(2027, 4, 2),
    );
    expect(xml, contains('<Nm>A &amp; B &lt;C&gt;</Nm>'));
    expect(
      xml,
      contains('>50.00</Amt><CdtDbtInd>DBIT</CdtDbtInd><Dt><Dt>2027-04-02'),
    );
    expect(xml, contains('>29.50</Amt><CdtDbtInd>DBIT'));
    expect(xml, contains('>20.50</Amt><CdtDbtInd>CRDT'));
  });
}
