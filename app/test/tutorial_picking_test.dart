import 'dart:convert';

import 'package:dio/dio.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:tradocraft_app/app/api.dart';
import 'package:tradocraft_app/app/environments.dart';
import 'package:tradocraft_app/features/field/offline/kv_store.dart';
import 'package:tradocraft_app/features/inventory/inventory_common.dart';
import 'package:tradocraft_app/features/tutorial/api_events.dart';
import 'package:tradocraft_app/features/tutorial/controller.dart';
import 'package:tradocraft_app/features/tutorial/missions.dart';
import 'package:tradocraft_app/features/tutorial/model.dart';
import 'package:tradocraft_app/features/tutorial/simulated_orders.dart';

import 'fake_http.dart';

/// A container in which every chapter before the picking chapter is done.
ProviderContainer _boot(FakeHttp http) {
  final kv = MemoryKvStore()
    ..data['tutorial.v1.e1.dev:a@x.test'] = jsonEncode({
      'completed': [
        for (final m in allMissions.takeWhile((m) => m.id != 'picking')) m.id,
      ],
      'active': 'picking',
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

Map<String, Object?> _order(int n, {String status = 'confirmed'}) => {
  'id': 'o$n',
  'customer_reference': 'TUT-PICK-$n',
  'status': status,
};

Map<String, Object?> _note(int n, {String status = 'planned'}) => {
  'id': 'n$n',
  'order_id': 'o$n',
  'status': status,
  'line_count': n,
};

/// The demo wave with the [lines] in these states; [notes] are the delivery notes on it.
Map<String, Object?> _list(
  List<String> lines, {
  List<String> notes = const ['n1', 'n2', 'n2'],
}) => {
  'id': 'l1',
  'warehouse_code': 'TUT',
  'status': lines.contains('open') ? 'open' : 'completed',
  'lines': [
    for (final (i, s) in lines.indexed)
      {'delivery_note_id': notes[i], 'status': s},
  ],
};

const _open = ['open', 'open', 'open'];

void main() {
  String step(ProviderContainer c) {
    final s = c.read(tutorialProvider);
    return allMissions
        .firstWhere((m) => m.id == s.activeId)
        .steps[s.stepIndex]
        .id;
  }

  Future<TutorialController> start(ProviderContainer c) async {
    final t = c.read(tutorialProvider.notifier);
    await t.ready;
    await t.resume();
    await pumpEventQueue(times: 200);
    return t;
  }

  test('chapter 20: from the walk to the second delivery', () async {
    // What the server answers next.
    Object? answer;
    Object? wave;
    final http = FakeHttp({
      'GET /api/v1/orders': (_) => {
        'items': [_order(9, status: 'cancelled'), _order(2), _order(1)],
      },
      'GET /api/v1/orders/o1/deliveries': (_) => [_note(1)],
      'GET /api/v1/orders/o2/deliveries': (_) => [
        {..._note(2), 'id': 'old', 'status': 'cancelled'},
        _note(2),
      ],
      'GET /api/v1/pick-lists': (_) => {
        'items': [?wave],
      },
      'GET /api/v1/pick-lists/l1': (_) => wave,
      'POST /api/v1/pick-lists': (_) => answer,
      'GET /api/v1/inventory/scan': (_) => answer,
      'POST /api/v1/pick-lists/l1/lines/x/confirm': (_) => answer,
      'GET /api/v1/deliveries/n1/packing': (_) => {'complete': false},
      'PUT /api/v1/deliveries/n1/packages/p/lines/x': (_) => answer,
      'PUT /api/v1/deliveries/n1/packages/p': (_) => answer,
      'POST /api/v1/deliveries/n1/ship': (_) => {'status': 'shipped'},
      'POST /api/v1/deliveries/n2/ship': (_) => {'status': 'shipped'},
    });
    final c = _boot(http);
    final t = await start(c);
    final dio = c.read(dioProvider);
    expect(step(c), 'plan', reason: 'the orders are there already');
    expect(c.read(tutorialProvider).values, {
      'pickOrder1Id': 'o1',
      'pickNote1Id': 'n1',
      'pickOrder2Id': 'o2',
      'pickNote2Id': 'n2',
    });

    Future<void> send(
      String method,
      String path,
      Object? json,
      String after,
    ) async {
      answer = json;
      await dio.request<Object?>(
        '/api/v1$path',
        options: Options(method: method),
      );
      await pumpEventQueue(times: 50);
      expect(step(c), after, reason: '$method $path $json');
    }

    // A list of other delivery notes, or of one of the two, is not the one.
    for (final notes in [
      ['n1', 'n8', 'n9'],
      ['n2', 'n2', 'n2'],
    ]) {
      wave = _list(_open, notes: notes);
      await send('POST', '/pick-lists', <Object>[], 'plan');
    }
    wave = _list(_open);
    await send('POST', '/pick-lists', <Object>[], 'open');
    t.routeChanged('/delivery/pick-lists/l1');
    expect(step(c), 'place');
    Object scanned(String label) => {
      'matches': [
        {'kind': 'location', 'label': label},
      ],
    };
    await send('GET', '/inventory/scan', scanned('TUT/B-01'), 'place');
    await send('GET', '/inventory/scan', scanned('TUT/A-01'), 'goods');
    const confirm = '/pick-lists/l1/lines/x/confirm';
    await send('POST', confirm, _list(['picked', 'open', 'open']), 'button');
    await send(
      'POST',
      confirm,
      _list(['picked', 'released', 'released']),
      'button',
    );
    await send('POST', confirm, _list(['picked', 'picked', 'open']), 'short');
    await send('POST', confirm, _list(['picked', 'picked', 'short']), 'pack');
    const package = '/deliveries/n1/packages/p';
    await send('PUT', '$package/lines/x', {'complete': false}, 'pack');
    await send('PUT', '$package/lines/x', {'complete': true}, 'weight');
    Object weighing(String? kg) => {
      'packages': [
        {'weight_kg': kg},
      ],
    };
    await send('PUT', package, weighing(null), 'weight');
    await send('PUT', package, weighing('3.5'), 'papers');
    t.next();
    await send('POST', '/deliveries/n1/ship', null, 'second');
    await send('POST', '/deliveries/n2/ship', null, 'rest');
    t.next();
    t.next();
    expect(c.read(tutorialProvider).completed, contains('picking'));
  });

  test('orders found by the probe bring their warehouse along', () async {
    final http = FakeHttp({
      'GET /api/v1/inventory/warehouses': (_) => <Object>[],
      'GET /api/v1/orders': (_) => {
        'items': [_order(1), _order(2)],
      },
      for (final n in [1, 2])
        'GET /api/v1/orders/o$n/deliveries': (_) => [_note(n)],
    });
    final c = _boot(http);
    c.listen(warehousesProvider, (_, _) {});
    await c.read(warehousesProvider.future);
    await start(c);
    expect(step(c), 'plan');
    expect(
      http.requests.where((r) => r == 'GET /api/v1/inventory/warehouses'),
      hasLength(2),
    );
  });

  test('what is already picked and shipped is skipped', () async {
    final done = _list(['picked', 'picked', 'short']);
    final c = _boot(
      FakeHttp({
        'GET /api/v1/orders': (_) => {
          'items': [_order(1), _order(2)],
        },
        for (final n in [1, 2]) ...{
          'GET /api/v1/orders/o$n/deliveries': (_) => [_note(n)],
          'GET /api/v1/deliveries/n$n': (_) => {'status': 'shipped'},
        },
        'GET /api/v1/pick-lists': (_) => {
          'items': [done],
        },
        'GET /api/v1/pick-lists/l1': (_) => done,
        'GET /api/v1/deliveries/n1/packing': (_) => {'status': 'shipped'},
      }),
    );
    final t = await start(c);
    expect(step(c), 'open');
    t.routeChanged('/delivery/pick-lists/l1');
    await pumpEventQueue(times: 200);
    expect(step(c), 'papers');
    t.next();
    await pumpEventQueue(times: 200);
    expect(step(c), 'rest');
  });

  test('the demo data goes on where a failure stopped it', () async {
    // A server that keeps what it is sent, and fails once before the first order is made, and
    // once while the second one is reserved.
    var ids = 0;
    var fail = true;
    var failConvert = true;
    final quotations = <Map>[];
    final products = <Map>[], orders = <Map>[], receipts = <String, Map>{};
    final warehouses = <Map>[], notes = <String, List<Map>>{};
    final reserved = <String, Map>{};
    Map add(List<Map> to, Object? body) {
      final made = {'id': 'id${ids++}', ...body! as Map};
      to.add(made);
      return made;
    }

    Map details(Map o) => {'order': o, 'lines': o['lines']};
    final dio = Dio()
      ..interceptors.add(
        InterceptorsWrapper(
          onRequest: (r, handler) {
            final path = r.path.replaceFirst('/api/v1', '');
            final parts = path.split('/');
            Map order() => orders.firstWhere((o) => o['id'] == parts[2]);
            Object? answer;
            switch ('${r.method} $path') {
              case 'GET /products':
                answer = {'items': products};
              case 'POST /products':
                answer = add(products, r.data);
              case 'GET /customers':
                answer = {
                  'items': [
                    {'id': 'c1', 'code': 'C0001'},
                    {'id': 'c2', 'code': 'C0002'},
                  ],
                };
              case 'GET /inventory/warehouses':
                answer = warehouses;
              case 'POST /inventory/warehouses':
                answer = add(warehouses, r.data)..['locations'] = <Map>[];
              case 'POST /inventory/locations':
                answer = add(
                  warehouses.single['locations'] as List<Map>,
                  r.data,
                );
              case 'POST /inventory/receipts':
                answer = receipts['${(r.data as Map)['id']}'] = r.data as Map;
              case 'GET /orders':
                answer = {'items': orders};
              case 'GET /quotations':
                answer = {
                  'items': [
                    for (final q in quotations)
                      if (q['customer_id'] ==
                              r.queryParameters['customer_id'] &&
                          q['status'] != 'accepted')
                        q,
                  ],
                };
              case 'POST /quotations':
                answer = add(quotations, r.data)..['status'] = 'draft';
              case _ when path.endsWith('/convert'):
                if (failConvert) {
                  failConvert = false;
                  return handler.reject(DioException(requestOptions: r));
                }
                final q = quotations.firstWhere((q) => q['id'] == parts[2])
                  ..['status'] = 'accepted';
                orders.add({
                  'id': 'o${q['id']}',
                  'status': 'draft',
                  'customer_id': q['customer_id'],
                  'lines': [
                    for (final (i, l) in (q['lines'] as List).indexed)
                      {'id': '${q['id']}-$i', ...l as Map},
                  ],
                });
                answer = {'order': orders.last..addAll(r.data as Map)};
              case _ when path.startsWith('/quotations/'):
                answer = quotations.firstWhere((q) => q['id'] == parts[2]);
                if (path.endsWith('/send')) (answer as Map)['status'] = 'sent';
              case _ when path.endsWith('/send'):
                answer = details(order()..['status'] = 'sent');
              case _ when path.endsWith('/confirm'):
                answer = details(order()..['status'] = 'confirmed');
              case _ when path.endsWith('/reservation'):
                if (reserved.length == 2 && fail) {
                  fail = false;
                  return handler.reject(DioException(requestOptions: r));
                }
                answer = reserved[parts[3]] = r.data as Map;
              case _ when path.endsWith('/deliveries') && r.method == 'GET':
                answer = notes[parts[2]] ?? const <Map>[];
              case _ when path.endsWith('/deliveries'):
                answer = add(notes[parts[2]] = [], r.data)..['line_count'] = 1;
              default:
                answer = details(order());
            }
            handler.resolve(
              Response(requestOptions: r, statusCode: 200, data: answer),
            );
          },
        ),
      );
    final host = ActionHost(dio: dio, context: MissionContext());
    for (var i = 0; i < 2; i++) {
      await expectLater(
        prepareTutorialPicking(host),
        throwsA(isA<DioException>()),
      );
    }
    final values = await prepareTutorialPicking(host);
    expect(quotations.map((q) => q['notes']), ['TUT-PICK-1', 'TUT-PICK-2']);
    expect(warehouses, hasLength(1));
    expect(warehouses.single['locations'], hasLength(3));
    expect(products.map((p) => p['code']), [
      'TUT-ROLLER',
      'TUT-BEARING',
      'TUT-BELT',
    ]);
    expect(receipts.values.map((r) => r['quantity']), ['2', '4', '3']);
    expect(orders.map((o) => (o['customer_id'], o['customer_reference'])), [
      ('c1', 'TUT-PICK-1'),
      ('c2', 'TUT-PICK-2'),
    ]);
    expect(reserved.values.map((r) => r['quantity']), ['2', '4', '3']);
    expect(values, {
      'pickOrder1Id': orders[0]['id'],
      'pickNote1Id': notes[orders[0]['id']]!.single['id'],
      'pickOrder2Id': orders[1]['id'],
      'pickNote2Id': notes[orders[1]['id']]!.single['id'],
    });
    // Pressed once more, it only finds what is there.
    final before = ids;
    expect(await prepareTutorialPicking(host), values);
    expect(ids, before);
  });
}
