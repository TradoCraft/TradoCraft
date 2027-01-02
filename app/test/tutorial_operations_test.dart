import 'dart:async';
import 'dart:convert';

import 'package:dio/dio.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:tradocraft_app/app/api.dart';
import 'package:tradocraft_app/app/environments.dart';
import 'package:tradocraft_app/app/session.dart';
import 'package:tradocraft_app/features/field/offline/kv_store.dart';
import 'package:tradocraft_app/features/reports/report_builder_page.dart'
    show outputSuffix;
import 'package:tradocraft_app/features/tutorial/api_events.dart';
import 'package:tradocraft_app/features/tutorial/controller.dart';
import 'package:tradocraft_app/features/tutorial/missions.dart';
import 'package:tradocraft_app/features/tutorial/missions_operations.dart';
import 'package:tradocraft_app/features/tutorial/missions_report.dart';
import 'package:tradocraft_app/features/tutorial/model.dart';
import 'package:tradocraft_app/features/tutorial/simulated_mail.dart';
import 'package:tradocraft_app/features/tutorial/strings.dart';
import 'package:tradocraft_app/features/tutorial/targets.dart';
import 'package:tradocraft_app/l10n/app_localizations.dart';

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

void main() {
  testWidgets('a control in the shown tab goes before one in a hidden tab', (
    tester,
  ) async {
    final c = ProviderContainer();
    addTearDown(c.dispose);
    Future<void> show(int tab) => tester.pumpWidget(
      UncontrolledProviderScope(
        container: c,
        child: Directionality(
          textDirection: TextDirection.ltr,
          child: IndexedStack(
            index: tab,
            children: const [
              TutorialTarget(id: 'price', child: Text('first')),
              TutorialTarget(id: 'price', child: Text('second')),
            ],
          ),
        ),
      ),
    );
    for (final (tab, text) in [(0, 'first'), (1, 'second'), (0, 'first')]) {
      await show(tab);
      final key = c.read(tutorialTargetsProvider)['price'];
      expect(
        find.descendant(of: find.byKey(key!), matching: find.text(text)),
        findsOneWidget,
      );
    }
  });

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

  Future<void> send(
    ProviderContainer c,
    String method,
    String path,
    Object? data, {
    Map<String, String>? query,
  }) async {
    await c
        .read(dioProvider)
        .request<Object?>(
          '/api/v1$path',
          data: data,
          queryParameters: query,
          options: Options(method: method),
        );
    await pumpEventQueue(times: 200);
  }

  test('chapter 20: a barcode, and a count of that product', () async {
    final http = FakeHttp({
      'GET /api/v1/products': (_) => {
        'items': [
          {'id': 'x', 'code': 'CONV-BELT-1M-B', 'active': true},
          {'id': 'p1', 'code': 'CONV-BELT-1M', 'active': true},
        ],
      },
      'GET /api/v1/products/p1': (_) => {'barcodes': <Object>[]},
      'PUT /api/v1/products/p1': (b) => b,
      'GET /api/v1/inventory/counts': (_) => {
        'items': [
          {'id': 'k0', 'product_id': 'p1', 'status': 'cancelled'},
        ],
      },
      'POST /api/v1/inventory/counts': (b) => {
        'count': {'id': 'k1', 'status': 'counting', ...b! as Map},
        'lines': <Object>[],
      },
      'GET /api/v1/inventory/counts/k1': (_) => {
        'count': {'id': 'k1', 'status': 'counting'},
      },
      'POST /api/v1/inventory/counts/k1/post': (_) => {
        'count': {'id': 'k1', 'status': 'posted'},
      },
    });
    final c = _boot(http, active: 'scanning');
    await start(c);
    expect(step(c), 'barcode');
    expect(c.read(tutorialProvider).values, {'cartId': 'p1'});

    // Another code does not count.
    for (final (code, after) in [
      ('123', 'barcode'),
      (tutorialBarcode, 'count'),
    ]) {
      await send(c, 'PUT', '/products/p1', {
        'barcodes': [
          {'code': code},
        ],
      });
      expect(step(c), after);
    }
    // Neither does a count of everything.
    await send(c, 'POST', '/inventory/counts', {'product_id': null});
    expect(step(c), 'count');
    await send(c, 'POST', '/inventory/counts', {'product_id': 'p1'});
    expect(step(c), 'scan');
    await send(c, 'POST', '/inventory/counts/k1/post', const {});
    expect(step(c), 'done');
  });

  test(
    'chapter 22: a meeting needs the ticket, a room and somebody else',
    () async {
      Map<String, Object?> meeting({
        String ticket = 't1',
        bool room = true,
        int people = 2,
        String start = '2027-01-04T08:00:00Z',
      }) => {
        'id': 'e1',
        'starts_at': start,
        'record_id': ticket,
        'status': 'confirmed',
        'resources': [
          if (room) {'id': 'r1', 'kind': 'room'},
        ],
        'attendees': [
          for (var i = 0; i < people; i++) {'id': '$i'},
        ],
      };
      var stored = <Object>[];
      final http = FakeHttp({
        'GET /api/v1/tickets': (_) => {
          'items': [
            {'id': 't1', 'contact_email': tutorialCustomerMail},
          ],
        },
        'GET /api/v1/calendar/resources': (_) => <Object>[],
        'POST /api/v1/calendar/resources': (b) => b,
        'GET /api/v1/calendar/events': (_) => stored,
        'POST /api/v1/calendar/events': (b) => b,
        'PATCH /api/v1/calendar/events/e1': (b) => b,
      });
      final c = _boot(http, active: 'calendar');
      final t = await start(c);
      expect(step(c), 'open');
      t.routeChanged('/calendar');
      await pumpEventQueue(times: 200);
      expect(step(c), 'room');
      await send(c, 'POST', '/calendar/resources', {'kind': 'vehicle'});
      expect(step(c), 'room');
      await send(c, 'POST', '/calendar/resources', {'kind': 'room'});
      expect(step(c), 'plan');
      for (final wrong in [
        meeting(ticket: 't2'),
        meeting(room: false),
        meeting(people: 1),
      ]) {
        await send(c, 'POST', '/calendar/events', wrong);
        expect(step(c), 'plan');
      }
      // The room is added to the meeting afterwards.
      stored = [meeting()];
      await send(c, 'PATCH', '/calendar/events/e1', meeting());
      expect(step(c), 'look');
      expect(c.read(tutorialProvider).values, containsPair('eventId', 'e1'));
      t.next();
      await pumpEventQueue(times: 200);
      expect(step(c), 'move');
      // Another change leaves it at the same time.
      await send(c, 'PATCH', '/calendar/events/e1', meeting());
      expect(step(c), 'move');
      await send(
        c,
        'PATCH',
        '/calendar/events/e1',
        meeting(start: '2027-01-04T09:00:00Z'),
      );
      expect(step(c), 'people');
    },
  );

  test('chapter 23: prices now, prices later and an order of 25', () async {
    Map<String, Object?> set({required bool planned, int breaks = 2}) => {
      'in_effect': !planned,
      'planned': planned,
      'breaks': [
        for (final q in ['1.0000', '25.0000'].take(breaks)) {'min_quantity': q},
      ],
    };
    Map<String, Object?> order(String quantity, {String supplier = 's2'}) => {
      'id': 'po1',
      'supplier_id': supplier,
      'status': 'draft',
      'lines': [
        {'product_id': 'd1', 'quantity': quantity},
      ],
    };
    final http = FakeHttp({
      'GET /api/v1/suppliers': (_) => [
        {'id': 's2', 'code': 'TUT-SUP-B', 'active': true},
      ],
      'GET /api/v1/suppliers/s2/products': (_) => <Object>[],
      'POST /api/v1/suppliers/s2/products/m1': (b) => b,
      'POST /api/v1/suppliers/s2/products/d1': (b) => b,
      'GET /api/v1/suppliers/s2/products/d1/prices': (_) => <Object>[],
      'PUT /api/v1/suppliers/s2/products/d1/prices': (b) => b,
      'GET /api/v1/purchase-orders': (_) => <Object>[],
      'POST /api/v1/purchase-orders': (b) => b,
    });
    final c = _boot(http, active: 'offers');
    await start(c);
    expect(step(c), 'product');
    for (final (id, code, after) in [
      ('m1', 'MOT-3P-055', 'product'),
      ('d1', tutorialDriveCode, 'breaks'),
    ]) {
      await send(c, 'POST', '/suppliers/s2/products/$id', {
        'product_id': id,
        'product_code': code,
      });
      expect(step(c), after);
    }
    const prices = '/suppliers/s2/products/d1/prices';
    for (final (sets, after) in [
      ([set(planned: false, breaks: 1)], 'breaks'),
      ([set(planned: true)], 'breaks'),
      ([set(planned: false)], 'later'),
      ([set(planned: true), set(planned: false)], 'order'),
    ]) {
      await send(c, 'PUT', prices, sets);
      expect(step(c), after);
    }
    for (final (po, after) in [
      (order('24.0000'), 'order'),
      (order('25.0000', supplier: 's1'), 'order'),
      (order('25.0000'), 'read'),
    ]) {
      await send(c, 'POST', '/purchase-orders', po);
      expect(step(c), after);
    }
    expect(c.read(tutorialProvider).values, containsPair('offerPoId', 'po1'));
  });

  test('chapter 24: a machine that costs a part each month', () async {
    Map<String, Object?> invoice(String number) => {
      'id': 'i3',
      'invoice_number': number,
    };
    Map<String, Object?> asset(String status, {int months = 0}) => {
      'id': 'a1',
      'status': status,
      'posted': [
        for (var i = 0; i < months; i++) {'amount': '200'},
      ],
    };
    final http = FakeHttp({
      'GET /api/v1/accounting/settings': (_) => {'automatic_posting': true},
      'GET /api/v1/accounting/asset-categories': (_) => <Object>[],
      'POST /api/v1/accounting/asset-categories': (b) => b,
      'GET /api/v1/supplier-invoices': (_) => {
        // The search also finds a number that only contains it.
        'items': [invoice('TUT-INV-0031')],
      },
      'POST /api/v1/supplier-invoices': (b) => b,
      'GET /api/v1/supplier-invoices/i3': (_) => {
        ...invoice('TUT-INV-003'),
        'status': 'draft',
      },
      'POST /api/v1/supplier-invoices/i3/approve': (b) => b,
      'GET /api/v1/accounting/assets': (_) => {'items': <Object>[], 'total': 0},
      'POST /api/v1/supplier-invoices/i3/lines/l1/assets': (b) => b,
      'GET /api/v1/accounting/assets/a1': (_) => asset('draft'),
      'POST /api/v1/accounting/assets/a1/activate': (b) => b,
      'POST /api/v1/accounting/depreciation': (b) => b,
      'GET /api/v1/accounting/reports/statement': (_) => {
        'kind': 'profit_loss',
      },
    });
    final c = _boot(http, active: 'assets');
    await start(c);
    expect(step(c), 'category');
    for (final (path, body, after) in [
      ('/accounting/asset-categories', {'id': 'c1'}, 'invoice'),
      ('/supplier-invoices', invoice('TUT-INV-004'), 'invoice'),
      ('/supplier-invoices', invoice('TUT-INV-003'), 'approve'),
      ('/supplier-invoices/i3/approve', invoice('TUT-INV-003'), 'create'),
      ('/supplier-invoices/i3/lines/l1/assets', [asset('draft')], 'activate'),
      ('/accounting/assets/a1/activate', asset('active'), 'plan'),
    ]) {
      await send(c, 'POST', path, body);
      expect(step(c), after);
    }
    expect(c.read(tutorialProvider).values, containsPair('assetId', 'a1'));
    c.read(tutorialProvider.notifier).next();
    await pumpEventQueue();
    expect(step(c), 'month');
    // The month that is over has nothing for a machine that is new.
    for (final (posted, after) in [(0, 'month'), (1, 'profit')]) {
      await send(c, 'POST', '/accounting/depreciation', {'posted': posted});
      expect(step(c), after);
    }
    await send(c, 'GET', '/accounting/reports/statement', null);
    expect(step(c), 'read');
  });

  test('chapter 25: a budget, an order over it and a second budget', () async {
    Map<String, Object?> line(String account, String total, {String? centre}) =>
        {
          'id': 'l$account',
          'account_code': account,
          'total': total,
          'analytics': [
            if (centre != null) {'analytic_account_id': centre},
          ],
        };
    Map<String, Object?> budget(String id, {String status = 'draft'}) => {
      'budget': {'id': id, 'status': status},
      'lines': <Object>[],
    };
    Map<String, Object?> order({String? centre}) => {
      'id': 'po1',
      'status': 'draft',
      'analytics': [
        if (centre != null) {'analytic_account_id': centre},
      ],
    };
    final http = FakeHttp({
      'GET /api/v1/accounting/settings': (_) => {'automatic_posting': true},
      'GET /api/v1/accounting/analytic-accounts': (_) => [
        {'id': 'w0', 'code': 'WORK2', 'active': true},
      ],
      'POST /api/v1/accounting/analytic-accounts': (b) => b,
      // Only the first budget is there, also when the copy is looked for.
      'GET /api/v1/accounting/budgets': (_) => <Object>[],
      'POST /api/v1/accounting/budgets': (b) => b,
      for (final id in ['b1', 'b2']) ...{
        'GET /api/v1/accounting/budgets/$id': (_) => budget(id),
        'POST /api/v1/accounting/budgets/$id/lines': (b) => b,
        'PUT /api/v1/accounting/budgets/$id/lines/l6000': (b) => b,
        'POST /api/v1/accounting/budgets/$id/approve': (b) => b,
      },
      'GET /api/v1/accounting/budget-report': (_) => <String, Object?>{},
      'GET /api/v1/purchase-orders': (_) => [
        {'id': 'po0'},
      ],
      'GET /api/v1/purchase-orders/po0': (_) => order(),
      'GET /api/v1/purchase-orders/po1': (_) => order(centre: 'w1'),
      'POST /api/v1/purchase-orders': (b) => b,
      'POST /api/v1/purchase-orders/po1/approve': (b) => b,
    });
    final c = _boot(http, active: 'budgets');
    await start(c);
    expect(step(c), 'centre');
    Future<void> play(List<(String, String, Object?, String)> calls) async {
      for (final (method, path, body, after) in calls) {
        await send(c, method, path, body);
        expect(step(c), after);
      }
    }

    const budgets = '/accounting/budgets';
    await play([
      (
        'POST',
        '/accounting/analytic-accounts',
        {'id': 'w2', 'code': 'OFFICE', 'active': true},
        'centre',
      ),
      (
        'POST',
        '/accounting/analytic-accounts',
        {'id': 'w1', 'code': 'WORK', 'active': true},
        'budget',
      ),
      ('POST', budgets, budget('b1'), 'year'),
      ('POST', '$budgets/b1/lines', line('6000', '500'), 'year'),
      ('POST', '$budgets/b1/lines', line('6100', '2400'), 'workshop'),
      ('POST', '$budgets/b1/lines', line('6000', '500'), 'workshop'),
      (
        'POST',
        '$budgets/b1/lines',
        line('6000', '500', centre: 'w1'),
        'approve',
      ),
      ('POST', '$budgets/b1/approve', {'status': 'approved'}, 'compare'),
      ('GET', '/accounting/budget-report', null, 'read'),
    ]);
    c.read(tutorialProvider.notifier).next();
    await pumpEventQueue();
    await play([
      ('POST', '/purchase-orders', order(), 'order'),
      ('POST', '/purchase-orders', order(centre: 'w1'), 'warning'),
    ]);
    c.read(tutorialProvider.notifier).next();
    await pumpEventQueue();
    await play([
      ('POST', budgets, budget('b2'), 'raise'),
      (
        'PUT',
        '$budgets/b2/lines/l6000',
        line('6000', '500.00', centre: 'w1'),
        'raise',
      ),
      (
        'PUT',
        '$budgets/b2/lines/l6000',
        line('6000', '1000.00', centre: 'w1'),
        'again',
      ),
      // The first budget is not the one to approve now.
      ('POST', '$budgets/b1/approve', {'status': 'approved'}, 'again'),
      ('POST', '$budgets/b2/approve', {'status': 'approved'}, 'buy'),
      ('POST', '/purchase-orders/po1/approve', order(centre: 'w1'), 'done'),
    ]);
  });

  test('chapter 26: a big order, its proposals and nothing left', () async {
    Map<String, Object?> proposal(
      String kind,
      String code, {
      String? order,
      String status = 'converted',
    }) => {
      'kind': kind,
      'product_code': code,
      'status': status,
      'converted_to': order,
    };
    Map<String, Object?> order(String status) => {
      'order': {'id': 'o1', 'status': status},
      'lines': <Object>[],
    };
    final sent = <Object?>[];
    final late = proposal('reschedule_in', 'VFD-3P-055', status: 'open');
    var toMove = [late];
    final http = FakeHttp({
      'GET /api/v1/orders': (_) => {'items': <Object>[]},
      'GET /api/v1/products': (_) => {
        'items': [
          {'id': 'p1', 'code': 'CONV-BELT-1M'},
        ],
      },
      'GET /api/v1/customers': (_) => {
        'items': [
          {'id': 'c1', 'code': 'TUT-CUST'},
        ],
      },
      'GET /api/v1/quotations': (_) => {'items': <Object>[]},
      'POST /api/v1/quotations': (b) {
        sent.add(b);
        return {'id': 'q1', 'status': 'draft'};
      },
      'POST /api/v1/quotations/q1/send': (_) => {'id': 'q1'},
      'POST /api/v1/quotations/q1/convert': (_) => order('draft'),
      'GET /api/v1/orders/o1': (_) => order('draft'),
      'POST /api/v1/orders/o1/send': (_) => order('sent'),
      'POST /api/v1/orders/o1/confirm': (_) => order('confirmed'),
      'GET /api/v1/mrp/proposals': (_) => toMove,
      'POST /api/v1/mrp/runs': (b) => b,
      'POST /api/v1/mrp/proposals/x/convert': (b) => b,
      'GET /api/v1/purchase-orders/po1': (_) => {'status': 'draft'},
      'POST /api/v1/purchase-orders/po1/approve': (b) => b,
    });
    final c = _boot(http, active: 'planning');
    await start(c);
    expect(step(c), 'order');
    await c.read(tutorialProvider.notifier).runAction();
    await pumpEventQueue();
    expect(sent, [
      {
        'customer_id': 'c1',
        'notes': 'TUT-PLAN',
        'lines': [
          {'product_id': 'p1', 'quantity': '32'},
        ],
      },
    ]);
    expect(step(c), 'run');
    await send(c, 'POST', '/mrp/runs', {'proposals': 3});
    expect(step(c), 'read');
    c.read(tutorialProvider.notifier).next();
    await pumpEventQueue();
    const convert = '/mrp/proposals/x/convert';
    for (final (path, body, after) in [
      // Another proposal than the one of the step does not finish it.
      (convert, proposal('purchase', 'MOT-3P-055', order: 'po0'), 'build'),
      (convert, proposal('production', 'CONV-BELT-1M', order: 'm1'), 'buy'),
      (convert, proposal('purchase', 'MOT-3P-055', order: 'po1'), 'approve'),
      ('/purchase-orders/po1/approve', null, 'sooner'),
      (convert, late, 'again'),
      ('/mrp/runs', null, 'done'),
    ]) {
      if (after == 'again') toMove = [];
      await send(
        c,
        'POST',
        path,
        path == convert
            ? {'proposal': body, 'converted_to': body!['converted_to']}
            : {'ok': true},
      );
      expect(step(c), after);
    }
  });

  test('chapter 26: with nothing to move, that step is done already', () async {
    final mission = allMissions.firstWhere((m) => m.id == 'planning');
    final probe = mission.steps.firstWhere((s) => s.id == 'sooner').probe!;
    final context = MissionContext();
    expect(probe.done(<Object>[], context), isTrue);
    expect(
      probe.done([
        {'kind': 'reschedule_out'},
      ], context),
      isFalse,
    );
  });

  test('chapter 27: a parcel, its repair and the way back', () async {
    Map<String, Object?> repair(String status, {String findings = ''}) => {
      'repair': {
        'id': 'r1',
        'customer_id': 'c1',
        'status': status,
        'findings': findings,
      },
    };
    Map<String, Object?> parcel(
      String id, {
      String? customer,
      String status = 'registered',
      List<Object> repairs = const [],
    }) => {
      'package': {'id': id, 'customer_id': customer, 'status': status},
      'repairs': repairs,
    };
    final sent = <Object?>[];
    var now = repair('announced');
    final http = FakeHttp({
      'GET /api/v1/repairs': (_) => {'items': <Object>[]},
      'GET /api/v1/customers': (_) => {
        'items': [
          {'id': 'c1', 'code': 'TUT-CUST'},
        ],
      },
      'GET /api/v1/products': (_) => {
        'items': [
          {'id': 'p1', 'code': 'CONV-BELT-1M', 'name': 'Conveyor'},
        ],
      },
      'POST /api/v1/repairs': (b) {
        sent.add(b);
        return now;
      },
      'GET /api/v1/packages': (_) => {
        'items': [parcel('k0', customer: 'c9')['package']],
      },
      'POST /api/v1/packages': (b) => b,
      'GET /api/v1/packages/k1': (_) => parcel('k1'),
      'POST /api/v1/packages/k1/open': (b) => b,
      'GET /api/v1/packages/k3': (_) => parcel('k3'),
      'POST /api/v1/packages/k3/open': (b) => b,
      'POST /api/v1/packages/k1/repairs': (b) => b,
      'GET /api/v1/repairs/r1': (_) => now,
      'POST /api/v1/repairs/r1/route': (b) => b,
      'POST /api/v1/repairs/r1/status': (b) => b,
      'PUT /api/v1/repairs/r1/findings': (b) => b,
    });
    final c = _boot(http, active: 'repairs');
    await start(c);
    expect(step(c), 'announce');
    await c.read(tutorialProvider.notifier).runAction();
    await pumpEventQueue();
    expect(sent, [
      {
        'customer_id': 'c1',
        'product_id': 'p1',
        'product_description': 'Conveyor',
        'fault_description': 'The belt stops after ten minutes.',
        'customer_reference': 'TUT-REPAIR',
        'announced': true,
      },
    ]);
    expect(step(c), 'register');
    for (final (method, path, body, after) in [
      // A parcel of somebody else, or of nobody, is not the one.
      ('POST', '/packages', parcel('k2'), 'register'),
      ('POST', '/packages', parcel('k3', customer: 'c1'), 'open'),
      // Opened as something else, the parcel is closed: the next one counts.
      (
        'POST',
        '/packages/k3/open',
        parcel('k3', customer: 'c1', status: 'closed'),
        'open',
      ),
      ('POST', '/packages', parcel('k1', customer: 'c1'), 'open'),
      (
        'POST',
        '/packages/k1/open',
        parcel('k1', customer: 'c1', status: 'opened'),
        'match',
      ),
      ('POST', '/packages/k1/repairs', repair('received'), 'route'),
      ('POST', '/repairs/r1/route', repair('routed'), 'start'),
      ('POST', '/repairs/r1/status', repair('in_progress'), 'findings'),
      ('PUT', '/repairs/r1/findings', repair('in_progress'), 'findings'),
      (
        'PUT',
        '/repairs/r1/findings',
        repair('in_progress', findings: 'worn'),
        'ready',
      ),
      // Waiting for a part does not finish the repair.
      ('POST', '/repairs/r1/status', repair('waiting_parts'), 'ready'),
      ('POST', '/repairs/r1/status', repair('completed'), 'ship'),
      ('POST', '/repairs/r1/status', repair('shipped'), 'done'),
    ]) {
      if (path != '/packages') now = body.containsKey('repair') ? body : now;
      await send(c, method, path, body);
      expect(step(c), after);
    }
  });

  test('chapter 27 goes on with the repair that the parcel has', () async {
    final asked = <Object?>[];
    final http = FakeHttp({
      'GET /api/v1/repairs': (_) => {
        'items': [
          {
            'id': 'r1',
            'customer_id': 'c1',
            'customer_reference': 'TUT-REPAIR',
            'status': 'announced',
          },
        ],
      },
      'GET /api/v1/packages': (_) => {
        'items': [
          {'id': 'k1', 'customer_id': 'c1', 'status': 'linked'},
        ],
      },
      'GET /api/v1/packages/k1': (_) => {
        'package': {'id': 'k1', 'customer_id': 'c1', 'status': 'linked'},
        // A new repair was made from the parcel, instead of matching.
        'repairs': [
          {'id': 'r2', 'status': 'received'},
        ],
      },
      'GET /api/v1/repairs/r2': (_) {
        asked.add('r2');
        return {
          'repair': {'id': 'r2', 'customer_id': 'c1', 'status': 'received'},
        };
      },
    });
    final c = _boot(http, active: 'repairs');
    await start(c);
    expect(step(c), 'route');
    expect(asked, isNotEmpty);
  });

  test('chapter 28: a job at the customer, from plan to report', () async {
    Map<String, Object?> job({
      String status = 'in_progress',
      List<Object> who = const ['tom'],
      int done = 0,
      List<Object> logs = const [],
      List<Object> parts = const [],
      Object? signature,
    }) => {
      'job': {
        'id': 'j1',
        'status': status,
        'technicians': who,
        'tasks_total': 2,
        'tasks_done': done,
      },
      'work_logs': logs,
      'parts': parts,
      'signature': signature,
    };
    var now = job(status: 'planned');
    final http = FakeHttp({
      'GET /api/v1/field/jobs': (_) => [
        // A cancelled job, and one without a technician, are not the one to go on with.
        {...job(status: 'cancelled')['job']! as Map, 'id': 'j8'},
        {...job(who: const [])['job']! as Map, 'id': 'j9'},
      ],
      'POST /api/v1/field/jobs': (b) => b,
      'GET /api/v1/field/jobs/j1': (_) => now,
      for (final path in [
        'start',
        'tasks/t1/done',
        'tasks/t2/done',
        'work-logs',
        'parts',
        'signature/declined',
        'complete',
      ])
        'POST /api/v1/field/jobs/j1/$path': (b) => b,
    });
    final c = _boot(http, active: 'service');
    await start(c);
    expect(step(c), 'plan');
    await send(c, 'POST', '/field/jobs', job(status: 'planned', who: const []));
    expect(step(c), 'plan');
    await send(c, 'POST', '/field/jobs', now);
    expect(step(c), 'start');
    for (final (path, body, after) in [
      ('start', job(), 'tasks'),
      ('tasks/t1/done', job(done: 1), 'tasks'),
      ('tasks/t2/done', job(done: 2), 'time'),
      ('work-logs', job(logs: const ['1 hour']), 'part'),
      ('parts', job(parts: const ['bolts']), 'sign'),
      // The customer may refuse to sign.
      (
        'signature/declined',
        job(signature: const {'declined': true}),
        'complete',
      ),
      ('complete', job(status: 'completed'), 'report'),
    ]) {
      now = body;
      await send(c, 'POST', '/field/jobs/j1/$path', body);
      expect(step(c), after);
    }
    c.read(tutorialProvider.notifier).next();
    expect(step(c), 'done');
  });

  test('chapter 28 sees a technician who was added afterwards', () async {
    var technicians = <Object>[];
    Map<String, Object?> job() => {
      'id': 'j1',
      'status': 'planned',
      'technicians': technicians,
      'tasks_total': 1,
      'tasks_done': 0,
    };
    final http = FakeHttp({
      'GET /api/v1/field/jobs': (_) => [job()],
      'GET /api/v1/field/jobs/j1': (_) => {'job': job()},
      'PUT /api/v1/field/jobs/j1': (_) => {'job': job()},
    });
    final c = _boot(http, active: 'service');
    await start(c);
    expect(step(c), 'plan');
    technicians = ['tom'];
    await send(c, 'PUT', '/field/jobs/j1', null);
    expect(step(c), 'start');
  });

  test(
    'chapter 29: a paid invoice is credited, and the money is owed',
    () async {
      Map<String, Object?> document(
        String id,
        String kind, {
        String status = 'posted',
        String customer = 'Brightwheel Logistics BV',
      }) => {
        'document': {
          'id': id,
          'kind': kind,
          'status': status,
          'customer_name': customer,
        },
      };
      // The company also has a credit note for somebody else: that one never counts.
      final notes = <Object?>[
        document('o1', 'credit_note', customer: 'Other NV')['document'],
      ];
      final http = FakeHttp({
        'GET /api/v1/customer-invoices': (_) => notes,
        'GET /api/v1/customer-invoices/o2': (_) =>
            document('o2', 'invoice', customer: 'Other NV'),
        'GET /api/v1/customer-invoices/i1': (_) => document('i1', 'invoice'),
        'GET /api/v1/customer-invoices/i2': (_) =>
            document('i2', 'invoice', status: 'draft'),
        'POST /api/v1/customer-invoices/credits': (b) => b,
        'POST /api/v1/customer-invoices/i2/post': (b) => b,
        'POST /api/v1/customer-invoices/n2/post': (b) => b,
        'GET /api/v1/accounting/aged-balances': (_) => {
          'partners': [
            {'partner_type': 'customer'},
          ],
        },
      });
      final c = _boot(http, active: 'credit');
      await start(c);
      expect(step(c), 'open');
      await send(c, 'GET', '/customer-invoices/o2', null);
      expect(step(c), 'open');
      // A draft cannot be credited.
      await send(c, 'GET', '/customer-invoices/i2', null);
      expect(step(c), 'open');
      await send(c, 'GET', '/customer-invoices/i1', null);
      expect(step(c), 'draft');
      await send(
        c,
        'POST',
        '/customer-invoices/credits',
        document('n1', 'credit_note', status: 'draft'),
      );
      expect(step(c), 'post');
      // Posting an invoice is something else; a second draft of the credit note counts.
      await send(
        c,
        'POST',
        '/customer-invoices/i2/post',
        document('i2', 'invoice'),
      );
      expect(step(c), 'post');
      await send(
        c,
        'POST',
        '/customer-invoices/n2/post',
        document('n2', 'credit_note'),
      );
      expect(step(c), 'owed');
      await send(c, 'GET', '/accounting/aged-balances', null);
      expect(step(c), 'settle');
    },
  );

  test(
    'chapter 29: a credit note that replaces a discarded draft counts',
    () async {
      Map<String, String> note(String id, String status) => {
        'id': id,
        'kind': 'credit_note',
        'status': status,
        'customer_name': 'Brightwheel Logistics BV',
      };
      var notes = [note('n1', 'draft')];
      final http = FakeHttp({'GET /api/v1/customer-invoices': (_) => notes});
      final c = _boot(http, active: 'credit');
      await start(c);
      expect(step(c), 'post');
      // While the tutorial is paused, the draft is discarded and a new one is posted.
      c.read(tutorialProvider.notifier).pause();
      notes = [note('n2', 'posted')];
      await start(c);
      expect(step(c), 'owed');
    },
  );

  test('chapter 30: a return is for one period, and has entries', () async {
    const grids = [
      {'grid': '45', 'amount': '14500.00'},
      {'grid': '72', 'amount': '3748.50'},
    ];
    // Without a period the return covers the whole year, which is what the app asks for first.
    var report = <String, Object?>{
      'grids': grids,
      'problems': [
        {'code': 'period'},
      ],
    };
    var lines = <Object>[];
    var customers = <Object>[
      {'name': 'Another customer'},
    ];
    const returnPath = '/accounting/reports/belgian-vat-return';
    final http = FakeHttp({
      'GET /api/v1/accounting/fiscal-years': (_) => [
        {'id': 'y1'},
      ],
      'GET /api/v1$returnPath?fiscal_year_id=y1': (_) => report,
      'GET /api/v1$returnPath': (_) => report,
      'GET /api/v1$returnPath/lines': (_) => {'lines': lines},
      'GET /api/v1/accounting/belgian-client-listing': (_) => {
        'lines': customers,
      },
    });
    final c = _boot(http, active: 'vat');
    await start(c);
    expect(step(c), 'open');
    await send(c, 'GET', returnPath, null);
    expect(step(c), 'month');
    // Still not one period.
    await send(c, 'GET', returnPath, null);
    expect(step(c), 'month');
    // A month without invoices has no warning, and no amounts either.
    report = {'grids': <Object>[], 'problems': <Object>[]};
    await send(c, 'GET', returnPath, null);
    expect(step(c), 'month');
    // Nor is a month with only the purchases the one to read the sale in.
    report = {
      'grids': [
        {'grid': '59', 'amount': '3748.50'},
      ],
      'problems': <Object>[],
    };
    await send(c, 'GET', returnPath, null);
    expect(step(c), 'month');
    // Other warnings, such as a draft, do not stop the story.
    report = {
      'grids': grids,
      'problems': [
        {'code': 'drafts'},
      ],
    };
    await send(c, 'GET', returnPath, null);
    expect(step(c), 'sales');
    c.read(tutorialProvider.notifier).next();
    expect(step(c), 'behind');
    await send(c, 'GET', '$returnPath/lines', null, query: {'grid': '59'});
    expect(step(c), 'behind');
    lines = [
      {'entry_id': 'e1'},
    ];
    // The entries of the sale are not the ones the step is about.
    await send(c, 'GET', '$returnPath/lines', null, query: {'grid': '45'});
    expect(step(c), 'behind');
    await send(c, 'GET', '$returnPath/lines', null, query: {'grid': '59'});
    expect(step(c), 'result');
    c.read(tutorialProvider.notifier).next();
    expect(step(c), 'clients');
    // It opens on last year, which may have other customers.
    await send(c, 'GET', '/accounting/belgian-client-listing', null);
    expect(step(c), 'clients');
    customers = [
      {'name': 'Brightwheel Logistics BV'},
    ];
    await send(c, 'GET', '/accounting/belgian-client-listing', null);
    expect(step(c), 'listing');
  });

  test('chapter 30 also starts when the invoices are from last year', () async {
    const path = 'GET /api/v1/accounting/reports/belgian-vat-return';
    final c = _boot(
      FakeHttp({
        'GET /api/v1/accounting/fiscal-years': (_) => [
          {'id': 'new'},
          {'id': 'old'},
        ],
        '$path?fiscal_year_id=new': (_) => {'grids': <Object>[]},
        '$path?fiscal_year_id=old': (_) => {
          'grids': [
            {'grid': '45', 'amount': '14500.00'},
          ],
        },
      }),
      active: 'vat',
    );
    await start(c);
    expect(step(c), 'open');
  });

  test('chapter 30 says it is for Belgium when there is no return', () async {
    final c = _boot(FakeHttp({}), active: 'vat');
    await start(c);
    expect(step(c), 'needs');
  });

  test(
    'chapter 31: the next year, the official ledger and the profit',
    () async {
      final years = [
        {'id': 'y1', 'closed_at': null},
      ];
      var mode = 'export';
      const path = '/accounting/fiscal-years';
      final http = FakeHttp({
        'GET /api/v1$path': (_) => years,
        'POST /api/v1$path': (b) {
          final earlier = '${(b! as Map)['start_date']}'.startsWith('2025');
          final year = {'id': earlier ? 'y0' : 'y2', 'closed_at': null};
          years.add(year);
          return year;
        },
        'GET /api/v1$path/y0/close-preview': (_) => {
          'income': '-0',
          'warnings': <Object>[],
        },
        'GET /api/v1$path/y1/close-preview': (_) => {
          'income': '14300.00',
          'warnings': [
            if (!years.any((y) => y['id'] == 'y2')) {'code': 'no_next_year'},
          ],
        },
        'GET /api/v1$path/y2/close-preview': (_) => {
          'income': '-0',
          'warnings': [
            {'code': 'no_next_year'},
          ],
        },
        'GET /api/v1/accounting/settings': (_) => {'mode': mode},
        'PUT /api/v1/accounting/settings': (b) => {
          'mode': mode = '${(b! as Map)['mode']}',
        },
      });
      final c = _boot(http, active: 'yearEnd');
      await start(c);
      expect(step(c), 'open');
      await send(c, 'GET', path, null);
      expect(step(c), 'next', reason: 'the story has no next year yet');
      await send(c, 'POST', path, {'start_date': '2025-01-01'});
      expect(step(c), 'next', reason: 'an earlier year is not the next one');
      await send(c, 'POST', path, {'start_date': '2027-01-01'});
      expect(step(c), 'official');
      await send(c, 'PUT', '/accounting/settings', {'mode': 'export'});
      expect(step(c), 'official');
      await send(c, 'PUT', '/accounting/settings', {'mode': 'book_of_record'});
      expect(step(c), 'close');
      // The new year is empty: the profit is in the other one.
      await send(c, 'GET', '$path/y2/close-preview', null);
      expect(step(c), 'close');
      await send(c, 'GET', '$path/y1/close-preview', null);
      expect(step(c), 'result');
    },
  );

  test('chapter 31 skips the year and the ledger that are there', () async {
    const path = '/api/v1/accounting/fiscal-years';
    final c = _boot(
      FakeHttp({
        'GET $path': (_) => [
          {'id': 'y1', 'closed_at': null},
        ],
        'GET $path/y1/close-preview': (_) => {
          'income': '14300.00',
          'warnings': <Object>[],
        },
        'GET /api/v1/accounting/settings': (_) => {'mode': 'book_of_record'},
      }),
      active: 'yearEnd',
    );
    await start(c);
    expect(step(c), 'open');
    await send(c, 'GET', '/accounting/fiscal-years', null);
    expect(step(c), 'close');
  });

  test('chapter 31 needs an invoice in the books', () async {
    final c = _boot(FakeHttp({}), active: 'yearEnd');
    await start(c);
    expect(step(c), 'needs');
  });

  test('chapter 32: the transport is spread over the goods', () async {
    final invoice = {
      'id': 't1',
      'invoice_number': 'TUT-INV-004',
      'status': 'draft',
    };
    var landed = <Map<String, Object?>>[];
    const line = '/supplier-invoices/t1/lines/l1/landed-cost';
    final http = FakeHttp({
      'GET /api/v1/landed-costs/receipt-lines': (_) => [
        {'id': 'r1'},
      ],
      'GET /api/v1/supplier-invoices': (_) => {'items': <Object>[]},
      'POST /api/v1/supplier-invoices': (b) => {
        ...invoice,
        'invoice_number': (b! as Map)['invoice_number'],
      },
      'GET /api/v1/supplier-invoices/t1': (_) => invoice,
      'POST /api/v1/supplier-invoices/t1/approve': (_) => {
        ...invoice,
        'status': 'approved',
      },
      'GET /api/v1/supplier-invoices/t1/landed-costs': (_) => landed,
      'POST /api/v1$line/preview': (b) => {'basis': (b! as Map)['basis']},
      'POST /api/v1$line': (b) {
        landed = [
          {'id': 'c1', 'basis': (b! as Map)['basis'], 'cancelled_at': null},
        ];
        return landed.first;
      },
      'GET /api/v1/inventory/valuation': (_) => {
        'lines': [
          {'product_id': 'v1', 'product_code': 'VFD-3P-055'},
          {'product_id': 'm1', 'product_code': 'MOT-3P-055'},
        ],
      },
      'GET /api/v1/inventory/products/v1/cost': (_) => <String, Object>{},
      'GET /api/v1/inventory/products/m1/cost': (_) => <String, Object>{},
    });
    final c = _boot(http, active: 'landed');
    await start(c);
    expect(step(c), 'invoice');
    await send(c, 'POST', '/supplier-invoices', {'invoice_number': 'OTHER'});
    expect(step(c), 'invoice');
    await send(c, 'POST', '/supplier-invoices', {
      'invoice_number': 'TUT-INV-004',
    });
    expect(step(c), 'approve');
    await send(c, 'POST', '/supplier-invoices/t1/approve', <String, Object>{});
    expect(step(c), 'choose');
    await send(c, 'POST', '$line/preview', {'basis': 'value'});
    expect(step(c), 'choose', reason: 'the story counts per piece');
    await send(c, 'POST', '$line/preview', {'basis': 'quantity'});
    expect(step(c), 'book');
    // Back in the dialog, the basis can still be changed before booking.
    await send(c, 'POST', line, {'basis': 'value'});
    expect(step(c), 'book', reason: 'booked by value: to take back');
    await send(c, 'POST', line, {'basis': 'quantity'});
    expect(step(c), 'result');
    // Then the stock value, and the motor in it.
    c.read(tutorialProvider.notifier).next();
    expect(step(c), 'value');
    await send(c, 'GET', '/inventory/valuation', null);
    expect(step(c), 'motor');
    expect(c.read(tutorialProvider).values['motorId'], 'm1');
    await send(c, 'GET', '/inventory/products/v1/cost', null);
    expect(step(c), 'motor', reason: 'another product');
    await send(c, 'GET', '/inventory/products/m1/cost', null);
    expect(step(c), 'why');
    c.read(tutorialProvider.notifier).next();
    expect(step(c), 'done');
  });

  test('chapter 32 goes on where the transport was left', () async {
    FakeHttp http(String basis, [Object? cancelledAt]) => FakeHttp({
      'GET /api/v1/landed-costs/receipt-lines': (_) => [
        {'id': 'r1'},
      ],
      'GET /api/v1/supplier-invoices': (_) => {
        'items': [
          {'id': 't1', 'invoice_number': 'TUT-INV-004'},
        ],
      },
      'GET /api/v1/supplier-invoices/t1': (_) => {'status': 'approved'},
      'GET /api/v1/supplier-invoices/t1/landed-costs': (_) => [
        {'id': 'c1', 'basis': basis, 'cancelled_at': cancelledAt},
      ],
    });
    final spread = _boot(http('quantity'), active: 'landed');
    await start(spread);
    expect(step(spread), 'result');
    final byValue = _boot(http('value'), active: 'landed');
    await start(byValue);
    expect(step(byValue), 'choose');
    final takenBack = _boot(
      http('quantity', '2026-12-27T10:00:00Z'),
      active: 'landed',
    );
    await start(takenBack);
    expect(step(takenBack), 'choose');
  });

  test('chapter 32 needs received goods', () async {
    final c = _boot(
      FakeHttp({'GET /api/v1/landed-costs/receipt-lines': (_) => <Object>[]}),
      active: 'landed',
    );
    await start(c);
    expect(step(c), 'needs');
  });

  Map<String, Object?> main(Map<String, String> places) => {
    'id': 'w1',
    'code': 'MAIN',
    'locations': [
      for (final p in places.entries)
        {'id': p.key, 'code': p.key, 'active': true, 'purpose': p.value},
    ],
  };

  test('chapter 33: the motors go through the door to their rack', () async {
    var places = {'MAIN': 'storage'};
    var stored = <Map<String, Object?>>[];
    final http = FakeHttp({
      'GET /api/v1/mrp/proposals': (_) => [
        {
          'kind': 'purchase',
          'product_code': 'VFD-3P-055',
          'converted_to': 'po1',
        },
        {
          'kind': 'purchase',
          'product_code': 'MOT-3P-055',
          'converted_to': 'po2',
        },
      ],
      'GET /api/v1/purchase-orders/po2': (_) => {
        'id': 'po2',
        'status': 'approved',
      },
      'POST /api/v1/purchase-orders/po2/receipts': (_) => {'id': 'r1'},
      'GET /api/v1/inventory/warehouses': (_) => [main(places)],
      'GET /api/v1/inventory/put-away/rules': (_) => <Object>[],
      'POST /api/v1/inventory/put-away/rules': (b) => b,
      'GET /api/v1/inventory/stock': (_) => {'items': stored},
      'GET /api/v1/inventory/put-away': (_) => {
        'lines': [
          if (stored.isEmpty)
            {'product_code': 'MOT-3P-055', 'product_id': 'm1'},
        ],
      },
      'GET /api/v1/inventory/scan': (_) => {
        'matches': [
          {'kind': 'product', 'product_code': 'MOT-3P-055'},
        ],
      },
      'POST /api/v1/inventory/put-away': (b) {
        stored = [
          {
            'product_id': 'm1',
            'product_code': 'MOT-3P-055',
            'location': 'MAIN/M-01',
            'on_hand': '13.0000',
          },
        ];
        return {'product_code': 'MOT-3P-055', 'product_id': 'm1'};
      },
    });
    final c = _boot(http, active: 'putAway');
    await start(c);
    expect(step(c), 'places');
    expect(c.read(tutorialProvider).values['motorPoId'], 'po2');
    places = {...places, 'IN': 'storage'};
    await send(c, 'GET', '/inventory/warehouses', null);
    expect(step(c), 'places', reason: 'the rack is still missing');
    places = {...places, 'M-01': 'storage'};
    await send(c, 'GET', '/inventory/warehouses', null);
    expect(step(c), 'receiving');
    places = {'IN': 'receiving', 'M-01': 'receiving'};
    await send(c, 'GET', '/inventory/warehouses', null);
    expect(step(c), 'receiving', reason: 'no rule can send goods to M-01');
    places = {...places, 'M-01': 'storage'};
    await send(c, 'GET', '/inventory/warehouses', null);
    expect(step(c), 'rule');
    const rules = '/inventory/put-away/rules';
    for (final other in ['MAIN/MAIN', 'TUT/M-01']) {
      await send(c, 'POST', rules, {
        'product_code': 'MOT-3P-055',
        'location': other,
      });
      expect(step(c), 'rule', reason: other);
    }
    await send(c, 'POST', rules, {
      'product_code': 'MOT-3P-055',
      'location': 'MAIN/M-01',
    });
    expect(step(c), 'receive');
    await send(c, 'POST', '/purchase-orders/po2/receipts', <String, Object>{});
    expect(step(c), 'list');
    await send(c, 'GET', '/inventory/put-away', null);
    expect(step(c), 'goods');
    await send(c, 'GET', '/inventory/scan', null);
    expect(step(c), 'rack');
    await send(c, 'POST', '/inventory/put-away', <String, Object>{});
    expect(step(c), 'stock');
    expect(c.read(tutorialProvider).values['motorId'], 'm1');
    c.read(tutorialProvider.notifier).next();
    expect(step(c), 'done');
  });

  test('chapter 33 can be done without a scan, and goes on later', () async {
    var stored = <Map<String, Object?>>[];
    final http = FakeHttp({
      'GET /api/v1/mrp/proposals': (_) => [
        {
          'kind': 'purchase',
          'product_code': 'MOT-3P-055',
          'converted_to': 'po2',
        },
      ],
      'GET /api/v1/purchase-orders/po2': (_) => {
        'id': 'po2',
        'status': 'received',
      },
      'GET /api/v1/inventory/warehouses': (_) => [
        main({'IN': 'receiving', 'M-01': 'storage'}),
      ],
      'GET /api/v1/inventory/put-away/rules': (_) => [
        {'product_code': 'MOT-3P-055', 'location': 'MAIN/M-01'},
      ],
      'GET /api/v1/inventory/stock': (_) => {'items': stored},
      'GET /api/v1/inventory/put-away': (_) => {
        'lines': [
          if (stored.isEmpty)
            {'product_code': 'MOT-3P-055', 'product_id': 'm1'},
        ],
      },
      'POST /api/v1/inventory/put-away': (_) {
        stored = [
          {
            'product_id': 'm1',
            'product_code': 'MOT-3P-055',
            // Another place than the rack is fine too.
            'location': 'MAIN/MAIN',
            'on_hand': '13.0000',
          },
        ];
        return {'product_code': 'MOT-3P-055', 'product_id': 'm1'};
      },
    });
    final c = _boot(http, active: 'putAway');
    await start(c);
    expect(step(c), 'list', reason: 'everything before it was done earlier');
    await send(c, 'GET', '/inventory/put-away', null);
    expect(step(c), 'goods');
    await send(c, 'POST', '/inventory/put-away', <String, Object>{});
    expect(step(c), 'stock');
    expect(c.read(tutorialProvider).values['motorId'], 'm1');
  });

  test('chapter 33 needs the approved order of chapter 26', () async {
    final c = _boot(
      FakeHttp({
        'GET /api/v1/mrp/proposals': (_) => [
          {
            'kind': 'purchase',
            'product_code': 'MOT-3P-055',
            'converted_to': 'po2',
          },
        ],
        'GET /api/v1/purchase-orders/po2': (_) => {
          'id': 'po2',
          'status': 'draft',
        },
      }),
      active: 'putAway',
    );
    await start(c);
    expect(step(c), 'needs');
  });

  group('chapter 34', () {
    var places = <String, String>{};
    var levels = <Map<String, Object?>>[];
    var free = '13.0000';
    var onShelf = false;
    var enough = true;
    const low = {
      'product_code': 'MOT-3P-055',
      'location': 'MAIN/P-01',
      'proposals': [
        {'location': 'MAIN/M-01', 'quantity': '10'},
      ],
    };
    const level = {'product_code': 'MOT-3P-055', 'location': 'MAIN/P-01'};

    FakeHttp http() => FakeHttp({
      for (final place in ['IN', 'M-01'])
        'GET /api/v1/inventory/stock?q=MOT-3P-055&location_id=$place': (_) => {
          'items': [
            {
              'product_id': 'm1',
              'product_code': 'MOT-3P-055',
              'location': 'MAIN/$place',
              'available': free,
            },
          ],
        },
      'GET /api/v1/inventory/warehouses': (_) => [main(places)],
      'GET /api/v1/inventory/replenishment/levels': (_) => levels,
      'POST /api/v1/inventory/replenishment/levels': (b) => b,
      'GET /api/v1/inventory/replenishment': (_) => {
        'has_levels': true,
        'lines': [if (!onShelf) low],
      },
      'GET /api/v1/inventory/scan': (_) => {
        'matches': [
          {'kind': 'product', 'product_code': 'MOT-3P-055'},
        ],
      },
      'POST /api/v1/inventory/replenishment': (_) {
        onShelf = enough;
        return {'product_code': 'MOT-3P-055', 'product_id': 'm1'};
      },
    });

    setUp(() {
      places = {'M-01': 'storage'};
      levels = [];
      free = '13.0000';
      onShelf = false;
      enough = true;
    });

    test('fills the shelf by scanning', () async {
      final c = _boot(http(), active: 'replenish');
      await start(c);
      expect(step(c), 'shelf');
      expect(c.read(tutorialProvider).values['motorId'], 'm1');
      places = {...places, 'P-01': 'storage'};
      await send(c, 'GET', '/inventory/warehouses', null);
      expect(step(c), 'picking');
      places = {...places, 'P-01': 'picking'};
      await send(c, 'GET', '/inventory/warehouses', null);
      expect(step(c), 'level');
      const path = '/inventory/replenishment/levels';
      await send(c, 'POST', path, {...level, 'location': 'TUT/P-01'});
      expect(step(c), 'level', reason: 'another warehouse');
      levels = [level];
      await send(c, 'POST', path, level);
      expect(step(c), 'list');
      await send(c, 'GET', '/inventory/replenishment', null);
      expect(step(c), 'goods');
      await send(c, 'GET', '/inventory/scan', null);
      expect(step(c), 'fill');
      await send(c, 'POST', '/inventory/replenishment', <String, Object>{});
      expect(step(c), 'stock');
      c.read(tutorialProvider.notifier).next();
      expect(step(c), 'done');
    });

    test('goes on after moving by hand, and later', () async {
      places = {...places, 'P-01': 'picking'};
      levels = [level];
      final c = _boot(http(), active: 'replenish');
      await start(c);
      expect(step(c), 'list', reason: 'everything before it was done earlier');
      await send(c, 'GET', '/inventory/replenishment', null);
      expect(step(c), 'goods');
      await send(c, 'POST', '/inventory/replenishment', <String, Object>{});
      expect(step(c), 'stock');
    });

    test('stays at the shelf until it holds enough', () async {
      places = {...places, 'P-01': 'picking'};
      levels = [level];
      enough = false;
      final c = _boot(http(), active: 'replenish');
      await start(c);
      await send(c, 'GET', '/inventory/replenishment', null);
      await send(c, 'GET', '/inventory/scan', null);
      await send(c, 'POST', '/inventory/replenishment', <String, Object>{});
      expect(step(c), 'fill', reason: 'one motor is not enough');
      enough = true;
      levels = [];
      await send(c, 'POST', '/inventory/replenishment', <String, Object>{});
      expect(step(c), 'fill', reason: 'no minimum, so it is in no list');
      levels = [level];
      await send(c, 'POST', '/inventory/replenishment', <String, Object>{});
      expect(step(c), 'stock');
    });

    test('needs motors that are free in storage', () async {
      free = '0.0000';
      var c = _boot(http(), active: 'replenish');
      await start(c);
      expect(step(c), 'needs');
      free = '13.0000';
      places = {'IN': 'receiving', 'M-01': 'picking'};
      c = _boot(http(), active: 'replenish');
      await start(c);
      expect(step(c), 'needs', reason: 'a shelf is filled from storage only');
    });
  });

  group('chapter 35', () {
    const base = '/inventory/warehouse-transfers';
    var free = '11.0000';
    var spareParts = true;
    Map<String, Object?>? saved;

    Map<String, Object?> transfer(
      String status, {
      num motors = 6,
      num received = 0,
      String to = 'TUT',
    }) => {
      'transfer': {
        'id': 't1',
        'status': status,
        'from_warehouse_code': 'MAIN',
        'to_warehouse_code': to,
      },
      'lines': [
        if (motors > 0)
          {
            'product_code': 'MOT-3P-055',
            'quantity': '$motors.0000',
            'received_quantity': '$received.0000',
          },
      ],
    };

    FakeHttp http() => FakeHttp({
      'GET /api/v1/inventory/warehouses': (_) => [
        main({'MAIN': 'storage'})..['active'] = true,
        {'id': 'w2', 'code': 'TUT', 'active': spareParts, 'locations': <Map>[]},
      ],
      'GET /api/v1/inventory/stock': (_) => {
        'items': [
          {
            'product_id': 'm1',
            'product_code': 'MOT-3P-055',
            'location': 'MAIN/MAIN',
            'available': free,
          },
        ],
      },
      'GET /api/v1$base': (_) => {
        'items': [?saved?['transfer']],
      },
      'GET /api/v1$base/t1': (_) => saved,
      for (final change in [
        'POST /api/v1$base',
        'PUT /api/v1$base/t1',
        for (final action in ['send', 'receive', 'write-off'])
          'POST /api/v1$base/t1/$action',
      ])
        change: (sent) => sent,
    });

    /// The server answers [method] on [path] with [now], and remembers it.
    Future<void> change(
      ProviderContainer c,
      String method,
      String path,
      Map<String, Object?> now,
    ) async {
      saved = now;
      await send(c, method, '$base$path', now);
    }

    setUp(() {
      free = '11.0000';
      spareParts = true;
      saved = null;
    });

    test('follows six motors to the other warehouse', () async {
      final c = _boot(http(), active: 'transfer');
      await start(c);
      expect(step(c), 'create');
      expect(c.read(tutorialProvider).values['motorId'], 'm1');
      await send(c, 'POST', base, transfer('draft', motors: 0, to: 'VAN'));
      expect(step(c), 'create', reason: 'to another warehouse');
      await change(c, 'POST', '', transfer('draft', motors: 0));
      expect(step(c), 'goods');
      await change(c, 'PUT', '/t1', transfer('draft', motors: 5));
      expect(step(c), 'goods', reason: 'six are asked for');
      await change(c, 'PUT', '/t1', transfer('draft'));
      expect(step(c), 'send');
      await change(c, 'POST', '/t1/send', transfer('in_transit'));
      expect(step(c), 'underway');
      c.read(tutorialProvider.notifier).next();
      await pumpEventQueue();
      expect(step(c), 'part');
      await change(
        c,
        'POST',
        '/t1/receive',
        transfer('in_transit', received: 5),
      );
      expect(step(c), 'rest');
      await change(c, 'POST', '/t1/receive', transfer('done', received: 6));
      expect(step(c), 'stock');
    });

    test('goes on when everything arrives at once, or one is lost', () async {
      saved = transfer('in_transit');
      var c = _boot(http(), active: 'transfer');
      await start(c);
      expect(step(c), 'underway', reason: 'it was sent earlier');
      c.read(tutorialProvider.notifier).next();
      await pumpEventQueue();
      await change(c, 'POST', '/t1/receive', transfer('done', received: 6));
      expect(step(c), 'stock');

      saved = transfer('in_transit', received: 5);
      c = _boot(http(), active: 'transfer');
      await start(c);
      c.read(tutorialProvider.notifier).next();
      await pumpEventQueue();
      expect(step(c), 'rest');
      await change(c, 'POST', '/t1/write-off', transfer('done', received: 5));
      expect(step(c), 'stock');
    });

    test('sees a transfer that left without the call it waits for', () async {
      saved = transfer('draft', motors: 5);
      var c = _boot(http(), active: 'transfer');
      await start(c);
      expect(step(c), 'goods');
      await change(c, 'POST', '/t1/send', transfer('in_transit', motors: 5));
      expect(step(c), 'underway', reason: 'five were sent all the same');

      saved = transfer('draft');
      c = _boot(http(), active: 'transfer');
      await start(c);
      expect(step(c), 'send');
      // The answer to the send got lost; the screen then loads the transfer again.
      saved = transfer('in_transit');
      await send(c, 'GET', '$base/t1', null);
      expect(step(c), 'underway');
    });

    // The transfer left already. The check of `send` is under way while [method] is called on
    // [path], and the check that follows on that call fails.
    for (final (method, path, lateAnswer, after) in [
      ('GET', '', true, 'underway'),
      ('GET', '', false, 'underway'),
      // Something changed: the earlier answer may be wrong now.
      ('POST', '/receive', true, 'send'),
      ('POST', '/receive', false, 'send'),
    ]) {
      test('a failed check after $method, the answer before it '
          '${lateAnswer ? 'comes later' : 'came first'}: $after', () async {
        saved = transfer('in_transit');
        final entry = Completer<Object?>();
        final recheck = Completer<Object?>();
        // `create` and `goods` read it first; the screen's own call has an answer at once.
        final answers = [
          saved,
          saved,
          entry.future,
          if (method == 'GET') saved,
          recheck.future,
        ];
        final fake = http();
        fake.routes['GET /api/v1$base/t1'] = (_) =>
            answers.isEmpty ? saved : answers.removeAt(0);
        final c = _boot(fake, active: 'transfer');
        await start(c);
        expect(step(c), 'send');
        await send(c, method, '$base/t1$path', transfer('in_transit'));
        expect(answers, isEmpty, reason: 'both checks are under way');
        void fail() => recheck.complete(const FakeStatus(503, {}));
        void answer() => entry.complete(saved);
        for (final next in lateAnswer ? [fail, answer] : [answer, fail]) {
          expect(step(c), 'send');
          next();
          await pumpEventQueue(times: 200);
        }
        expect(step(c), after);
      });
    }

    test(
      'does not take up a cancelled transfer, or one without motors',
      () async {
        for (final other in [
          transfer('cancelled'),
          transfer('done', motors: 0),
          transfer('in_transit', to: 'VAN'),
        ]) {
          saved = other;
          final c = _boot(http(), active: 'transfer');
          await start(c);
          expect(step(c), 'create', reason: '$other');
        }
      },
    );

    test('needs six free motors and the other warehouse', () async {
      free = '5.0000';
      var c = _boot(http(), active: 'transfer');
      await start(c);
      expect(step(c), 'needs');
      free = '6.0000';
      spareParts = false;
      c = _boot(http(), active: 'transfer');
      await start(c);
      expect(step(c), 'needs');
    });
  });

  group('chapter 36', () {
    const plans = '/inventory/count-plans/w1';
    const counts = '/inventory/counts';
    var motors = '3.0000';
    Map<String, Object?>? plan;
    var all = <Map<String, Object?>>[];
    Map<String, Object?>? open;

    Map<String, Object?> planned({bool active = true, String? percent = '5'}) =>
        {'configured': true, 'active': active, 'tolerance_percent': percent};

    Map<String, Object?> count(
      String status, {
      String id = 'c1',
      String warehouse = 'w1',
      bool byPlan = true,
    }) => {
      'id': id,
      'status': status,
      'planned': byPlan,
      'warehouse_id': warehouse,
    };

    Map<String, Object?> detail(String status, {bool again = false}) => {
      'count': count(status),
      'lines': [
        {'product_code': 'MOT-3P-055', 'recount': again},
        {'product_code': 'PLC-BASE', 'recount': false},
      ],
    };

    late FakeHttp fake;
    FakeHttp http() => fake = FakeHttp({
      'GET /api/v1/inventory/warehouses': (_) => [
        main({'MAIN': 'storage'})..['active'] = true,
      ],
      'GET /api/v1/inventory/stock': (_) => {
        'items': [
          {
            'product_code': 'MOT-3P-055',
            'warehouse_id': 'w1',
            'on_hand': motors,
          },
        ],
      },
      'GET /api/v1$plans': (_) => {
        ...?plan,
        'configured': plan != null,
        'open_count_id': all
            .where(
              (c) =>
                  c['planned'] == true &&
                  c['warehouse_id'] == 'w1' &&
                  c['status'] == 'counting',
            )
            .firstOrNull?['id'],
      },
      'PUT /api/v1$plans': (sent) => sent,
      'POST /api/v1$plans/counts': (sent) => sent,
      // As the server does: of the warehouse that is asked for, with the status that is asked for.
      'GET /api/v1$counts': (_) {
        final asked = Uri.parse(fake.requests.last.split(' ').last)
            .queryParameters;
        return {
          'items': [
            for (final c in all)
              if (c['warehouse_id'] == asked['warehouse_id'] &&
                  c['status'] == asked['status'])
                c,
          ],
        };
      },
      'GET /api/v1$counts/c1': (_) => open,
      for (final action in ['check', 'post'])
        'POST /api/v1$counts/c1/$action': (sent) => sent,
    });

    Future<ProviderContainer> begin() async {
      final c = _boot(http(), active: 'cycle');
      await start(c);
      return c;
    }

    Future<void> next(ProviderContainer c) async {
      c.read(tutorialProvider.notifier).next();
      await pumpEventQueue(times: 200);
    }

    /// The server answers [action] on the count with [now], and remembers it.
    Future<void> change(
      ProviderContainer c,
      String action,
      Map<String, Object?> now,
    ) async {
      open = now;
      await send(c, 'POST', '$counts/c1/$action', now);
    }

    setUp(() {
      motors = '3.0000';
      plan = null;
      all = [];
      open = null;
    });

    test('plans, counts a wrong number twice, and posts', () async {
      final c = await begin();
      expect(step(c), 'plan');
      await send(c, 'PUT', plans, planned(active: false));
      expect(step(c), 'plan', reason: 'no counts are made');
      await send(c, 'PUT', plans, planned(percent: null));
      expect(step(c), 'plan', reason: 'nothing is counted again');
      await send(c, 'PUT', plans, planned());
      expect(step(c), 'classes');
      await next(c);
      expect(step(c), 'now');
      open = detail('counting');
      await send(c, 'POST', '$plans/counts', open);
      expect(step(c), 'first');
      expect(c.read(tutorialProvider).values['countId'], 'c1');
      await change(c, 'check', detail('counting'));
      expect(step(c), 'first', reason: 'nothing differs too much');
      await change(c, 'check', detail('counting', again: true));
      expect(step(c), 'second');
      await change(c, 'post', detail('posted', again: true));
      expect(step(c), 'accuracy');
    });

    test('finds the open count of the plan, not another one', () async {
      plan = planned();
      all = [
        count('counting', id: 'x1', byPlan: false),
        count('counting', id: 'x2', warehouse: 'w2'),
        count('cancelled', id: 'x3'),
      ];
      var c = await begin();
      expect(step(c), 'classes', reason: 'the plan is there');
      await next(c);
      expect(step(c), 'now');

      all = [count('posted', id: 'x4'), ...all, count('counting')];
      open = detail('counting');
      c = await begin();
      await next(c);
      expect(step(c), 'first');
      expect(c.read(tutorialProvider).values['countId'], 'c1');
      // Somebody else checked it: the screen loads the count again.
      open = detail('counting', again: true);
      await send(c, 'GET', '$counts/c1', null);
      expect(step(c), 'second');
      open = detail('posted', again: true);
      await send(c, 'GET', '$counts/c1', null);
      expect(step(c), 'accuracy');
    });

    test('takes the last posted count when none is open', () async {
      plan = planned();
      all = [
        count('posted', id: 'x1', byPlan: false),
        count('posted', id: 'x2', warehouse: 'w2'),
        count('posted'),
      ];
      open = detail('posted', again: true);
      final c = await begin();
      await next(c);
      expect(c.read(tutorialProvider).values['countId'], 'c1');
      expect(step(c), 'accuracy');
    });

    test('goes on when the answer to a new count got lost', () async {
      plan = planned();
      final c = await begin();
      await next(c);
      expect(step(c), 'now');
      // The count is made; the page then loads the plan again.
      all = [count('counting')];
      open = detail('counting');
      await send(c, 'GET', plans, null);
      expect(step(c), 'first');
    });

    test('goes on when a right count is posted at once', () async {
      plan = planned();
      all = [count('counting')];
      open = detail('counting');
      final c = await begin();
      await next(c);
      expect(step(c), 'first');
      await change(c, 'post', detail('posted'));
      expect(step(c), 'accuracy');
    });

    test('needs motors in MAIN', () async {
      motors = '0.0000';
      final c = await begin();
      expect(step(c), 'needs');
    });
  });

  group('chapter 37', () {
    const lot = '/inventory/lots/l1';
    const recalls = '/inventory/recalls';
    const merge = '/customers/mail-merge';
    var shipped = 'shipped';
    var lotStatus = 'available';
    var started = <Map<String, Object?>>[];
    var customers = <Map<String, Object?>>[];
    var recallStatus = 'open';
    var audience = <Map<String, Object?>>[];

    Map<String, Object?> customer(
      String id, {
      bool handled = false,
      String? mail,
    }) => {
      'customer_id': id,
      'handled_at': handled ? '2026-12-29T10:00:00Z' : null,
      'mail': mail,
    };

    Map<String, Object?> recall({String id = 'r1', String lotId = 'l1'}) => {
      'recall': {'id': id, 'lot_id': lotId, 'status': recallStatus},
      'customers': customers,
    };

    Map<String, Object?> row({
      String id = 'bw',
      List<String> issues = const [],
      String body = 'You received: TUT-SENSOR LS-2024-07',
    }) => {'customer_id': id, 'issues': issues, 'body': body};

    FakeHttp http() => FakeHttp({
      'GET /api/v1/orders': (_) => {
        'items': [
          for (final (i, status) in ['confirmed', 'cancelled'].indexed)
            {
              'id': 'o1$i',
              'customer_reference': 'TUT-RECALL-1',
              'status': status,
            },
          {
            'id': 'o2',
            'customer_reference': 'TUT-RECALL-2',
            'status': 'confirmed',
          },
        ],
      },
      for (final (id, buyer) in [('o10', 'bw'), ('o2', 'alpha')]) ...{
        'GET /api/v1/orders/$id': (_) => {
          'order': {'id': id, 'customer_id': buyer},
        },
        'GET /api/v1/orders/$id/deliveries': (_) => [
          {
            'id': 'n$id',
            'status': id == 'o2' ? shipped : 'shipped',
            'line_count': 1,
          },
        ],
      },
      'GET /api/v1/inventory/warehouses': (_) => [
        {
          'id': 'w2',
          'code': 'TUT',
          'locations': [
            {'id': 'c1', 'code': 'C-01'},
          ],
        },
      ],
      'GET /api/v1/products': (_) => {
        'items': [
          {'id': 'p1', 'code': 'TUT-SENSOR'},
        ],
      },
      'POST /api/v1/inventory/receipts': (sent) => sent,
      'POST /api/v1/deliveries/no2/ship': (_) {
        shipped = 'shipped';
        return {'id': 'no2'};
      },
      'GET /api/v1/inventory/lots/page': (_) => {
        'items': [
          {'id': 'x', 'lot_number': 'LS-2024-07', 'product_code': 'OTHER'},
          {
            'id': 'l1',
            'lot_number': 'LS-2024-07',
            'product_code': 'TUT-SENSOR',
          },
        ],
      },
      'GET /api/v1$lot': (_) => {
        'lot': {'id': 'l1', 'status': lotStatus},
      },
      'PUT /api/v1$lot/status': (sent) => sent,
      'GET /api/v1$recalls': (_) => {'items': started},
      'POST /api/v1$recalls': (sent) => sent,
      'GET /api/v1$recalls/r1': (_) => recall(),
      'PUT /api/v1$recalls/r1/status': (_) => recall(),
      for (final id in ['bw', 'alpha'])
        'PUT /api/v1$recalls/r1/customers/$id': (_) => recall(),
      'GET /api/v1$merge': (_) => {'audience': audience},
      'PUT /api/v1$merge': (_) => {'audience': audience},
      'POST /api/v1$merge/a1/confirm': (_) => null,
    });

    /// Starts the chapter, and goes past the steps that the server cannot tell to be done.
    Future<ProviderContainer> begin() async {
      final c = _boot(http(), active: 'recall');
      final t = await start(c);
      if (step(c) == 'open') {
        t.routeChanged('/stock/lots/l1');
        await pumpEventQueue(times: 200);
      }
      if (step(c) == 'trace') {
        t.next();
        await pumpEventQueue(times: 200);
      }
      return c;
    }

    setUp(() {
      shipped = 'shipped';
      lotStatus = 'available';
      started = [];
      customers = [customer('alpha'), customer('bw')];
      recallStatus = 'open';
      audience = [];
    });

    test('blocks the lot, reaches both customers and closes', () async {
      final c = await begin();
      expect(step(c), 'block');
      expect(c.read(tutorialProvider).values, {
        'lotId': 'l1',
        'mailCustomerId': 'bw',
        'phoneCustomerId': 'alpha',
      });
      Object lotIs(String status) => {
        'lot': {'id': 'l1', 'status': status},
      };
      await send(c, 'PUT', '$lot/status', lotIs('quarantine'));
      expect(step(c), 'block', reason: 'the text goes on about a blocked lot');
      await send(c, 'PUT', '$lot/status', lotIs('blocked'));
      expect(step(c), 'trace');
      c.read(tutorialProvider.notifier).next();
      await pumpEventQueue(times: 200);
      expect(step(c), 'call');
      await send(c, 'POST', recalls, recall(id: 'r9', lotId: 'l9'));
      expect(step(c), 'call', reason: 'another lot');
      await send(c, 'POST', recalls, recall());
      expect(step(c), 'phone');
      expect(c.read(tutorialProvider).values['recallId'], 'r1');

      customers = [customer('alpha'), customer('bw')];
      await send(c, 'PUT', '$recalls/r1/customers/alpha', null);
      expect(step(c), 'phone', reason: 'only a note');
      customers = [customer('bw'), customer('alpha', handled: true)];
      await send(c, 'PUT', '$recalls/r1/customers/alpha', null);
      expect(step(c), 'write');

      for (final (rows, why) in [
        ([row(body: 'Hello')], 'does not say which goods'),
        (
          [
            row(issues: ['missing_translation']),
          ],
          'cannot be sent',
        ),
        ([row(id: 'alpha')], 'somebody else'),
      ]) {
        audience = rows;
        await send(c, 'PUT', merge, null, query: {'recall_id': 'r1'});
        expect(step(c), 'write', reason: why);
      }
      audience = [row()];
      await send(c, 'PUT', merge, null, query: {'recall_id': 'r1'});
      expect(step(c), 'send');

      await send(c, 'GET', '$recalls/r1', null);
      expect(step(c), 'send', reason: 'no mail yet');
      customers = [
        customer('bw', mail: 'queued'),
        customer('alpha', handled: true),
      ];
      // The answer is empty: the recall tells that the mail is on its way.
      await send(c, 'POST', '$merge/a1/confirm', null);
      expect(step(c), 'answer');
      customers = [
        customer('bw', mail: 'sent', handled: true),
        customer('alpha', handled: true),
      ];
      await send(c, 'PUT', '$recalls/r1/customers/bw', null);
      expect(step(c), 'close');
      recallStatus = 'closed';
      await send(c, 'PUT', '$recalls/r1/status', null);
      expect(step(c), 'done');
    });

    test('goes on with what somebody else did', () async {
      lotStatus = 'blocked';
      started = [
        {'id': 'x', 'lot_id': 'l9', 'status': 'open'},
        {'id': 'old', 'lot_id': 'l1', 'status': 'closed'},
        {'id': 'r1', 'lot_id': 'l1', 'status': 'open'},
      ];
      var c = await begin();
      expect(step(c), 'phone');
      expect(c.read(tutorialProvider).values['recallId'], 'r1');

      // The mail was written, and not sent.
      customers = [customer('bw'), customer('alpha', handled: true)];
      audience = [row()];
      c = await begin();
      expect(step(c), 'send');

      // It was written before Alpha was dealt with, so the server would not send it.
      audience = [row(), row(id: 'alpha')];
      c = await begin();
      expect(step(c), 'write');
      audience = [
        row(),
        row(id: 'alpha', issues: ['no_email']),
      ];
      c = await begin();
      expect(step(c), 'send', reason: 'Alpha gets no mail anyway');

      // It was sent, so its draft is not there any more.
      customers = [
        customer('bw', mail: 'sent'),
        customer('alpha', handled: true),
      ];
      audience = [];
      c = await begin();
      expect(step(c), 'answer');

      recallStatus = 'closed';
      customers = [
        customer('bw', handled: true),
        customer('alpha', handled: true),
      ];
      c = await begin();
      expect(step(c), 'done');
    });

    test('finds a recall that a colleague started meanwhile', () async {
      lotStatus = 'blocked';
      final c = await begin();
      expect(step(c), 'call');
      started = [
        {'id': 'r1', 'lot_id': 'l1', 'status': 'open'},
      ];
      await send(c, 'GET', recalls, null);
      expect(step(c), 'phone');
    });

    test('waits until both customers have their goods', () async {
      shipped = 'draft';
      final c = await begin();
      expect(step(c), 'goods');
      // The button goes on where an attempt stopped, and tells the next steps what it made.
      await c.read(tutorialProvider.notifier).runAction();
      await pumpEventQueue(times: 200);
      expect(shipped, 'shipped');
      expect(step(c), 'open');
      expect(c.read(tutorialProvider).values, {
        'lotId': 'l1',
        'mailCustomerId': 'bw',
        'phoneCustomerId': 'alpha',
      });
    });
  });

  group('chapter 38', () {
    const forecasts = '/mrp/forecasts';
    const closures = '/suppliers/s1/closures';
    const conveyor = 'CONV-BELT-1M';
    final now = DateTime.now();
    String day(int month, int d) => DateTime.utc(
      now.year,
      now.month + month,
      d,
    ).toIso8601String().substring(0, 10);
    var expected = <Map<String, Object?>>[];
    var closed = <Map<String, Object?>>[];
    var preferred = false;
    var orderStatus = '';
    var orderMonth = '';
    var active = false;
    Object? quoted;

    Map<String, Object?> forecast({
      int month = 2,
      String quantity = '20.0000',
      String code = conveyor,
    }) => {
      'id': 'f$month',
      'product_code': code,
      'period_start': day(month, 1),
      'period_end': day(month + 1, 0),
      'quantity': quantity,
    };

    Map<String, Object?> closure(int month, int from, int until) => {
      'starts_on': day(month, from),
      'ends_on': day(month, until),
    };

    Map<String, Object?> price({
      String code = 'MOT-3P-055',
      required bool first,
    }) => {'product_code': code, 'is_preferred': first};

    Map<String, Object?> order() => {
      'order': {'id': 'o1', 'status': orderStatus},
    };

    FakeHttp http() => FakeHttp({
      'GET /api/v1$forecasts': (_) => expected,
      'POST /api/v1$forecasts': (sent) => sent,
      'PUT /api/v1$forecasts/f2': (sent) => sent,
      'POST /api/v1/mrp/runs': (_) => {'id': 'run'},
      for (final (id, code) in [('s1', 'TUT-SUP-A'), ('s2', 'TUT-SUP-B')])
        'GET /api/v1/suppliers/$id': (_) => {'id': id, 'code': code},
      'GET /api/v1/suppliers/s1/products': (_) => [
        price(code: 'VFD-3P-055', first: true),
        price(first: preferred),
      ],
      'POST /api/v1/suppliers/s1/products/m1': (sent) => sent,
      'GET /api/v1$closures': (_) => closed,
      'POST /api/v1$closures': (sent) => sent,
      'GET /api/v1/orders': (_) => {
        'items': [
          if (orderStatus.isNotEmpty)
            {
              'id': 'o1',
              'customer_reference': 'TUT-AHEAD-$orderMonth',
              'status': orderStatus,
            },
        ],
      },
      'GET /api/v1/products': (_) => {
        'items': [
          {'id': 'c1', 'code': conveyor},
        ],
      },
      'GET /api/v1/customers': (_) => {
        'items': [
          {'id': 'bw', 'code': 'TUT-CUST'},
        ],
      },
      'GET /api/v1/quotations': (_) => {'items': <Object>[]},
      'POST /api/v1/quotations': (sent) {
        quoted = sent;
        return {'id': 'q1', 'status': 'draft'};
      },
      'POST /api/v1/quotations/q1/send': (_) => {'id': 'q1'},
      'POST /api/v1/quotations/q1/convert': (_) {
        orderStatus = 'draft';
        return order();
      },
      'GET /api/v1/orders/o1': (_) => order(),
      for (final (verb, status) in [('send', 'sent'), ('confirm', 'confirmed')])
        'POST /api/v1/orders/o1/$verb': (_) {
          orderStatus = status;
          return order();
        },
      'GET /api/v1/mrp/schedule': (_) => {'active': active},
      'PUT /api/v1/mrp/schedule': (sent) => sent,
    });

    setUp(() {
      expected = [];
      closed = [];
      preferred = false;
      orderStatus = '';
      orderMonth = day(2, 1).substring(0, 7);
      active = false;
      quoted = null;
    });

    test('plans around the closed week and takes an order', () async {
      final c = _boot(http(), active: 'ahead');
      await start(c);
      expect(step(c), 'forecast');
      for (final (f, why) in [
        (forecast(month: 1), 'the motors would come too late'),
        (forecast(month: 3), 'further than the planning looks'),
        (forecast(code: 'PLC-BASE'), 'another product'),
        (forecast(quantity: '21'), 'the texts count with 20'),
        ({...forecast(), 'period_end': day(2, 7)}, 'only the first week'),
      ]) {
        await send(c, 'POST', forecasts, [f]);
        expect(step(c), 'forecast', reason: why);
      }
      // The quantity is corrected.
      expected = [forecast()];
      await send(c, 'PUT', '$forecasts/f2', forecast());
      expect(step(c), 'run');
      expect(c.read(tutorialProvider).values['forecastStart'], day(2, 1));

      await send(c, 'POST', '/mrp/runs', {'id': 'run'});
      expect(step(c), 'read');
      c.read(tutorialProvider.notifier).next();
      await pumpEventQueue(times: 200);
      expect(step(c), 'supplier');
      await send(c, 'GET', '/suppliers/s2', {'id': 's2', 'code': 'TUT-SUP-B'});
      expect(step(c), 'supplier', reason: 'the other supplier');
      await send(c, 'GET', '/suppliers/s1', {'id': 's1', 'code': 'TUT-SUP-A'});
      expect(step(c), 'preferred');

      const priced = '/suppliers/s1/products/m1';
      await send(c, 'POST', priced, price(first: false));
      expect(step(c), 'preferred', reason: 'saved without the switch');
      preferred = true;
      await send(c, 'POST', priced, price(first: true));
      expect(step(c), 'again');
      await send(c, 'POST', '/mrp/runs', {'id': 'run'});
      expect(step(c), 'closed');

      for (final (x, why) in [
        (closure(1, 10, 10), 'one day'),
        (closure(3, 10, 16), 'after the motors are needed'),
        (closure(0, 1, 7), 'before the motors are ordered'),
      ]) {
        await send(c, 'POST', closures, x);
        expect(step(c), 'closed', reason: why);
      }
      await send(c, 'POST', closures, closure(1, 10, 16));
      expect(step(c), 'earlier');
      await send(c, 'POST', '/mrp/runs', {'id': 'run'});
      expect(step(c), 'order');

      await c.read(tutorialProvider.notifier).runAction();
      await pumpEventQueue(times: 200);
      expect(orderStatus, 'confirmed');
      expect((quoted! as Map)['lines'], [
        {'product_id': 'c1', 'quantity': '5', 'delivery_date': day(2, 10)},
      ]);
      expect(step(c), 'sold');
      c.read(tutorialProvider.notifier).next();
      await pumpEventQueue(times: 200);
      expect(step(c), 'automatic');
      await send(c, 'PUT', '/mrp/schedule', {'active': false});
      expect(step(c), 'automatic', reason: 'saved without the switch');
      await send(c, 'PUT', '/mrp/schedule', {'active': true});
      expect(step(c), 'done');
    });

    test(
      'takes a new order when it is played again in a later month',
      () async {
        expected = [forecast()];
        closed = [closure(1, 10, 16)];
        preferred = true;
        orderStatus = 'confirmed';
        orderMonth = day(-1, 1).substring(0, 7);
        final c = _boot(http(), active: 'ahead');
        await start(c);
        await send(c, 'POST', '/mrp/runs', null);
        c.read(tutorialProvider.notifier).next();
        await send(c, 'GET', '/suppliers/s1', {
          'id': 's1',
          'code': 'TUT-SUP-A',
        });
        await send(c, 'POST', '/mrp/runs', null);
        await send(c, 'POST', '/mrp/runs', null);
        expect(step(c), 'order');
        await c.read(tutorialProvider.notifier).runAction();
        await pumpEventQueue(times: 200);
        expect(
          (quoted! as Map)['notes'],
          'TUT-AHEAD-${day(2, 1).substring(0, 7)}',
        );
        expect(step(c), 'sold');
      },
    );

    test('takes the order also without a forecast', () async {
      final c = _boot(http(), active: 'ahead');
      await start(c);
      while (step(c) != 'closed') {
        c.read(tutorialProvider.notifier).next();
        await pumpEventQueue(times: 200);
      }
      c.read(tutorialProvider.notifier).next();
      c.read(tutorialProvider.notifier).next();
      await pumpEventQueue(times: 200);
      expect(step(c), 'order');
      await c.read(tutorialProvider.notifier).runAction();
      await pumpEventQueue(times: 200);
      expect((quoted! as Map)['lines'], [
        containsPair('delivery_date', day(2, 10)),
      ]);
      expect(step(c), 'sold');
    });

    test('goes on with what is there already', () async {
      expected = [forecast(month: 1), forecast()];
      closed = [closure(1, 10, 16)];
      preferred = true;
      orderStatus = 'confirmed';
      active = true;
      final c = _boot(http(), active: 'ahead');
      await start(c);
      expect(step(c), 'run');
      expect(c.read(tutorialProvider).values['forecastStart'], day(2, 1));
      await send(c, 'POST', '/mrp/runs', null);
      c.read(tutorialProvider.notifier).next();
      await send(c, 'GET', '/suppliers/s1', {'id': 's1', 'code': 'TUT-SUP-A'});
      expect(step(c), 'again');
      await send(c, 'POST', '/mrp/runs', null);
      expect(step(c), 'earlier');
      await send(c, 'POST', '/mrp/runs', null);
      expect(step(c), 'sold');
      c.read(tutorialProvider.notifier).next();
      await pumpEventQueue(times: 200);
      expect(step(c), 'done');
    });
  });

  group('chapter 39', () {
    const centres = '/production/work-centres';
    var benches = <Map<String, Object?>>[];
    var revisions = <Map<String, Object?>>[];
    var routings = <String, Map<String, Object?>>{};
    var orders = <Map<String, Object?>>[];
    var firstStep = <String, Object?>{};
    var old = <String, Object?>{};

    Map<String, Object?> bench(String code, [String cost = '45.0000']) => {
      'code': code,
      'active': true,
      'cost_per_hour': cost,
    };

    Map<String, Object?> work(int setup, String run, [String on = 'BENCH-1']) =>
        {
          'work_centre_code': on,
          'setup_minutes': setup,
          'run_minutes_per_unit': run,
        };

    final assemble = work(60, '60.0000');
    final testRun = work(0, '15.0000');

    Map<String, Object?> routing(
      String bom,
      String status,
      List<Object> steps, [
      String product = 'c1',
    ]) => {
      'bom_id': bom,
      'product_id': product,
      'bom_status': status,
      'operations': steps,
    };

    Map<String, Object?> build({
      String id = 'mo1',
      String product = 'c1',
      String quantity = '1.0000',
      int steps = 2,
      String status = 'released',
    }) => {
      'id': id,
      'product_id': product,
      'quantity': quantity,
      'status': status,
      'operation_count': steps,
      'operations': [assemble, testRun].take(steps).toList(),
    };

    Map<String, Object?> order() => {
      ...build(),
      'operations': [
        {...assemble, ...firstStep},
        {...testRun, 'status': 'pending'},
      ],
    };

    FakeHttp http() => FakeHttp({
      'GET /api/v1/products': (_) => {
        'items': [
          {'id': 'c1', 'code': 'CONV-BELT-1M'},
        ],
      },
      'GET /api/v1$centres': (_) => benches,
      'POST /api/v1$centres': (sent) => sent,
      'PUT /api/v1$centres/w1': (sent) => sent,
      'GET /api/v1/products/c1/boms': (_) => revisions,
      'POST /api/v1/products/c1/boms': (_) => {'id': 'b2', 'status': 'draft'},
      for (final id in ['b1', 'b2', 'b3']) ...{
        'GET /api/v1/boms/$id': (_) =>
            revisions.firstWhere((r) => r['id'] == id),
        'GET /api/v1/boms/$id/routing': (_) => routings[id],
        'PUT /api/v1/boms/$id/routing': (sent) => sent,
        'POST /api/v1/boms/$id/activate': (_) => {'id': id},
      },
      'GET /api/v1/production-orders': (_) => {'items': orders},
      'POST /api/v1/production-orders': (sent) => sent,
      'GET /api/v1/production-orders/mo1': (_) => order(),
      'GET /api/v1/production-orders/old': (_) => old,
      for (final verb in ['start', 'finish'])
        for (final op in ['o1', 'o2'])
          'POST /api/v1/production-orders/mo1/operations/$op/$verb': (_) =>
              order(),
    });

    setUp(() {
      benches = [];
      revisions = [
        {'id': 'b1', 'status': 'active'},
      ];
      routings = {'b1': routing('b1', 'active', [])};
      orders = [
        build(id: 'mo0', quantity: '5.0000', steps: 0, status: 'completed'),
      ];
      firstStep = {'status': 'pending'};
    });

    test('from the first bench to what the work cost', () async {
      final c = _boot(http(), active: 'benches');
      await start(c);
      expect(step(c), 'first', reason: 'the conveyor is there');

      await send(c, 'POST', centres, bench('BENCH-1', '4.5'));
      expect(step(c), 'first', reason: 'the texts count with 45');
      benches = [bench('BENCH-1')];
      await send(c, 'PUT', '$centres/w1', bench('BENCH-1'));
      expect(step(c), 'second', reason: 'corrected');
      await send(c, 'POST', centres, bench('BENCH-2'));
      expect(step(c), 'revision');

      await send(c, 'POST', '/products/c1/boms', null);
      expect(step(c), 'steps');
      for (final (wrong, why) in [
        (routing('b2', 'draft', [assemble]), 'one step'),
        (routing('b2', 'draft', [testRun, assemble]), 'the other way round'),
        (
          routing('b2', 'draft', [assemble, work(0, '15', 'BENCH-2')]),
          'on the other bench',
        ),
        (routing('b2', 'draft', [work(60, '6'), testRun]), 'other minutes'),
        (routing('b2', 'draft', [assemble, testRun], 'c2'), 'another product'),
      ]) {
        await send(c, 'PUT', '/boms/b2/routing', wrong);
        expect(step(c), 'steps', reason: why);
      }
      revisions = [
        {'id': 'b2', 'status': 'draft'},
        ...revisions,
      ];
      await send(
        c,
        'PUT',
        '/boms/b2/routing',
        routing('b2', 'draft', [assemble, testRun]),
      );
      expect(step(c), 'activate');
      await send(c, 'POST', '/boms/b2/activate', null);
      expect(step(c), 'cost');
      c.read(tutorialProvider.notifier).next();
      await pumpEventQueue(times: 200);
      expect(step(c), 'build', reason: 'the order without steps is older');

      for (final (wrong, why) in [
        (build(quantity: '5'), 'the texts count with one'),
        (build(steps: 0), 'without steps'),
        (build(product: 'c2'), 'another product'),
      ]) {
        await send(c, 'POST', '/production-orders', wrong);
        expect(step(c), 'build', reason: why);
      }
      await send(c, 'POST', '/production-orders', build());
      expect(step(c), 'start');

      const operations = '/production-orders/mo1/operations';
      await send(c, 'POST', '$operations/o2/start', null);
      expect(step(c), 'start', reason: 'the second step');
      firstStep = {'status': 'in_progress'};
      await send(c, 'POST', '$operations/o1/start', null);
      expect(step(c), 'finish');
      firstStep = {'status': 'done', 'actual_minutes': 120};
      await send(c, 'POST', '$operations/o1/finish', null);
      expect(step(c), 'finish', reason: 'the minutes that were planned');
      firstStep = {'status': 'done', 'actual_minutes': 150};
      await send(c, 'POST', '$operations/o1/finish', null);
      expect(step(c), 'compare');
      c.read(tutorialProvider.notifier).next();
      await pumpEventQueue(times: 200);
      expect(step(c), 'done');
    });

    test('a step that is finished without a start', () async {
      benches = [bench('BENCH-1'), bench('BENCH-2')];
      revisions = [
        {'id': 'b2', 'status': 'active'},
      ];
      routings = {
        'b2': routing('b2', 'active', [assemble, testRun]),
      };
      orders = [build()];
      final c = _boot(http(), active: 'benches');
      await start(c);
      expect(step(c), 'cost', reason: 'all of it is there');
      c.read(tutorialProvider.notifier).next();
      await pumpEventQueue(times: 200);
      expect(step(c), 'start');
      firstStep = {'status': 'done', 'actual_minutes': 150};
      await send(
        c,
        'POST',
        '/production-orders/mo1/operations/o1/finish',
        null,
      );
      expect(step(c), 'compare');
    });

    test(
      'an old order is only used when the story can go on with it',
      () async {
        benches = [bench('BENCH-1'), bench('BENCH-2')];
        revisions = [
          {'id': 'b2', 'status': 'active'},
        ];
        routings = {
          'b2': routing('b2', 'active', [assemble, testRun]),
        };
        Map<String, Object?> done(int minutes) => {
          ...assemble,
          'status': 'done',
          'actual_minutes': minutes,
        };
        for (final (order, expected, why) in [
          (
            {
              ...build(id: 'old', status: 'completed'),
              'operations': [done(120), testRun],
            },
            'build',
            'completed with other minutes, and closed for corrections',
          ),
          (
            {
              ...build(id: 'old', status: 'completed'),
              'operations': [done(150), testRun],
            },
            'compare',
            'completed as in the story',
          ),
          (build(id: 'old', status: 'cancelled'), 'build', 'cancelled'),
          (
            {
              ...build(id: 'old'),
              'operations': [work(0, '15'), testRun],
            },
            'build',
            'released with the wrong steps',
          ),
          (
            {
              ...build(id: 'old'),
              'operations': [
                {...assemble, 'cost_rate': '4.5'},
                testRun,
              ],
            },
            'build',
            'released when the bench had another cost',
          ),
          (
            {
              ...build(id: 'old', status: 'in_progress'),
              'operations': [
                {...done(120), 'cost_rate': '45.0000'},
                testRun,
              ],
            },
            'finish',
            'its minutes can still be corrected',
          ),
        ]) {
          old = order;
          orders = [order];
          final c = _boot(http(), active: 'benches');
          await start(c);
          expect(step(c), 'cost');
          c.read(tutorialProvider.notifier).next();
          await pumpEventQueue(times: 200);
          expect(step(c), expected, reason: why);
        }
      },
    );

    test('wrong steps are corrected in one more revision', () async {
      benches = [bench('BENCH-1'), bench('BENCH-2')];
      // The first try went live with one step.
      revisions = [
        {'id': 'b2', 'status': 'active'},
      ];
      routings = {
        'b2': routing('b2', 'active', [assemble]),
      };
      final c = _boot(http(), active: 'benches');
      await start(c);
      expect(step(c), 'revision');
      await send(c, 'POST', '/products/c1/boms', null);
      await send(
        c,
        'PUT',
        '/boms/b3/routing',
        routing('b3', 'draft', [assemble, testRun]),
      );
      expect(c.read(tutorialProvider).values['stepsBomId'], 'b3');
    });
  });

  group('chapter 40', () {
    String day(int from) {
      final now = DateTime.now();
      return DateTime.utc(
        now.year,
        now.month,
        now.day + from,
      ).toIso8601String().substring(0, 10);
    }

    final toMonday = 8 - DateTime.now().weekday;
    final monday = day(toMonday), nextMonday = day(toMonday + 7);

    var benches = <Map<String, Object?>>[];
    var routing = <String, Object?>{};
    var orders = <Map<String, Object?>>[];
    var load = <String, int>{};
    // Work of others that should have been done before today.
    var late = <String, int>{};
    late FakeHttp server;
    // Parallel units of the first bench: two of them are then open for half a day.
    var units = 1;
    // The first bench is closed on this day: work lands on the day after it.
    String? closed;
    // The order in which the test runs are to be done on the first bench.
    var tests = <String>[];

    Map<String, Object?> bench(String code, {String? division}) => {
      'code': code,
      'active': true,
      'division_id': division,
    };

    Map<String, Object?> work(
      int setup,
      String run,
      String start, [
      String on = 'BENCH-1',
    ]) => {
      'work_centre_code': on,
      'setup_minutes': setup,
      'run_minutes_per_unit': run,
      'status': 'pending',
      'planned_start': start,
      'planned_end': start,
    };

    // The two steps of an order for [quantity] conveyors, the assembly on [on].
    List<Map<String, Object?>> steps(
      int quantity,
      String start, {
      String? assembly,
      String on = 'BENCH-1',
    }) => [
      {
        ...work(60, '60', assembly ?? start, on),
        'id': 'o1',
        'planned_minutes': 60 + 60 * quantity,
      },
      {...work(0, '15', start), 'id': 'o2', 'planned_minutes': 15 * quantity},
    ];

    Map<String, Object?> build(
      String id,
      Object? quantity,
      String start, {
      String notes = 'TUT-BENCH',
    }) => {
      'id': id,
      'product_code': 'CONV-BELT-1M',
      'quantity': '$quantity',
      'status': 'released',
      'notes': notes,
      'operations': steps(num.parse('$quantity').toInt(), start),
    };

    Map<String, Object?> board() => {
      'centres': [
        {
          'id': 'w1',
          'code': 'BENCH-1',
          'days': [
            {'date': monday},
          ],
        },
      ],
      'operations': [
        for (final id in tests)
          {
            'production_order_id': id,
            'work_centre_id': 'w1',
            'planned_start': monday,
            'position': 2,
          },
      ],
    };

    // As the server does it: work that ends before the first day still counts on that day.
    int loadOf(String code, String on, String from) {
      var total = code == 'BENCH-1' ? load[on] ?? 0 : 0;
      if (on == from) total += late[code] ?? 0;
      for (final o in orders) {
        for (final s in o['operations']! as List) {
          final end = '${(s as Map)['planned_end']}';
          if (s['work_centre_code'] == code &&
              (end == on || (on == from && end.compareTo(from) < 0))) {
            total += s['planned_minutes'] as int;
          }
        }
      }
      return total;
    }

    FakeHttp http() => server = FakeHttp({
      'GET /api/v1/products': (_) => {
        'items': [
          {'id': 'c1', 'code': 'CONV-BELT-1M'},
        ],
      },
      'GET /api/v1/production/work-centres': (_) => benches,
      'PUT /api/v1/production/work-centres/w2': (sent) => sent,
      'GET /api/v1/products/c1/boms': (_) => [
        {'id': 'b2', 'status': 'active'},
      ],
      'GET /api/v1/boms/b2/routing': (_) => routing,
      'POST /api/v1/boms/b2/activate': (_) => {'id': 'b2'},
      'GET /api/v1/production-orders': (_) => {'items': orders},
      for (final id in ['old', 'mo1', 'mo2', 'mo3'])
        'GET /api/v1/production-orders/$id': (_) =>
            orders.firstWhere((o) => o['id'] == id),
      'GET /api/v1/production/capacity': (_) {
        final from = '${server.queries.last['from']}';
        final to = '${server.queries.last['to']}';
        return {
          'centres': [
            for (final code in ['BENCH-1', 'BENCH-2'])
              {
                'id': code == 'BENCH-1' ? 'w1' : 'w2',
                'code': code,
                'capacity': code == 'BENCH-1' ? units : 1,
                'days': [
                  for (var d = 0; d < 64; d++)
                    if (day(d).compareTo(from) >= 0 &&
                        day(d).compareTo(to) <= 0)
                      {
                        'date': day(d),
                        'available_minutes':
                            code == 'BENCH-1' && closed == day(d) ? 0 : 480,
                        'load_minutes': loadOf(code, day(d), from),
                      },
                ],
              },
          ],
        };
      },
      'POST /api/v1/production-orders': (sent) {
        final o = sent! as Map;
        final made = {
          ...build(
            'mo${orders.length + 1}',
            o['quantity'],
            '${o['start_date']}',
          ),
          'notes': o['notes'],
          'planned_ready_date': o['planned_ready_date'],
        };
        orders = [...orders, made];
        return made;
      },
      for (final id in ['old', 'mo1', 'mo2', 'mo3']) ...{
        'POST /api/v1/production-orders/$id/schedule': (sent) {
          final start = '${(sent! as Map)['start_date']}';
          orders = [
            for (final o in orders)
              if (o['id'] == id)
                {
                  ...o,
                  'operations': [
                    for (final s in o['operations']! as List)
                      {
                        ...s as Map,
                        'planned_start': start,
                        'planned_end': start,
                      },
                  ],
                }
              else
                o,
          ];
          return orders.firstWhere((o) => o['id'] == id);
        },
        'PUT /api/v1/production-orders/$id/operations/o1': (sent) {
          expect(sent, {'work_centre_id': 'w1'});
          orders = [
            for (final o in orders)
              if (o['id'] == id)
                {
                  ...o,
                  'operations': [
                    for (final s in o['operations']! as List)
                      {...s as Map, 'work_centre_code': 'BENCH-1'},
                  ],
                }
              else
                o,
          ];
          return orders.firstWhere((o) => o['id'] == id);
        },
        'PUT /api/v1/production-orders/$id': (sent) {
          orders = [
            for (final o in orders)
              if (o['id'] == id) {...o, ...(sent! as Map)} else o,
          ];
          return orders.firstWhere((o) => o['id'] == id);
        },
      },
      'GET /api/v1/production/planning-board': (_) => board(),
      'PUT /api/v1/production-orders/mo2/operations/o1/move': (_) => {
        'applied': true,
        'order': orders[1],
      },
      'PUT /api/v1/production/work-centres/w1/queue': (_) => null,
    });

    void routed(String on) => routing = {
      'product_id': 'c1',
      'operations': [work(60, '60', '', on), work(0, '15', '', on)],
    };

    void moveAssembly(String on, String start) => orders = [
      orders.first,
      {...orders[1], 'operations': steps(2, monday, assembly: start, on: on)},
    ];

    Future<void> press(ProviderContainer c) async {
      await c.read(tutorialProvider.notifier).runAction();
      await pumpEventQueue(times: 200);
    }

    setUp(() {
      benches = [bench('BENCH-1'), bench('BENCH-2')];
      routed('BENCH-1');
      orders = [];
      load = {};
      late = {};
      units = 1;
      closed = null;
      tests = [];
    });

    test('from a day that is too full to one that fits', () async {
      final c = _boot(http(), active: 'fullBench');
      await start(c);
      expect(step(c), 'orders', reason: 'chapter 39 is done');
      await press(c);
      expect(step(c), 'open');
      expect(
        [for (final o in orders) '${o['quantity']} ${o['planned_ready_date']}'],
        ['5 ${day(toMonday + 4)}', '2 ${day(toMonday + 4)}'],
      );
      expect(c.read(tutorialProvider).values, containsPair('benchDay', monday));

      tests = ['mo1', 'mo2'];
      await send(c, 'GET', '/production/planning-board', null);
      expect(step(c), 'full');
      c.read(tutorialProvider.notifier).next();
      await pumpEventQueue(times: 200);
      expect(step(c), 'move');

      const move = '/production-orders/mo2/operations/o1/move';
      await send(c, 'PUT', move, null);
      expect(step(c), 'move', reason: 'it is where it was');
      moveAssembly('BENCH-2', day(toMonday + 1));
      await send(c, 'PUT', move, null);
      expect(step(c), 'move', reason: 'after its own test run');
      moveAssembly('BENCH-1', day(0));
      await send(c, 'PUT', move, null);
      expect(step(c), 'move', reason: 'late work still counts on that Monday');
      moveAssembly('BENCH-2', monday);
      await send(c, 'PUT', move, null);
      expect(step(c), 'queue');

      const queue = '/production/work-centres/w1/queue';
      await send(c, 'PUT', queue, null);
      expect(step(c), 'queue', reason: 'the big order is still first');
      tests = ['mo2', 'mo1'];
      await send(c, 'PUT', queue, null);
      expect(step(c), 'done');
    });

    test('goes on with what is there already', () async {
      tests = ['mo2', 'mo1'];
      orders = [build('mo1', 5, monday), build('mo2', '2.0000', monday)];
      moveAssembly('BENCH-2', day(0));
      final c = _boot(http(), active: 'fullBench');
      await start(c);
      expect(step(c), 'open');
      await send(c, 'GET', '/production/planning-board', null);
      expect(step(c), 'full');
      c.read(tutorialProvider.notifier).next();
      await pumpEventQueue(times: 200);
      expect(step(c), 'done', reason: 'a free slot before that day is fine');
    });

    test('needs the benches and the steps of chapter 39', () async {
      benches = [bench('BENCH-1', division: 'd1'), bench('BENCH-2')];
      routed('BENCH-2');
      final c = _boot(http(), active: 'fullBench');
      await start(c);
      expect(step(c), 'needs', reason: 'not in one division');
      benches = [bench('BENCH-1'), bench('BENCH-2')];
      await send(c, 'PUT', '/production/work-centres/w2', const {});
      expect(step(c), 'routing', reason: 'the steps are on the other bench');
      routed('BENCH-1');
      await send(c, 'POST', '/boms/b2/activate', null);
      expect(step(c), 'orders');
    });

    test('the button takes a free Monday', () async {
      load = {monday: 15};
      final c = _boot(http(), active: 'fullBench');
      await start(c);
      await press(c);
      expect(
        c.read(tutorialProvider).values,
        containsPair('benchDay', nextMonday),
      );
    });

    test('the button finishes what stopped halfway', () async {
      orders = [build('mo1', 5, monday)];
      final c = _boot(http(), active: 'fullBench');
      await start(c);
      expect(step(c), 'orders');
      await press(c);
      expect(
        [for (final o in orders) '${o['id']} ${o['planned_ready_date']}'],
        ['mo1 ${day(toMonday + 11)}', 'mo2 ${day(toMonday + 11)}'],
        reason: 'both on the first Monday that is free',
      );
      expect(
        c.read(tutorialProvider).values,
        containsPair('benchDay', nextMonday),
      );
    });

    test('trying again never leaves a second order', () async {
      // The bench closed after the big order was made, so the small one landed a day later.
      closed = monday;
      orders = [build('mo1', 5, monday), build('mo2', 2, day(toMonday + 1))];
      final c = _boot(http(), active: 'fullBench');
      await start(c);
      expect(step(c), 'orders');
      await press(c);
      expect(step(c), 'open');
      expect(orders, hasLength(2));
      expect(
        c.read(tutorialProvider).values,
        containsPair('benchDay', nextMonday),
      );
    });

    test('an order that was moved by hand is used again', () async {
      orders = [
        {
          ...build('mo1', 5, monday),
          'operations': steps(5, monday, assembly: day(0), on: 'BENCH-2'),
        },
      ];
      final c = _boot(http(), active: 'fullBench');
      await start(c);
      await press(c);
      expect(step(c), 'open');
      expect([for (final o in orders) o['id']], ['mo1', 'mo2']);
      expect([
        for (final o in orders)
          for (final s in o['operations']! as List)
            '${(s as Map)['work_centre_code']} ${s['planned_start']}',
      ], everyElement('BENCH-1 $nextMonday'));
    });

    test('late work of others may not fill that Monday', () async {
      // The test run of chapter 39, and as much as fits next to the small assembly.
      late = {'BENCH-1': 15, 'BENCH-2': 300};
      final c = _boot(http(), active: 'fullBench');
      await start(c);
      await press(c);
      expect(step(c), 'open');

      for (final tooMuch in [
        {'BENCH-1': 16},
        {'BENCH-2': 301},
      ]) {
        orders = [];
        late = tooMuch;
        final c = _boot(http(), active: 'fullBench');
        await start(c);
        await press(c);
        expect(step(c), 'orders', reason: '$tooMuch');
        expect(orders, isEmpty, reason: '$tooMuch');
        expect(c.read(tutorialProvider).actionError?.problem, isNotNull);
      }
    });

    test('without a free Monday the button makes nothing', () async {
      Future<void> refused(String reason) async {
        final c = _boot(http(), active: 'fullBench');
        await start(c);
        await press(c);
        expect(step(c), 'orders', reason: reason);
        expect(orders, isEmpty, reason: reason);
        final error = c.read(tutorialProvider).actionError;
        expect(
          error?.problem?.text(lookupAppLocalizations(const Locale('en'))),
          contains('no Monday'),
          reason: reason,
        );
      }

      units = 2;
      await refused('two units for half a day each');
      units = 1;
      load = {for (var w = 0; w < 8; w++) day(toMonday + 7 * w): 60};
      await refused('work on every Monday');
    });

    test('an order somebody made by hand is left alone', () async {
      orders = [
        build('mo1', 5, monday, notes: ''),
        build('mo2', 2, monday, notes: ''),
      ];
      final c = _boot(http(), active: 'fullBench');
      await start(c);
      expect(step(c), 'orders');
    });
  });

  group('chapter 41', () {
    var customers = <Map<String, Object?>>[];
    var chances = <Map<String, Object?>>[];
    var activities = <Map<String, Object?>>[];
    var thread = <Map<String, Object?>>[];
    var quotations = <Map<String, Object?>>[];

    Map<String, Object?> chance(
      String id,
      String stage, {
      String customer = 'k1',
      String value = '29000.00',
    }) => {
      'id': id,
      'customer_id': customer,
      'expected_value': value,
      'stage': stage,
    };

    Map<String, Object?> quotation(
      String id, {
      String quantity = '20.0000',
      String status = 'draft',
      String? of = 'o9',
    }) => {
      'id': id,
      'opportunity_id': of,
      'status': status,
      'lines': [
        {'product_id': 'c1', 'quantity': quantity},
      ],
    };

    const called = {
      'changes': [
        {'field': 'activity_done', 'from': 'call', 'to': 'How many?'},
      ],
    };

    setUp(() {
      customers = [
        {'id': 'k1', 'name': 'Brightwheel Logistics BV', 'active': true},
      ];
      chances = [chance('pump', 'lead', customer: 'k2', value: '8500.00')];
      activities = [];
      thread = [];
      quotations = [];
    });

    FakeHttp http() {
      late final FakeHttp server;
      return server = FakeHttp({
        'GET /api/v1/customers': (_) => {'items': customers},
        'POST /api/v1/customers': (sent) => sent,
        'GET /api/v1/products': (_) => {
          'items': [
            {'id': 'c1', 'code': 'CONV-BELT-1M'},
          ],
        },
        'GET /api/v1/opportunities': (_) {
          final q = server.queries.last;
          return {
            'items': [
              for (final o in chances)
                if ((q['stage'] ?? o['stage']) == o['stage'] &&
                    (q['customer_id'] ?? o['customer_id']) == o['customer_id'])
                  o,
            ],
          };
        },
        'POST /api/v1/opportunities': (sent) => sent,
        for (final id in ['o9', 'pump']) ...{
          'GET /api/v1/opportunities/$id': (_) =>
              chances.firstWhere((o) => o['id'] == id),
          'PUT /api/v1/opportunities/$id': (sent) => sent,
          'POST /api/v1/opportunities/$id/stage': (_) =>
              chances.firstWhere((o) => o['id'] == id),
        },
        'GET /api/v1/chatter/opportunity/o9/activities': (_) => activities,
        'POST /api/v1/chatter/opportunity/o9/activities': (sent) => sent,
        'GET /api/v1/chatter/opportunity/o9/thread': (_) => {'items': thread},
        'GET /api/v1/quotations': (_) => {'items': quotations},
        'POST /api/v1/quotations': (sent) => sent,
        for (final id in ['q1', 'q2']) ...{
          'GET /api/v1/quotations/$id': (_) =>
              quotations.firstWhere((q) => q['id'] == id),
          'PUT /api/v1/quotations/$id': (sent) => sent,
          'POST /api/v1/quotations/$id/accept': (_) => null,
          'POST /api/v1/quotations/$id/convert': (_) => null,
        },
      });
    }

    test('a chance is followed until it is won', () async {
      customers = [];
      final c = _boot(http(), active: 'chances');
      final t = await start(c);
      expect(step(c), 'needs');
      customers = [
        {'id': 'k1', 'name': 'Brightwheel Logistics BV', 'active': true},
      ];
      await send(c, 'POST', '/customers', null);
      expect(step(c), 'open');
      // The list asks for all stages at once.
      await send(c, 'GET', '/opportunities', null);
      expect(step(c), 'open');
      await send(c, 'GET', '/opportunities', null, query: {'stage': 'won'});
      expect(step(c), 'add');

      // Another customer, then a wrong value that is corrected.
      await send(
        c,
        'POST',
        '/opportunities',
        chance('o8', 'lead', customer: 'k2'),
      );
      chances = [...chances, chance('o9', 'lead', value: '2900.00')];
      await send(c, 'POST', '/opportunities', chances.last);
      expect(step(c), 'add');
      chances = [chances.first, chance('o9', 'lead')];
      await send(c, 'PUT', '/opportunities/o9', null);
      expect(step(c), 'call');

      activities = [
        {'id': 'a1', 'kind': 'call'},
      ];
      await send(c, 'POST', '/chatter/opportunity/o9/activities', null);
      expect(step(c), 'called');
      await send(c, 'GET', '/chatter/opportunity/o9/thread', null);
      expect(step(c), 'called');
      thread = [called];
      await send(c, 'GET', '/chatter/opportunity/o9/thread', null);
      expect(step(c), 'qualify');

      chances = [chances.first, chance('o9', 'qualified')];
      await send(c, 'POST', '/opportunities/o9/stage', null);
      expect(step(c), 'quote');

      // Not from the opportunity, then a wrong quantity that is corrected.
      await send(c, 'POST', '/quotations', quotation('q0', of: null));
      quotations = [quotation('q1', quantity: '2.0000')];
      await send(c, 'POST', '/quotations', quotations.single);
      expect(step(c), 'quote');
      quotations = [quotation('q1')];
      await send(c, 'PUT', '/quotations/q1', null);
      expect(step(c), 'proposal');
      expect(c.read(tutorialProvider).values['chanceQuotationId'], 'q1');
      t.next();
      await pumpEventQueue(times: 200);

      // Losing the chance of this chapter is not the one that is asked.
      chances = [chances.first, chance('o9', 'lost')];
      await send(c, 'POST', '/opportunities/o9/stage', null);
      expect(step(c), 'lost');
      chances = [
        chance('pump', 'lost', customer: 'k2'),
        chance('o9', 'proposal'),
      ];
      await send(c, 'POST', '/opportunities/pump/stage', null);
      expect(step(c), 'accept');
      await send(c, 'POST', '/quotations/q1/accept', null);
      expect(step(c), 'done');
    });

    test('an order at once, or a new revision, wins it too', () async {
      for (final path in ['/quotations/q1/convert', '/quotations/q2/accept']) {
        chances = [
          chance('pump', 'lost', customer: 'k2'),
          chance('o9', 'proposal'),
        ];
        thread = [called];
        quotations = [quotation('q2', status: 'superseded'), quotation('q1')];
        final c = _boot(http(), active: 'chances');
        final t = await start(c);
        await send(c, 'GET', '/opportunities', null, query: {'stage': 'won'});
        // Everything that was done before is skipped.
        expect(step(c), 'proposal');
        t.next();
        await pumpEventQueue(times: 200);
        expect(step(c), 'accept');
        chances = [chances.first, chance('o9', 'won')];
        await send(c, 'POST', path, null);
        expect(step(c), 'done', reason: path);
      }
    });

    test(
      'a chance that was lost does not count as the one to follow',
      () async {
        chances = [chance('o9', 'lost')];
        final c = _boot(http(), active: 'chances');
        await start(c);
        await send(c, 'GET', '/opportunities', null, query: {'stage': 'won'});
        expect(step(c), 'add');
      },
    );
  });

  group('chapter 42', () {
    var orders = <Map<String, Object?>>[];
    var reports = <Map<String, Object?>>[];
    var schedules = <Map<String, Object?>>[];

    Map<String, Object?> report({
      bool shared = true,
      bool mine = true,
      String kind = 'pie',
      String y = 'order.total:sum',
    }) => {
      'id': 'r9',
      'name': 'Who buys the most?',
      'shared': shared,
      'mine': mine,
      'definition': {
        'object': 'order',
        'group_by': [
          {'field': 'order.customer_name'},
        ],
        'chart': {'kind': kind, 'x': 'order.customer_name', 'y': y},
      },
    };

    Map<String, Object?> schedule({
      String of = 'r9',
      String frequency = 'weekly',
    }) => {
      'id': 's1',
      'source': 'custom',
      'report_id': of,
      'frequency': frequency,
      'active': true,
    };

    Map<String, Object?> result(
      List<String> keys,
      List<List<Object?>> rows, [
      Object? chart,
    ]) => {
      'columns': [
        for (final k in keys) {'key': k},
      ],
      'rows': rows,
      'chart': chart,
    };

    const keys = ['order.customer_name', 'order.records:count'];
    const all = [...keys, 'order.total:sum'];

    setUp(() {
      orders = [
        {'id': 'o1', 'customer_id': 'k1'},
        {'id': 'o2', 'customer_id': 'k1'},
        {'id': 'o3', 'customer_id': 'k2'},
      ];
      reports = [];
      schedules = [];
    });

    FakeHttp http() => FakeHttp({
      'GET /api/v1/orders': (_) => {'items': orders},
      'POST /api/v1/orders': (sent) => sent,
      'GET /api/v1/custom-reports/catalog': (_) => <String, Object?>{},
      'POST /api/v1/custom-reports/run': (sent) => sent,
      'GET /api/v1/custom-reports': (_) => reports,
      'POST /api/v1/custom-reports': (sent) => sent,
      'PUT /api/v1/custom-reports/r9': (sent) => sent,
      'PUT /api/v1/custom-reports/r12': (sent) => sent,
      'GET /api/v1/custom-reports/r9/export': (_) => null,
      'GET /api/v1/custom-reports/r10/export': (_) => null,
      'GET /api/v1/report-schedules': (_) => schedules,
      'POST /api/v1/report-schedules': (sent) => sent,
      'PUT /api/v1/report-schedules/s1': (sent) => sent,
    });

    test('a question becomes a report, a PDF and a weekly mail', () async {
      final third = orders.removeLast();
      final c = _boot(http(), active: 'report');
      await start(c);
      expect(step(c), 'needs');
      orders.add(third);
      await send(c, 'POST', '/orders', null);
      expect(step(c), 'open');
      await send(c, 'GET', '/custom-reports/catalog', null);
      expect(step(c), 'count');

      Future<void> run(Object? r) => send(c, 'POST', '/custom-reports/run', r);

      // Without the grouping by customer it is one number.
      await run(
        result(
          ['order.records:count'],
          [
            [7],
          ],
        ),
      );
      expect(step(c), 'count');
      await run(
        result(keys, [
          ['Alpha', 2],
          ['Brightwheel', 4],
        ]),
      );
      expect(step(c), 'total');

      await run(
        result(all, [
          ['Alpha', 2, 126.35],
          ['Brightwheel', 4, 68294],
        ]),
      );
      expect(step(c), 'total', reason: 'the smallest is first');
      final rows = [
        ['Brightwheel', 4, 68294],
        ['Alpha', 2, 126.35],
      ];
      await run(result(all, rows));
      expect(step(c), 'chart');

      Map<String, String> chart(String kind, String y) => {
        'kind': kind,
        'x': 'order.customer_name',
        'y': y,
      };
      await run(result(all, rows, chart('pie', 'order.records:count')));
      await run(result(all, rows, chart('bar', 'order.total:sum')));
      expect(step(c), 'chart');
      await run(result(all, rows, chart('pie', 'order.total:sum')));
      expect(step(c), 'save');

      // Not shared yet: corrected afterwards.
      reports = [report(shared: false)];
      await send(c, 'POST', '/custom-reports', reports.single);
      expect(step(c), 'save');
      // So that "Take me there" opens this report, not an empty one.
      final saving = c.read(tutorialProvider.notifier).step!;
      expect(
        c.read(tutorialProvider).context.resolve(saving.reopenRoute!),
        '/reports/r9/edit',
      );
      reports = [report()];
      await send(c, 'PUT', '/custom-reports/r9', null);
      expect(step(c), 'pdf');
      expect(c.read(tutorialProvider).values['reportId'], 'r9');

      const export = '/custom-reports/r9/export?format=';
      await send(c, 'GET', '${export}csv&language=en', null);
      expect(step(c), 'pdf');
      await send(c, 'GET', '${export}pdf&language=en&as_of=2027-01-01', null);
      expect(step(c), 'mail');

      await send(c, 'POST', '/report-schedules', schedule(of: 'r1'));
      schedules = [schedule(frequency: 'daily')];
      await send(c, 'POST', '/report-schedules', schedules.single);
      expect(step(c), 'mail');
      schedules = [schedule()];
      await send(c, 'PUT', '/report-schedules/s1', null);
      expect(step(c), 'done');
    });

    test('a new report takes the place of a deleted one', () async {
      reports = [report()];
      final c = _boot(http(), active: 'report');
      await start(c);
      await send(c, 'GET', '/custom-reports/catalog', null);
      expect(step(c), 'pdf');
      String? id() => c.read(tutorialProvider).values['reportId'];

      await send(c, 'POST', '/custom-reports', {...report(), 'id': 'r10'});
      expect((step(c), id()), ('pdf', 'r10'));
      await send(c, 'GET', '/custom-reports/r10/export?format=pdf', null);
      expect(step(c), 'mail');
      // Another report than that of the chapter changes nothing.
      await send(c, 'POST', '/custom-reports', {
        ...report(kind: 'bar'),
        'id': 'r11',
      });
      expect(id(), 'r10');
      await send(c, 'PUT', '/custom-reports/r12', {...report(), 'id': 'r12'});
      await send(c, 'POST', '/report-schedules', schedule(of: 'r12'));
      expect((step(c), id()), ('done', 'r12'));
    });

    test('the report of an earlier time is not opened again', () async {
      reports = [report()];
      final c = _boot(http(), active: 'report');
      await start(c);
      await send(c, 'GET', '/custom-reports/catalog', null);
      expect(c.read(tutorialProvider).values['reportId'], 'r9');

      reports = [];
      await c.read(tutorialProvider.notifier).start('report');
      await pumpEventQueue();
      await send(c, 'GET', '/custom-reports/catalog', null);
      expect(step(c), 'count');
      final save = reportMission.steps.firstWhere((s) => s.id == 'save');
      final now = c.read(tutorialProvider).context;
      expect(now.resolve(save.reopenRoute!), isNull);
    });

    test('the texts name the choices as the screens do', () {
      for (final locale in AppLocalizations.supportedLocales) {
        final l = lookupAppLocalizations(locale);
        final sum = outputSuffix(l, locale.languageCode, 'order.total:sum');
        expect(l.tutReportTotalBody, contains('($sum)'));
        expect(l.tutReportChartBody, contains('($sum)'));
        expect(l.tutReportMailBody, contains(l.rsWeekly));
      }
      final de = lookupAppLocalizations(const Locale('de'));
      expect(outputSuffix(de, 'de', 'order.date:month'), 'pro Monat');
      expect(outputSuffix(de, 'de', 'order.date'), isNull);
    });

    test('a report that was saved before is not built again', () async {
      for (final (r, expected) in [
        (report(mine: false), 'count'),
        (report(kind: 'bar'), 'count'),
        (report(), 'pdf'),
      ]) {
        reports = [r];
        final c = _boot(http(), active: 'report');
        await start(c);
        await send(c, 'GET', '/custom-reports/catalog', null);
        expect(step(c), expected);
      }
    });
  });

  group('chapter 44', () {
    const entriesPath = '/kb/entries';
    var entry = <String, Object?>{};
    var tickets = <Map<String, Object?>>[];
    var languages = <String>[];
    final sent = <String>[];

    Map<String, Object?> article({
      Map<String, String> titles = const {'en': 'My conveyor has stopped'},
      String visibility = 'portal',
      String status = 'draft',
      String body = 'Release the red button.',
    }) => {
      'id': 'k1',
      'visibility': visibility,
      'status': status,
      'texts': [
        for (final t in titles.entries)
          {'language': t.key, 'title': t.value, 'summary': '', 'body': body},
      ],
    };
    const both = {
      'en': 'My conveyor has stopped',
      'nl': 'Mijn Transportband staat stil',
    };

    Map<String, Object?> ticket(
      String id,
      TutorialMondayMail mail, {
      String status = 'new',
    }) => {
      'id': id,
      'subject': mail.subject,
      'contact_email': mail.address,
      'priority': mail.kind == 'stopped' ? 'urgent' : 'normal',
      'status': status,
    };

    setUp(() {
      entry = {};
      languages = ['nl', 'fr', 'en', 'de', 'es'];
      sent.clear();
      tickets = [for (final m in tutorialMondayMails('en')) ticket(m.kind, m)];
    });

    FakeHttp http() => FakeHttp({
      'GET /api/v1/me': (_) => {
        'company': {'languages': languages},
      },
      'PUT /api/v1/admin/company/languages': (_) => <String, Object?>{},
      'GET /api/v1/tickets': (_) => {'items': tickets},
      'GET /api/v1$entriesPath': (_) => [
        {'id': 'k0', 'title': 'Opening hours', 'snippet': ''},
        if (entry.isNotEmpty)
          {'id': 'k1', 'title': 'My conveyor has stopped', 'snippet': ''},
      ],
      'GET /api/v1$entriesPath/k1': (_) => entry,
      'POST /api/v1$entriesPath': (body) => body,
      'PUT /api/v1$entriesPath/k1': (body) => body,
      'POST /api/v1$entriesPath/k1/publish': (body) => body,
      for (final t in ['stopped', 'm1']) ...{
        'GET /api/v1/tickets/$t/kb-entries/k1/render': (_) => {'title': 'x'},
        'POST /api/v1/tickets/$t/replies': (_) => {'id': 'r1'},
      },
      'POST /api/v1/helpdesk/inbound': (body) {
        sent.add('$body');
        return {
          'ticket_id': 'm${sent.length}',
          'ticket_number': 'T-m${sent.length}',
          'new_ticket': true,
        };
      },
    });

    Future<ProviderContainer> atWrite() async {
      final c = _boot(http(), active: 'once');
      await start(c);
      expect(step(c), 'open');
      c.read(tutorialProvider.notifier).routeChanged('/kb/new');
      await pumpEventQueue(times: 200);
      return c;
    }

    Future<void> save(
      ProviderContainer c,
      String method,
      String path,
      Map<String, Object?> value,
    ) {
      entry = value;
      return send(c, method, path, value);
    }

    test('an article answers two customers in two languages', () async {
      final c = await atWrite();
      expect(step(c), 'write');
      for (final wrong in [
        article(visibility: 'internal'),
        article(titles: {'en': 'Opening hours'}),
        // The right word in the wrong tab.
        article(titles: {'nl': 'My conveyor has stopped'}),
        article(body: ' '),
      ]) {
        await save(c, 'POST', entriesPath, wrong);
        expect(step(c), 'write', reason: '$wrong');
      }
      // Repaired with Save, it counts too.
      await save(c, 'PUT', '$entriesPath/k1', article());
      expect(step(c), 'translate');
      await save(c, 'PUT', '$entriesPath/k1', article(titles: both));
      expect(step(c), 'publish');
      await save(
        c,
        'POST',
        '$entriesPath/k1/publish',
        article(titles: both, status: 'published'),
      );
      expect(step(c), 'insert');
      await send(c, 'GET', '/tickets/stopped/kb-entries/k1/render', null);
      expect(step(c), 'send');
      await send(c, 'POST', '/tickets/stopped/replies', null);
      expect(step(c), 'next');

      // Taken back in the meantime: nothing to suggest, so no mail.
      entry = article(titles: both);
      await c.read(tutorialProvider.notifier).runAction();
      expect(step(c), 'next');
      expect(sent, isEmpty);
      expect(c.read(tutorialProvider).actionError?.problem, isNotNull);

      entry = article(titles: both, status: 'published');
      await c.read(tutorialProvider.notifier).runAction();
      expect(step(c), 'find');
      expect(sent.single, contains('Subject: Transportband start niet'));
      expect(
        tutorialText(
          lookupAppLocalizations(const Locale('en')),
          'tutOnceFindBody',
          c.read(tutorialProvider).values,
        ),
        contains('Transportband start niet'),
      );
      c.read(tutorialProvider.notifier).routeChanged('/helpdesk/stopped');
      expect(step(c), 'find');
      c.read(tutorialProvider.notifier).routeChanged('/helpdesk/m1');
      expect(step(c), 'again');
      await send(c, 'GET', '/tickets/stopped/kb-entries/k1/render', null);
      expect(step(c), 'again');
      await send(c, 'GET', '/tickets/m1/kb-entries/k1/render', null);
      expect(step(c), 'done');
    });

    test('what was made before is used again', () async {
      for (final (made, expected) in [
        (article(), 'translate'),
        (article(titles: both), 'publish'),
        (article(titles: both, status: 'published'), 'insert'),
        (article(titles: both, status: 'archived'), 'write'),
      ]) {
        entry = made;
        final c = await atWrite();
        expect(step(c), expected, reason: '$made');
      }
      entry = article(titles: both, status: 'published');
      for (final (status, expected) in [('open', 'find'), ('closed', 'next')]) {
        tickets = [
          ...tickets.take(3),
          ticket('m1', tutorialNextMail('nl'), status: status),
        ];
        final c = await atWrite();
        await send(c, 'GET', '/tickets/stopped/kb-entries/k1/render', null);
        await send(c, 'POST', '/tickets/stopped/replies', null);
        expect(step(c), expected);
      }
    });

    test('it asks for a language that the company does not use', () async {
      for (final (locale, list, expected) in [
        (null, ['en'], 'languages'),
        (null, ['nl', 'fr'], 'languages'),
        (null, ['nl', 'en'], 'open'),
        (const Locale('fr'), ['nl', 'en'], 'languages'),
        (const Locale('fr'), ['fr', 'en'], 'open'),
      ]) {
        languages = list;
        final c = _boot(http(), active: 'once');
        if (locale != null) {
          await c.read(localeProvider.notifier).set(locale);
        }
        await start(c);
        expect(step(c), expected, reason: '$locale $list');
        if (expected == 'open') continue;
        // Saved, but still without the right one.
        await send(c, 'PUT', '/admin/company/languages', null);
        await pumpEventQueue(times: 200);
        expect(step(c), 'languages');
        languages = ['en', 'nl', 'fr'];
        await send(c, 'PUT', '/admin/company/languages', null);
        await pumpEventQueue(times: 200);
        expect(step(c), 'open');
      }
    });

    test('without the ticket of Maya it starts with chapter 43', () async {
      tickets = [];
      final c = _boot(http(), active: 'once');
      await start(c);
      expect(step(c), 'needs');
    });

    test('the texts to type and the mails belong together', () {
      const word = {
        'en': 'conveyor',
        'nl': 'transportband',
        'fr': 'convoyeur',
        'de': 'förderband',
        'es': 'cinta',
      };
      for (final lang in tutorialMailLanguages) {
        final l = lookupAppLocalizations(Locale(lang));
        final next = tutorialNextMail(lang);
        final maya = tutorialMondayMails(lang)[1];
        for (final text in [
          l.tutOnceWriteBody,
          l.tutOnceWriteHint,
          next.subject,
          maya.subject,
        ]) {
          expect(text.toLowerCase(), contains(word[lang]));
        }
        expect(
          l.tutOnceTranslateBody.toLowerCase(),
          contains(word[lang == 'en' ? 'nl' : 'en']),
        );
        // The rule of chapter 43 sorts Maya's mail, not this one.
        expect(next.subject, isNot(maya.subject));
        for (final label in [l.kbNewArticle, l.kbTitle]) {
          expect(l.tutOnceOpenBody, contains(label));
        }
        for (final label in [
          l.adminTitle,
          l.adminCompany,
          l.adminLanguagesTitle,
          l.adminLanguagesAdd,
          l.save,
        ]) {
          expect(l.tutOnceLanguagesBody, contains(label));
        }
        expect(l.tutOnceWriteBody, contains(l.kbAudiencePortal));
        expect(l.tutOnceWriteBody, contains(l.save));
        expect(l.tutOncePublishBody, contains(l.kbPublish));
        expect(l.tutOnceInsertBody('x'), contains(l.kbSuggestedArticles));
        expect(l.tutOnceInsertBody('x'), contains(l.kbInsertText));
        expect(l.tutOnceInsertHint, contains(l.kbInsertArticle));
        expect(l.tutOnceSendBody, contains(l.send));
        expect(l.tutOnceFindBody('x'), contains(l.helpdesk));
        expect(l.tutOnceFindBody('x'), contains(l.all));
        expect(l.tutOnceFindHint, contains(l.tutTakeMe));
        expect(l.tutOnceAgainBody, contains(l.kbInsertText));
      }
    });
  });

  group('chapter 43', () {
    const rulesPath = '/helpdesk/automation/rules';
    var rules = <Map<String, Object?>>[];
    var tickets = <Map<String, Object?>>[];

    Map<String, Object?> rule({
      String word = 'stopped',
      String trigger = 'created',
      bool active = true,
      String priority = 'urgent',
      String recipient = 'customer',
      String? last,
      Map<String, Object?> also = const {},
    }) => {
      'id': 'u1',
      'name': 'Standing still',
      'active': active,
      'trigger': trigger,
      'conditions': {
        'subject_contains': word,
        'priorities': <String>[],
        'team_id': null,
        ...also,
      },
      'actions': [
        {'kind': 'set_priority', 'value': priority},
        {'kind': 'add_tag', 'value': 'breakdown'},
        {'kind': 'send_email', 'recipient': recipient, 'subject': 'x'},
        if (last != null) {'kind': 'set_priority', 'value': last},
      ],
    };

    Map<String, Object?> ticket(
      String id,
      String subject, {
      String priority = 'urgent',
      String status = 'new',
      String from = tutorialCustomerMail,
    }) => {
      'id': id,
      'number': 'T-$id',
      'subject': subject,
      'contact_email': from,
      'priority': priority,
      'status': status,
    };

    setUp(() {
      rules = [];
      tickets = [ticket('old', 'Request for quotation: CONV-BELT-1M')];
    });

    final sent = <String>[];
    FakeHttp http({bool Function()? fails}) => FakeHttp({
      'GET /api/v1/tickets': (_) => {'items': tickets},
      'GET /api/v1$rulesPath': (_) => rules,
      'POST /api/v1$rulesPath': (sent) => sent,
      'PUT /api/v1$rulesPath/u1': (sent) => sent,
      'POST /api/v1/helpdesk/automation/dry-run': (sent) => sent,
      'POST /api/v1/helpdesk/inbound': (body) {
        sent.add('$body');
        if (fails?.call() ?? false) return const FakeStatus(500, null);
        return {
          'ticket_id': 'm${sent.length}',
          'ticket_number': 'T-m${sent.length}',
          'new_ticket': true,
        };
      },
    });
    setUp(sent.clear);

    Future<void> next(ProviderContainer c) async {
      c.read(tutorialProvider.notifier).next();
      await pumpEventQueue(times: 200);
    }

    void show(ProviderContainer c, String location) =>
        c.read(tutorialProvider.notifier).routeChanged(location);

    test('a rule puts the mail about the stopped conveyor on top', () async {
      final c = _boot(http(), active: 'urgent');
      await start(c);
      expect(step(c), 'open');
      show(c, '/helpdesk/automation');
      await pumpEventQueue(times: 200);
      expect(step(c), 'rule');
      await next(c);
      expect(step(c), 'actions');
      await next(c);
      expect(step(c), 'mail');

      for (final wrong in [
        rule(word: 'opening'),
        rule(word: 'o'),
        rule(word: ''),
        rule(trigger: 'updated'),
        rule(active: false),
        rule(priority: 'high'),
        rule(recipient: 'team'),
        rule(last: 'low'),
        rule(also: {'team_id': 'x'}),
        rule(
          also: {
            'priorities': ['low'],
          },
        ),
      ]) {
        rules = [wrong];
        await send(c, 'POST', rulesPath, wrong);
        expect(step(c), 'mail', reason: '$wrong');
      }
      // The pencil repairs it.
      rules = [rule(word: ' Stopped ')];
      await send(c, 'PUT', '$rulesPath/u1', rules.single);
      expect(step(c), 'dryRun');

      Future<void> dryRun(String result, {String trigger = 'created'}) =>
          send(c, 'POST', '/helpdesk/automation/dry-run', {
            'ticket_number': 'T-old',
            'trigger': trigger,
            'rules': [
              {'rule_id': 'other', 'result': 'no_match'},
              {'rule_id': 'u1', 'result': result},
            ],
          });
      await dryRun('matched');
      expect(step(c), 'dryRun');
      await dryRun('no_match', trigger: 'updated');
      expect(step(c), 'dryRun');
      await dryRun('no_match');
      expect(step(c), 'monday');

      await c.read(tutorialProvider.notifier).runAction();
      expect(step(c), 'list');
      expect(sent, hasLength(3));
      expect(sent[1], contains('Subject: Conveyor stopped'));
      expect(sent[1], contains(tutorialCustomerMail));
      expect(sent[0] + sent[2], isNot(contains(tutorialCustomerMail)));
      show(c, '/helpdesk/m1');
      expect(step(c), 'list');
      show(c, '/helpdesk/m2');
      expect(step(c), 'read');
      await next(c);
      expect(step(c), 'done');
    });

    test('a rule saved early skips the window', () async {
      final c = _boot(http(), active: 'urgent');
      await start(c);
      show(c, '/helpdesk/automation');
      await pumpEventQueue(times: 200);
      expect(step(c), 'rule');
      rules = [rule()];
      await send(c, 'POST', rulesPath, rules.single);
      expect(step(c), 'dryRun');
    });

    Future<ProviderContainer> atMonday(FakeHttp h) async {
      rules = [rule(word: 'gestopt')];
      final c = _boot(h, active: 'urgent');
      await start(c);
      show(c, '/helpdesk/automation');
      await pumpEventQueue(times: 200);
      await send(c, 'POST', '/helpdesk/automation/dry-run', {
        'trigger': 'created',
        'rules': [
          {'rule_id': 'u1', 'result': 'no_match'},
        ],
      });
      expect(step(c), 'monday');
      return c;
    }

    test('without the rule no mail arrives', () async {
      final c = await atMonday(http());
      rules = [rule(active: false)];
      await c.read(tutorialProvider.notifier).runAction();
      expect(step(c), 'monday');
      expect(sent, isEmpty);
      expect(c.read(tutorialProvider).actionError?.problem, isNotNull);
    });

    test(
      'the mails are in the language of the rule, and arrive once',
      () async {
        var broken = true;
        final c = await atMonday(http(fails: () => broken && sent.length == 2));
        await c.read(tutorialProvider.notifier).runAction();
        expect(step(c), 'monday');
        broken = false;
        // A pause in between does not make them new mails.
        c.read(tutorialProvider.notifier).pause();
        await c.read(tutorialProvider.notifier).resume();
        await pumpEventQueue(times: 200);
        await c.read(tutorialProvider.notifier).runAction();
        expect(step(c), 'list');
        // The text names the mail that arrived, not its translation.
        expect(
          tutorialText(
            lookupAppLocalizations(const Locale('en')),
            'tutUrgentListBody',
            c.read(tutorialProvider).values,
          ),
          contains('Transportband gestopt'),
        );
        expect(sent[1], contains('Subject: Transportband gestopt'));
        String id(String mail) =>
            RegExp('Message-ID: (.*)').firstMatch(mail)![1]!;
        expect(sent.map(id).toList().sublist(2, 4), [id(sent[0]), id(sent[1])]);
        expect(sent.map(id).toSet(), hasLength(3));
      },
    );

    test('an open ticket of an earlier Monday is used again', () async {
      for (final (lang, t, missing, expected) in [
        ('en', ticket('c', 'Conveyor stopped'), '', 'list'),
        ('es', ticket('c', 'Cinta parada'), '', 'list'),
        ('en', ticket('c', 'Conveyor stopped'), 'invoice', 'monday'),
        ('nl', ticket('c', 'Conveyor stopped'), '', 'monday'),
        (
          'en',
          ticket('c', 'Conveyor stopped', priority: 'normal'),
          '',
          'monday',
        ),
        ('en', ticket('c', 'Conveyor stopped', status: 'closed'), '', 'monday'),
      ]) {
        tickets = [
          tickets.first,
          t,
          for (final m in tutorialMondayMails(lang))
            if (m.kind != 'stopped' && m.kind != missing)
              ticket(m.kind, m.subject, priority: 'normal', from: m.address),
        ];
        rules = [rule()];
        final c = _boot(http(), active: 'urgent');
        await start(c);
        show(c, '/helpdesk/automation');
        await pumpEventQueue(times: 200);
        await send(c, 'POST', '/helpdesk/automation/dry-run', {
          'trigger': 'created',
          'rules': [
            {'rule_id': 'u1', 'result': 'no_match'},
          ],
        });
        expect(step(c), expected, reason: '$lang $t $missing');
      }
    });

    test('in every language the word in the text sorts the mails', () {
      for (final locale in AppLocalizations.supportedLocales) {
        final l = lookupAppLocalizations(locale);
        final lang = locale.languageCode;
        // "... and type: stopped. Leave the window open ..."
        final word = l.tutUrgentRuleBody.split(': ').last.split('.').first;
        expect(tutorialMondayLanguage(word, lang), lang, reason: word);
        expect(l.tutUrgentNoRule, contains(word));
        expect(
          tutorialText(l, 'tutUrgentListBody'),
          contains(tutorialMondayMails(lang)[1].subject),
        );
        expect(l.tutUrgentRuleBody, contains(l.subjectContains));
        expect(l.tutUrgentRuleBody, contains(l.ruleTriggerCreated));
        expect(l.tutUrgentActionsBody, contains(l.priorityUrgent));
        expect(
          l.tutUrgentMailBody('{ticket_number}'),
          contains(l.actionSendEmail),
        );
        expect(l.tutUrgentDryRunBody, contains(l.ruleResultNoMatch));
        expect(l.tutUrgentDryRunBody, contains(l.dryRunRun));
        expect(l.tutUrgentReadBody, contains(l.slaFirstResponse));
      }
      expect(tutorialMondayLanguage('e'), isNull);
    });
  });
}
