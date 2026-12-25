import 'dart:convert';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:tradocraft_app/app/api.dart';
import 'package:tradocraft_app/app/environments.dart';
import 'package:tradocraft_app/features/field/offline/kv_store.dart';
import 'package:tradocraft_app/features/tutorial/api_events.dart';
import 'package:tradocraft_app/features/tutorial/controller.dart';
import 'package:tradocraft_app/features/tutorial/missions.dart';

import 'fake_http.dart';

/// A container in which every chapter before [active] is done and [active] is at step 0.
ProviderContainer _boot(FakeHttp http, {required String active}) {
  final kv = MemoryKvStore()
    ..data['tutorial.v1.e1.dev:a@x.test'] = jsonEncode({
      'completed': [
        for (final m in allMissions.takeWhile((m) => m.id != active)) m.id,
      ],
      'active': active,
      'step': 0,
      'values': <String, String>{},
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

Map<String, Object?> _invoice({
  String number = 'TUT-INV-001',
  String status = 'approved',
  String? payment = 'not_paid',
}) => {
  'id': 'i-$number',
  'supplier_id': 's1',
  'invoice_number': number,
  'status': status,
  'payment_state': payment,
};

Map<String, Object?> _run(
  String invoice, {
  String status = 'draft',
  bool removed = false,
}) => {
  'id': 'r1',
  'status': status,
  'payments': [
    {
      'removed': removed,
      'items': [
        {'invoice_id': invoice},
      ],
    },
  ],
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
    await pumpEventQueue(times: 200);
    return t;
  }

  group('chapter 18: paying suppliers', () {
    test('account, one person, confirm, prepare and approve', () async {
      final http = FakeHttp({
        'GET /api/v1/supplier-invoices': (_) => {
          'items': [
            _invoice(number: 'TUT-INV-002', status: 'disputed', payment: null),
            _invoice(),
          ],
        },
        'GET /api/v1/supplier-invoices/i-TUT-INV-001': (_) => _invoice(),
        'GET /api/v1/finance/settings': (_) => {'payments_one_person': false},
        'GET /api/v1/finance/payment-runs': (_) => <Object>[],
        'PUT /api/v1/finance/suppliers/s1/bank-account': (b) => b,
        'PUT /api/v1/finance/suppliers/s2/bank-account': (b) => b,
        'PUT /api/v1/finance/settings': (b) => b,
        'POST /api/v1/finance/suppliers/s1/bank-account/confirm': (_) => {
          'confirmed_at': '2027-05-01T10:00:00Z',
        },
        'POST /api/v1/finance/payment-runs': (b) => {'run': b},
        'POST /api/v1/finance/payment-runs/r1/approve': (b) => b,
      });
      final c = _boot(http, active: 'paying');
      final t = await start(c);
      final dio = c.read(dioProvider);
      expect(step(c), 'account');
      expect(c.read(tutorialProvider).values, {
        'supplierInvoiceId': 'i-TUT-INV-001',
        'supplierId': 's1',
      });
      for (final (id, after) in [('s2', 'account'), ('s1', 'alone')]) {
        await dio.put<Object?>(
          '/api/v1/finance/suppliers/$id/bank-account',
          data: {'iban': 'DE1'},
        );
        await pumpEventQueue();
        expect(step(c), after, reason: 'only the supplier of the invoice');
      }
      for (final (on, after) in [(false, 'alone'), (true, 'check')]) {
        await dio.put<Object?>(
          '/api/v1/finance/settings',
          data: {'payments_one_person': on},
        );
        await pumpEventQueue();
        expect(step(c), after);
      }
      await dio.post<Object?>(
        '/api/v1/finance/suppliers/s1/bank-account/confirm',
      );
      await pumpEventQueue();
      expect(step(c), 'prepare');
      for (final (run, after) in [
        (_run('i-other'), 'prepare'),
        (_run('i-TUT-INV-001'), 'approve'),
      ]) {
        await dio.post<Object?>('/api/v1/finance/payment-runs', data: run);
        await pumpEventQueue();
        expect(step(c), after, reason: 'the run has to pay the invoice');
      }
      for (final (run, after) in [
        (_run('i-TUT-INV-001', removed: true), 'approve'),
        (_run('i-TUT-INV-001'), 'file'),
      ]) {
        await dio.post<Object?>(
          '/api/v1/finance/payment-runs/r1/approve',
          data: run,
        );
        await pumpEventQueue();
        expect(step(c), after, reason: 'a transfer taken out pays nothing');
      }
      t.next();
      t.next();
      t.next();
      expect(c.read(tutorialProvider).completed, contains('paying'));
    });

    test('an invoice that is not in the books cannot be paid yet', () async {
      final http = FakeHttp({
        'GET /api/v1/supplier-invoices': (_) => {
          'items': [_invoice(payment: null)],
        },
      });
      final c = _boot(http, active: 'paying');
      await start(c);
      expect(step(c), 'needs');
    });

    test('what is already done is skipped', () async {
      final http = FakeHttp({
        'GET /api/v1/supplier-invoices': (_) => {
          'items': [_invoice(payment: 'in_payment')],
        },
        'GET /api/v1/supplier-invoices/i-TUT-INV-001': (_) =>
            _invoice(payment: 'in_payment'),
        'GET /api/v1/finance/suppliers/s1/bank-account': (_) => {
          'iban': 'DE1',
          'confirmed_at': '2027-05-01T10:00:00Z',
        },
        'GET /api/v1/finance/settings': (_) => {'payments_one_person': true},
        'GET /api/v1/finance/payment-runs': (_) => [
          {'id': 'r0', 'status': 'cancelled'},
          {'id': 'r1', 'status': 'approved'},
        ],
        'GET /api/v1/finance/payment-runs/r1': (_) =>
            _run('i-TUT-INV-001', status: 'approved'),
      });
      final c = _boot(http, active: 'paying');
      await start(c);
      expect(step(c), 'file');
    });
  });

  group('chapter 19: reading the figures', () {
    // What the server answers next: the tests ask for one report after the other.
    var shown = '';
    FakeHttp books(String? payment) => FakeHttp({
      'GET /api/v1/customer-invoices': (_) => [
        {'id': 'i1', 'payment_state': payment},
      ],
      'GET /api/v1/accounting/reports/statement': (_) => {'kind': shown},
      'GET /api/v1/accounting/aged-balances': (_) => {
        'partners': [
          {'partner_type': shown},
        ],
      },
    });

    test('each report finishes its own step', () async {
      final c = _boot(books('paid'), active: 'figures');
      final t = await start(c);
      final dio = c.read(dioProvider);
      Future<void> ask(String path, String kind) {
        shown = kind;
        return dio.get<Object?>('/api/v1/accounting/$path');
      }

      Future<void> report(String kind) => ask('reports/statement', kind);
      Future<void> aged(String type) => ask('aged-balances', type);
      expect(step(c), 'profit');
      await report('cash_flow');
      expect(step(c), 'profit');
      await report('profit_loss');
      expect(step(c), 'margin');
      t.next();
      expect(step(c), 'behind');
      t.routeChanged('/accounting/accounts');
      expect(step(c), 'behind');
      t.routeChanged('/accounting/accounts/a5000/ledger');
      expect(step(c), 'balance');
      await report('balance_sheet');
      expect(step(c), 'sides');
      t.next();
      await report('cash_flow');
      expect(step(c), 'moved');
      t.next();
      await aged('customer');
      expect(step(c), 'aged', reason: 'the customers come first');
      await aged('supplier');
      expect(step(c), 'done');
      t.next();
      expect(c.read(tutorialProvider).completed, contains('figures'));
    });

    test('without an invoice in the books there is nothing to read', () async {
      final c = _boot(books(null), active: 'figures');
      await start(c);
      expect(step(c), 'needs');
    });
  });
}
