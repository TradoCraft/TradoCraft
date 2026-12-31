import 'package:decimal/decimal.dart';

import 'missions_benches.dart';
import 'model.dart';

/// The demo data of the picking chapter: a small warehouse with three places, three products in it,
/// and two confirmed orders whose delivery notes wait to be picked. It is made through the API, by
/// the button of the chapter, so the earlier chapters still start from an empty stock.

/// The warehouse of the demo orders. Its locations get the barcodes `TUT-A-01`, `TUT-A-02` and
/// `TUT-B-01`, because a barcode is the warehouse and the location unless one is given.
const tutorialPickWarehouse = 'TUT';

/// The carrier of both delivery notes, to find them by in the wave planner.
const tutorialPickCarrier = 'Demo Express';

/// The customer references of the two demo orders; the first is packed first.
const tutorialPickReferences = ['TUT-PICK-1', 'TUT-PICK-2'];

/// The conveyor that the story builds and sells.
const tutorialConveyorCode = 'CONV-BELT-1M';

typedef _Goods = ({
  String product,
  String name,
  String price,
  String location,
  String zone,
  int sequence,
  int stock,
});

const _rollers = (
  product: 'TUT-ROLLER',
  name: 'Conveyor roller 50 mm',
  price: '18.50',
  location: 'A-01',
  zone: 'FRONT',
  sequence: 10,
  stock: 2,
);
const _bearings = (
  product: 'TUT-BEARING',
  name: 'Ball bearing 6204',
  price: '6.40',
  location: 'A-02',
  zone: 'FRONT',
  sequence: 20,
  stock: 4,
);
const _belts = (
  product: 'TUT-BELT',
  name: 'Drive belt 1200 mm',
  price: '32.00',
  location: 'B-01',
  zone: 'BACK',
  sequence: 30,
  stock: 3,
);

/// Who orders what: customers of the demo data, by their codes. Every order takes all there is.
const List<({String reference, String customer, List<_Goods> goods})> _orders =
    [
      (reference: 'TUT-PICK-1', customer: 'C0001', goods: [_rollers]),
      (reference: 'TUT-PICK-2', customer: 'C0002', goods: [_bearings, _belts]),
    ];

/// The records of [json], a page or a list.
List<Map> tutorialRecords(Object? json) {
  final items = json is Map ? json['items'] : json;
  return items is List ? items.whereType<Map>().toList() : const [];
}

/// The demo order with [reference] in a page of orders, unless it was cancelled.
Map? tutorialPickOrder(Object? json, String reference) => tutorialRecords(json)
    .where(
      (o) => o['customer_reference'] == reference && o['status'] != 'cancelled',
    )
    .firstOrNull;

/// Whether the demo order with [reference] is there and confirmed.
bool tutorialOrderCounts(Object? json, String reference) =>
    switch (tutorialPickOrder(json, reference)?['status']) {
      null || 'draft' || 'sent' => false,
      _ => true,
    };

/// The delivery note of an order that counts, in the list of its delivery notes.
Map? tutorialPickNote(Object? json) => tutorialRecords(json)
    .where(
      (n) => n['status'] != 'cancelled' && ((n['line_count'] as num?) ?? 0) > 0,
    )
    .firstOrNull;

/// Reading and sending through the API of [host].
({
  Future<Object?> Function(String path, [Map<String, Object?>? query]) read,
  Future<Map> Function(String path, [Object data]) post,
})
_api(ActionHost host) => (
  read: (path, [query]) async => (await host.dio.get<Object?>(
    '/api/v1$path',
    queryParameters: query,
  )).data,
  post: (path, [data = const <String, Object?>{}]) async =>
      (await host.dio.post<Object?>('/api/v1$path', data: data)).data as Map,
);

/// The confirmed order with [reference] for the customer with the code [customer]. It goes on with
/// order [id], or with the quotation of an attempt that stopped before there was an order.
Future<Map> _confirmedOrder(
  ActionHost host, {
  required Object? id,
  required String reference,
  required String customer,
  required List<Map<String, Object?>> lines,
}) async {
  final (:read, :post) = _api(host);
  if (id == null) {
    final buyer = tutorialRecords(
      await read('/customers', {'q': customer, 'limit': 20}),
    ).where((c) => c['code'] == customer).firstOrNull;
    if (buyer == null) {
      throw StateError('Customer $customer of the demo data is missing.');
    }
    // The notes name the order, so an attempt that stopped before the order goes on with it.
    Map? quotation;
    for (final q in tutorialRecords(
      await read('/quotations', {
        'customer_id': buyer['id'],
        'status': 'draft,sent',
        'limit': 20,
      }),
    )) {
      final found = await read('/quotations/${q['id']}') as Map;
      if (found['notes'] == reference) {
        quotation = found;
        break;
      }
    }
    quotation ??= await post('/quotations', {
      'customer_id': buyer['id'],
      'notes': reference,
      'lines': lines,
    });
    if (quotation['status'] != 'sent') {
      await post('/quotations/${quotation['id']}/send');
    }
    final made = await post('/quotations/${quotation['id']}/convert', {
      'customer_reference': reference,
    });
    id = (made['order'] as Map)['id'];
  }
  var order = await read('/orders/$id') as Map;
  if ((order['order'] as Map)['status'] == 'draft') {
    order = await post('/orders/$id/send');
  }
  if ((order['order'] as Map)['status'] == 'sent') {
    order = await post('/orders/$id/confirm');
  }
  return order;
}

/// Makes the demo data. What is there already is kept, so the button can be pressed again after a
/// failure, and it goes on where it stopped.
Future<Map<String, String>> prepareTutorialPicking(ActionHost host) async {
  final dio = host.dio;
  final (:read, :post) = _api(host);
  final products = <String, String>{};
  final locations = <String, String>{};
  Future<void> stock() async {
    if (locations.isNotEmpty) return;
    final warehouses = tutorialRecords(await read('/inventory/warehouses'));
    final warehouse =
        warehouses
            .where((w) => w['code'] == tutorialPickWarehouse)
            .firstOrNull ??
        await post('/inventory/warehouses', {
          'code': tutorialPickWarehouse,
          'name': 'Spare parts',
        });
    for (final o in _orders) {
      for (final g in o.goods) {
        final product =
            tutorialRecords(
              await read('/products', {'q': g.product, 'limit': 20}),
            ).where((p) => p['code'] == g.product).firstOrNull ??
            await post('/products', {
              'code': g.product,
              'name': g.name,
              'product_type': 'purchased',
              'vat_rate': '21',
              // The price is given per order, so that no price zone needs one.
              'price_on_request': true,
            });
        final location =
            tutorialRecords(warehouse['locations'])
                .where((l) => l['code'] == g.location)
                .firstOrNull ??
            await post('/inventory/locations', {
              'warehouse_id': warehouse['id'],
              'code': g.location,
              'zone': g.zone,
              'pick_sequence': g.sequence,
            });
        // The place gets its stock once: the server knows a receipt by its id.
        await post('/inventory/receipts', {
          'id': location['id'],
          'location_id': location['id'],
          'product_id': product['id'],
          'quantity': '${g.stock}',
          'unit_cost': (Decimal.parse(g.price) * Decimal.parse('0.5'))
              .toString(),
        });
        products[g.product] = '${product['id']}';
        locations[g.product] = '${location['id']}';
      }
    }
  }

  final values = <String, String>{};
  for (final (i, o) in _orders.indexed) {
    var id = tutorialPickOrder(
      await read('/orders', {'q': o.reference, 'limit': 20}),
      o.reference,
    )?['id'];
    var note = id == null
        ? null
        : tutorialPickNote(await read('/orders/$id/deliveries'));
    if (note == null) {
      await stock();
      final order = await _confirmedOrder(
        host,
        id: id,
        reference: o.reference,
        customer: o.customer,
        lines: [
          for (final g in o.goods)
            {
              'product_id': products[g.product],
              'quantity': '${g.stock}',
              'unit_price': g.price,
            },
        ],
      );
      id = (order['order'] as Map)['id'];
      for (final line in tutorialRecords(order['lines'])) {
        final code = products.entries
            .where((p) => p.value == line['product_id'])
            .firstOrNull
            ?.key;
        if (code == null) continue;
        await dio.put<Object?>(
          '/api/v1/inventory/order-lines/${line['id']}/reservation',
          data: {'quantity': line['quantity'], 'location_id': locations[code]},
        );
      }
      note = await post('/orders/$id/deliveries', {
        'carrier': tutorialPickCarrier,
      });
    }
    values['pickOrder${i + 1}Id'] = '$id';
    values['pickNote${i + 1}Id'] = '${note['id']}';
  }
  return values;
}

/// The customer reference of the big order of the planning chapter.
const tutorialPlanReference = 'TUT-PLAN';

/// How many conveyors that order asks for: more than there are, and more than there are motors for.
const tutorialPlanQuantity = 32;

/// Makes the big order of the planning chapter: conveyors for Brightwheel. Pressed again after a
/// failure, it goes on where it stopped.
Future<Map<String, String>> prepareTutorialPlanning(ActionHost host) async => {
  'planOrderId': await _conveyorOrder(
    host,
    tutorialPlanReference,
    tutorialPlanQuantity,
  ),
};

/// The customer reference of the order of the chapter about looking ahead. It names the month of the
/// forecast: played again later, the chapter needs an order that is due in the new month.
String tutorialAheadReference(MissionContext ctx) =>
    'TUT-AHEAD-${tutorialAheadStart(ctx).toIso8601String().substring(0, 7)}';

/// How many conveyors that chapter expects to sell in a month.
const tutorialAheadQuantity = 20;

/// How many of those Brightwheel orders.
const _aheadOrdered = 5;

/// The first day of the month the forecast is for: the month after next, also when that step was
/// skipped.
DateTime tutorialAheadStart(MissionContext ctx) {
  final now = DateTime.now();
  return DateTime.tryParse(ctx.values['forecastStart'] ?? '') ??
      DateTime(now.year, now.month + 2);
}

/// Makes the order that uses up a part of the forecast: due on the 10th of the month it is for.
Future<Map<String, String>> prepareTutorialAhead(ActionHost host) async {
  final start = tutorialAheadStart(host.context);
  final due = DateTime.utc(start.year, start.month, 10);
  await _conveyorOrder(
    host,
    tutorialAheadReference(host.context),
    _aheadOrdered,
    deliveryDate: due.toIso8601String().substring(0, 10),
  );
  return const {};
}

/// The id of the confirmed order of Brightwheel for [quantity] conveyors, made unless it is there.
Future<String> _conveyorOrder(
  ActionHost host,
  String reference,
  int quantity, {
  String? deliveryDate,
}) async {
  final (:read, post: _) = _api(host);
  final id = tutorialPickOrder(
    await read('/orders', {'q': reference, 'limit': 20}),
    reference,
  )?['id'];
  final conveyor = tutorialRecords(
    await read('/products', {'q': tutorialConveyorCode, 'limit': 20}),
  ).where((p) => p['code'] == tutorialConveyorCode).firstOrNull;
  if (conveyor == null) {
    throw StateError('Product $tutorialConveyorCode is missing.');
  }
  final order = await _confirmedOrder(
    host,
    id: id,
    reference: reference,
    customer: 'TUT-CUST',
    lines: [
      {
        'product_id': conveyor['id'],
        'quantity': '$quantity',
        'delivery_date': ?deliveryDate,
      },
    ],
  );
  return '${(order['order'] as Map)['id']}';
}

/// The customer references of the two orders of the recall chapter, by the code of the customer.
const tutorialRecallOrders = [
  // Gets the mail.
  (reference: 'TUT-RECALL-1', customer: 'TUT-CUST', quantity: 6),
  // Is called.
  (reference: 'TUT-RECALL-2', customer: 'C0001', quantity: 4),
];

/// The bad lot of the recall chapter.
const tutorialRecallLot = 'LS-2024-07';

/// The lot of the recall chapter in a page of lots.
Map? tutorialLot(Object? json) => tutorialRecords(json)
    .where(
      (l) =>
          l['lot_number'] == tutorialRecallLot && l['product_code'] == _sensor,
    )
    .firstOrNull;

const _sensor = 'TUT-SENSOR';
const _sensorPlace = 'C-01';
const _sensorStock = 20;
const _sensorPrice = '24.00';

/// Makes the goods of the recall chapter: a lot of light sensors, of which two customers received
/// some. Pressed again after a failure, it goes on where it stopped.
Future<Map<String, String>> prepareTutorialRecall(ActionHost host) async {
  final (:read, :post) = _api(host);
  final warehouse =
      tutorialRecords(await read('/inventory/warehouses'))
          .where((w) => w['code'] == tutorialPickWarehouse)
          .firstOrNull ??
      await post('/inventory/warehouses', {
        'code': tutorialPickWarehouse,
        'name': 'Spare parts',
      });
  final location =
      tutorialRecords(warehouse['locations'])
          .where((l) => l['code'] == _sensorPlace)
          .firstOrNull ??
      await post('/inventory/locations', {
        'warehouse_id': warehouse['id'],
        'code': _sensorPlace,
        'zone': 'BACK',
        'pick_sequence': 40,
      });
  final product =
      tutorialRecords(await read('/products', {'q': _sensor, 'limit': 20}))
          .where((p) => p['code'] == _sensor)
          .firstOrNull ??
      await post('/products', {
        'code': _sensor,
        'name': 'Light sensor',
        'product_type': 'purchased',
        'vat_rate': '21',
        'price_on_request': true,
        'tracking': 'lot',
      });
  // The place gets its stock once: the server knows a receipt by its id.
  await post('/inventory/receipts', {
    'id': location['id'],
    'location_id': location['id'],
    'product_id': product['id'],
    'quantity': '$_sensorStock',
    'lot_number': tutorialRecallLot,
    'unit_cost': '12.00',
  });
  final lot = tutorialLot(
    await read('/inventory/lots/page', {'q': tutorialRecallLot, 'limit': 50}),
  );
  if (lot == null) throw StateError('Lot $tutorialRecallLot is missing.');
  final customers = <String>[];
  for (final o in tutorialRecallOrders) {
    var id = tutorialPickOrder(
      await read('/orders', {'q': o.reference, 'limit': 20}),
      o.reference,
    )?['id'];
    var note = id == null
        ? null
        : tutorialPickNote(await read('/orders/$id/deliveries'));
    if (note == null) {
      final order = await _confirmedOrder(
        host,
        id: id,
        reference: o.reference,
        customer: o.customer,
        lines: [
          {
            'product_id': product['id'],
            'quantity': '${o.quantity}',
            'unit_price': _sensorPrice,
          },
        ],
      );
      id = (order['order'] as Map)['id'];
      for (final line in tutorialRecords(order['lines'])) {
        await host.dio.put<Object?>(
          '/api/v1/inventory/order-lines/${line['id']}/reservation',
          data: {
            'quantity': line['quantity'],
            'location_id': location['id'],
            'lot_id': lot['id'],
          },
        );
      }
      note = await post('/orders/$id/deliveries', {
        'carrier': tutorialPickCarrier,
      });
    }
    if (note['status'] != 'shipped') {
      await post('/deliveries/${note['id']}/ship');
    }
    final order = await read('/orders/$id') as Map;
    customers.add('${(order['order'] as Map)['customer_id']}');
  }
  return {
    'lotId': '${lot['id']}',
    'mailCustomerId': customers.first,
    'phoneCustomerId': customers.last,
  };
}

/// Marks the two production orders of the chapter about a full bench.
const _benchNotes = 'TUT-BENCH';

/// Together 645 minutes on the first bench; 465 once the assembly of the small one is elsewhere. That
/// leaves room for the test run of the chapter before, which is late work as long as it is open.
const _bigBuild = 5, _smallBuild = 2;

/// What the two benches can do in a day.
const _benchDayMinutes = 480;

/// How much late work each bench may have, so that the day still fits after the move: the first one
/// keeps 465 minutes of the two orders, the second one gets the 180 of the small assembly.
const _roomForLate = {
  tutorialBench1: _benchDayMinutes - 465,
  tutorialBench2: _benchDayMinutes - 180,
};

/// Day [days] after today, as the API writes it.
String _dayFromNow(int days) {
  final now = DateTime.now();
  return DateTime.utc(
    now.year,
    now.month,
    now.day + days,
  ).toIso8601String().substring(0, 10);
}

/// The orders in a page of production orders that may be the two of the chapter: which they are,
/// only the orders themselves tell.
List<String> tutorialBenchCandidates(Object? json) => [
  for (final o in tutorialRecords(json))
    if (o['product_code'] == tutorialConveyorCode &&
        const {'released', 'in_progress'}.contains(o['status']) &&
        const {
          _bigBuild,
          _smallBuild,
        }.contains(num.tryParse('${o['quantity']}')))
      '/api/v1/production-orders/${o['id']}',
];

/// The orders of the chapter among [orders] for [quantity] conveyors.
Iterable<Map> _benchBuilds(Object? orders, int quantity) =>
    tutorialRecords(orders).where(
      (o) =>
          o['notes'] == _benchNotes &&
          num.tryParse('${o['quantity']}') == quantity &&
          tutorialBenchMinutes(tutorialRecords(o['operations']).toList()),
    );

/// The day of the test run of [order], when that is still to be done on the first bench. It stays
/// there, whatever happens to the assembly.
String? _testDay(Map order) {
  final test = tutorialRecords(order['operations']).last;
  final day = '${test['planned_start']}';
  return test['work_centre_code'] == tutorialBench1 &&
          test['status'] == 'pending' &&
          day.compareTo(_dayFromNow(0)) >= 0
      ? day
      : null;
}

/// Whether the work on [order] has not begun, so it can be planned on another day.
bool _notStarted(Map order) =>
    tutorialRecords(order['operations']).every((s) => s['status'] == 'pending');

/// The two orders of the chapter and their day, from the answers for the candidates; null unless
/// both are planned on the same day.
Map<String, String>? tutorialBenchOrders(Object? orders) {
  for (final big in _benchBuilds(orders, _bigBuild)) {
    final day = _testDay(big);
    if (day == null) continue;
    for (final small in _benchBuilds(orders, _smallBuild)) {
      if (_testDay(small) == day) {
        return {
          'bigOrderId': '${big['id']}',
          'smallOrderId': '${small['id']}',
          'benchDay': day,
        };
      }
    }
  }
  return null;
}

/// Releases two orders for the same Monday: together more than the first bench can do in a day. It
/// takes the first Monday on which both benches are free, so the numbers in the texts are right, and
/// makes nothing when there is none. What an earlier attempt released is planned on that Monday
/// too, on the first bench, so trying again never leaves a second order behind.
Future<Map<String, String>> prepareTutorialFullBench(ActionHost host) async {
  final (:read, :post) = _api(host);
  Future<List<Object?>> builds() async => [
    for (final path in tutorialBenchCandidates(
      await read('/production-orders', {
        'q': tutorialConveyorCode,
        'limit': 100,
      }),
    ))
      await read(path.substring('/api/v1'.length)),
  ];
  var orders = await builds();
  final ready = tutorialBenchOrders(orders);
  if (ready != null) return ready;

  final toMonday = 8 - DateTime.now().weekday;
  final mondays = [for (var w = 0; w < 8; w++) _dayFromNow(toMonday + 7 * w)];
  final capacity = await read('/production/capacity', {
    // From today: late work counts on the first day of the period.
    'from': _dayFromNow(0),
    'to': mondays.last,
  });
  final benches = tutorialRecords((capacity as Map)['centres'])
      .where((c) => _roomForLate.containsKey(c['code']))
      .toList();
  bool free(String day) =>
      benches.length == 2 &&
      benches.every(
        (c) => tutorialRecords(c['days']).any(
          (d) =>
              d['date'] == day &&
              // One order works on one unit: two half days next to each other are not a whole one.
              c['capacity'] == 1 &&
              d['available_minutes'] == _benchDayMinutes &&
              d['load_minutes'] == 0,
        ),
      );
  final earlier = {
    for (final quantity in const [_bigBuild, _smallBuild])
      quantity: _benchBuilds(orders, quantity).where(_notStarted).firstOrNull,
  };
  // The board starts on that Monday, and shows there all work that should have been done before.
  // The orders of an earlier attempt do not count: they get new dates.
  Future<bool> fits(String day) async {
    final board = await read('/production/capacity', {'from': day, 'to': day});
    return tutorialRecords((board as Map)['centres'])
        .where((c) => _roomForLate.containsKey(c['code']))
        .every((c) {
          num late = tutorialRecords(c['days']).first['load_minutes'] as num;
          for (final order in earlier.values.nonNulls) {
            for (final step in tutorialRecords(order['operations'])) {
              if (step['work_centre_code'] == c['code'] &&
                  '${step['planned_end']}'.compareTo(day) < 0) {
                late -= step['planned_minutes'] as num;
              }
            }
          }
          return late <= _roomForLate[c['code']]!;
        });
  }

  String? day;
  for (final monday in mondays.where(free)) {
    if (await fits(monday)) {
      day = monday;
      break;
    }
  }
  if (day == null) throw TutorialProblem((l) => l.tutFullBenchNoFreeDay);
  final product = tutorialRecords(
    await read('/products', {'code': tutorialConveyorCode}),
  ).firstWhere((p) => p['code'] == tutorialConveyorCode);
  final friday = DateTime.parse('${day}T00:00:00Z')
      .add(const Duration(days: 4))
      .toIso8601String()
      .substring(0, 10);
  final bench1 = benches.firstWhere((c) => c['code'] == tutorialBench1)['id'];
  for (final MapEntry(key: quantity, value: order) in earlier.entries) {
    if (order == null) {
      await post('/production-orders', {
        'product_id': product['id'],
        'quantity': '$quantity',
        'start_date': day,
        'planned_ready_date': friday,
        'notes': _benchNotes,
      });
      continue;
    }
    final path = '/production-orders/${order['id']}';
    for (final step in tutorialRecords(order['operations'])) {
      if (step['work_centre_code'] != tutorialBench1) {
        await host.dio.put<Object?>(
          '/api/v1$path/operations/${step['id']}',
          data: {'work_centre_id': bench1},
        );
      }
    }
    await post('$path/schedule', {'start_date': day});
    await host.dio.put<Object?>(
      '/api/v1$path',
      data: {
        'division_id': order['division_id'],
        'planned_ready_date': friday,
        'notes': _benchNotes,
      },
    );
  }
  orders = await builds();
  final made = tutorialBenchOrders(orders);
  if (made == null) {
    throw StateError('The two orders are not planned on $tutorialBench1.');
  }
  return made;
}
