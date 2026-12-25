import 'dart:convert';

import 'package:dio/dio.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:tradocraft_app/app/api.dart';
import 'package:tradocraft_app/app/environments.dart';
import 'package:tradocraft_app/features/field/offline/kv_store.dart';
import 'package:tradocraft_app/features/tutorial/api_events.dart';
import 'package:tradocraft_app/features/tutorial/controller.dart';
import 'package:tradocraft_app/features/tutorial/missions.dart';
import 'package:tradocraft_app/features/tutorial/missions_operations.dart';
import 'package:tradocraft_app/features/tutorial/simulated_mail.dart';
import 'package:tradocraft_app/features/tutorial/targets.dart';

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
    Object? data,
  ) async {
    await c
        .read(dioProvider)
        .request<Object?>(
          '/api/v1$path',
          data: data,
          options: Options(method: method),
        );
    await pumpEventQueue(times: 200);
  }

  group('chapter 20: scanning', () {
    Map<String, Object? Function(Object?)> shop() => {
      'GET /api/v1/products': (_) => {
        'items': [
          {'id': 'x', 'code': 'CONV-BELT-1M-B', 'active': true},
          {'id': 'p1', 'code': 'CONV-BELT-1M', 'active': true},
        ],
      },
      'GET /api/v1/products/p1': (_) => {'barcodes': <Object>[]},
      'GET /api/v1/inventory/counts': (_) => {'items': <Object>[]},
      'GET /api/v1/orders': (_) => {'items': <Object>[]},
    };

    test('barcode, count, repeat order, list, pick, pack and ship', () async {
      final sent = <String>[];
      Object? Function(Object?) note(String name, Object? answer) => (_) {
        sent.add(name);
        return answer;
      };
      final delivery = {'id': 'd1', 'number': 'DN-2', 'status': 'planned'};
      var listed = false;
      late FakeHttp http;
      http = FakeHttp({
        ...shop(),
        // The first order is there; the repeat order was cancelled.
        'GET /api/v1/orders': (_) => {
          'items': [
            {
              'id': 'o0',
              'customer_reference': 'TUT-PO-2',
              'customer_id': 'c1',
              'status': 'cancelled',
            },
            {
              'id': 'o1',
              'customer_reference': 'TUT-PO-1',
              'customer_id': 'c1',
              'status': 'shipped',
            },
          ],
        },
        'PUT /api/v1/products/p1': (b) => b,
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
        'POST /api/v1/quotations': note('quotation', {'id': 'q2'}),
        'POST /api/v1/quotations/q2/send': note('offer', {'id': 'q2'}),
        'POST /api/v1/quotations/q2/convert': note('convert', {
          'order': {'id': 'o2', 'status': 'draft'},
        }),
        'POST /api/v1/orders/o2/send': note('send', {
          'order': {'id': 'o2', 'status': 'sent'},
        }),
        'POST /api/v1/orders/o2/confirm': note('confirm', {
          'order': {'id': 'o2', 'status': 'confirmed'},
        }),
        'GET /api/v1/orders/o2/deliveries': (_) => <Object>[],
        'GET /api/v1/orders/o2': (_) => {
          'lines': [
            {'id': 'l1', 'quantity': '2.0000'},
          ],
        },
        'PUT /api/v1/inventory/order-lines/l1/reservation': note(
          'reserve',
          <String, Object>{},
        ),
        'POST /api/v1/orders/o2/deliveries': note('delivery', delivery),
        'GET /api/v1/pick-lists': (_) => {
          'items': [
            if (listed && http.queries.last['q'] == 'DN-2')
              {'id': 'w1', 'status': 'open'},
          ],
        },
        // The first list of the wave is for another delivery.
        'POST /api/v1/pick-lists': (_) {
          listed = true;
          return [
            {'id': 'w0', 'status': 'open'},
            {'id': 'w1', 'status': 'open'},
          ];
        },
        'GET /api/v1/pick-lists/w1': (_) => {'status': 'open'},
        'POST /api/v1/pick-lists/w1/lines/a/confirm': (b) => b,
        'GET /api/v1/deliveries/d1/packing': (_) => {
          'status': 'planned',
          'complete': false,
          'packages': <Object>[],
        },
        'PUT /api/v1/deliveries/d1/packages/b/lines/l': (b) => b,
        'GET /api/v1/deliveries/d1': (_) => delivery,
        'POST /api/v1/deliveries/d1/ship': (_) => {'status': 'shipped'},
      });
      final c = _boot(http, active: 'scanning');
      final t = await start(c);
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
      expect(step(c), 'order');

      await t.runAction();
      await pumpEventQueue(times: 200);
      expect(sent, [
        'quotation',
        'offer',
        'convert',
        'send',
        'confirm',
        'reserve',
        'delivery',
      ]);
      expect(http.bodies['PUT /api/v1/inventory/order-lines/l1/reservation'], {
        'quantity': '2.0000',
      });
      expect(step(c), 'list');
      expect(
        c.read(tutorialProvider).values,
        containsPair('packNumber', 'DN-2'),
      );

      await send(c, 'POST', '/pick-lists', const {});
      expect(step(c), 'pick');
      expect(c.read(tutorialProvider).values, containsPair('pickListId', 'w1'));
      await send(c, 'POST', '/pick-lists/w1/lines/a/confirm', {
        'status': 'open',
      });
      expect(step(c), 'pick');
      await send(c, 'POST', '/pick-lists/w1/lines/a/confirm', {
        'status': 'completed',
      });
      expect(step(c), 'pack');
      await send(c, 'PUT', '/deliveries/d1/packages/b/lines/l', {
        'complete': false,
      });
      expect(step(c), 'pack');
      await send(c, 'PUT', '/deliveries/d1/packages/b/lines/l', {
        'complete': true,
      });
      expect(step(c), 'ship');
      await send(c, 'POST', '/deliveries/d1/ship', const {});
      expect(step(c), 'done');
    });

    test(
      'a repeat order that got halfway is finished, not made twice',
      () async {
        final http = FakeHttp({
          ...shop(),
          'GET /api/v1/products/p1': (_) => {
            'barcodes': [
              {'code': tutorialBarcode},
            ],
          },
          'GET /api/v1/inventory/counts': (_) => {
            'items': [
              {'id': 'k0', 'product_id': 'p1', 'status': 'cancelled'},
              {'id': 'k1', 'product_id': 'p1', 'status': 'posted'},
            ],
          },
          'GET /api/v1/inventory/counts/k1': (_) => {
            'count': {'id': 'k1', 'status': 'posted'},
          },
          'GET /api/v1/orders': (_) => {
            'items': [
              {
                'id': 'o2',
                'customer_reference': 'TUT-PO-2',
                'status': 'confirmed',
              },
            ],
          },
          'GET /api/v1/orders/o2/deliveries': (_) => <Object>[],
          'GET /api/v1/orders/o2': (_) => {'lines': <Object>[]},
          'POST /api/v1/orders/o2/deliveries': (_) => {
            'id': 'd1',
            'number': 'DN-2',
          },
          'GET /api/v1/pick-lists': (_) => {'items': <Object>[]},
        });
        final c = _boot(http, active: 'scanning');
        final t = await start(c);
        // The barcode and the count were found.
        expect(step(c), 'order');
        await t.runAction();
        await pumpEventQueue(times: 200);
        expect(c.read(tutorialProvider).actionError, isNull);
        expect(step(c), 'list');
      },
    );
  });

  test(
    'chapter 21: a meeting needs the ticket, a room and somebody else',
    () async {
      Map<String, Object?> meeting({
        String ticket = 't1',
        bool room = true,
        int people = 2,
      }) => {
        'id': 'e1',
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
      await send(c, 'PATCH', '/calendar/events/e1', meeting());
      expect(step(c), 'people');
    },
  );

  test('chapter 22: prices now, prices later and an order of 25', () async {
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
}
