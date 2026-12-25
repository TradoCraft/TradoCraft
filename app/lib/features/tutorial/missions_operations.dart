import 'model.dart';
import 'simulated_mail.dart' show tutorialCustomerMail;
import 'simulated_order.dart';

/// Chapters 20 to 22: scanning in the warehouse, a meeting from a ticket, and the prices of a
/// supplier by date and quantity.

/// The barcode chapter 20 gives the conveyor: a number of the range that GS1 keeps for use within
/// a company, so that it is no real product anywhere.
const tutorialBarcode = '2000000000015';

/// The drive that chapter 22 buys, and the quantity from which it gets cheaper.
const tutorialDriveCode = 'VFD-3P-055';

/// See [tutorialDriveCode].
const tutorialBreakQuantity = 25;

Iterable<Map> _maps(Object? json) {
  final items = json is Map ? json['items'] : json;
  return items is List ? items.whereType<Map>() : const [];
}

num _number(Object? value) => num.tryParse('$value') ?? 0;

Map? _conveyor(Object? json) =>
    _maps(json)
        .where((p) => p['code'] == 'CONV-BELT-1M' && p['active'] != false)
        .firstOrNull;

bool _hasBarcode(Object? json) =>
    json is Map &&
    _maps(json['barcodes']).any((b) => b['code'] == tutorialBarcode);

/// The count in the answer of a count, or [json] itself when it is one of a list.
Map? _count(Object? json) =>
    json is Map ? (json['count'] is Map ? json['count'] as Map : json) : null;

/// The count of the conveyor that is not cancelled.
Map? _conveyorCount(Object? json, MissionContext ctx) => _maps(json)
    .where(
      (c) =>
          c['product_id'] == ctx.values['cartId'] && c['status'] != 'cancelled',
    )
    .firstOrNull;

/// A pick list that still counts: open or done.
Map? _pickList(Object? json) =>
    _maps(json).where((p) => p['status'] != 'cancelled').firstOrNull;

/// Chapter 20: a barcode, a stock count by scanning, and an order that is picked, packed and
/// shipped.
final scanningMission = Mission(
  id: 'scanning',
  steps: [
    MissionStep(
      id: 'needs',
      probe: Probe(
        '/api/v1/products',
        query: const {'q': 'CONV-BELT-1M', 'limit': 50},
        done: (json, _) => _conveyor(json) != null,
        capture: (json, _) {
          final p = _conveyor(json);
          return p == null ? const {} : {'cartId': '${p['id']}'};
        },
      ),
    ),
    MissionStep(
      id: 'barcode',
      hasHint: true,
      route: '/products/{cartId}',
      targets: const ['product-barcodes', 'product-edit'],
      completion: OnApi(
        'PUT',
        '/products/{cartId}',
        predicate: (json, _) => _hasBarcode(json),
      ),
      probe: Probe(
        '/api/v1/products/{cartId}',
        done: (json, _) => _hasBarcode(json),
      ),
    ),
    MissionStep(
      id: 'count',
      hasHint: true,
      route: '/stock/counts',
      targets: const ['count-start', 'count-new'],
      completion: OnApi(
        'POST',
        '/inventory/counts',
        predicate: (json, ctx) =>
            _count(json)?['product_id'] == ctx.values['cartId'],
      ),
      capture: (json) => {'countId': '${_count(json)?['id']}'},
      probe: Probe(
        '/api/v1/inventory/counts',
        query: const {'limit': 50},
        done: (json, ctx) => _conveyorCount(json, ctx) != null,
        capture: (json, ctx) {
          final c = _conveyorCount(json, ctx);
          return c == null ? const {} : {'countId': '${c['id']}'};
        },
      ),
    ),
    MissionStep(
      id: 'scan',
      hasHint: true,
      route: '/stock/counts/{countId}',
      targets: const ['scan-field'],
      completion: const OnApi('POST', '/inventory/counts/{countId}/post'),
      probe: Probe(
        '/api/v1/inventory/counts/{countId}',
        done: (json, _) => _count(json)?['status'] == 'posted',
      ),
    ),
    MissionStep(
      id: 'order',
      completion: const ActionCompletion(takeRepeatOrder),
      probe: Probe(
        '/api/v1/orders',
        query: const {'q': tutorialRepeatReference, 'limit': 20},
        expand: (json, _) => [
          for (final o in _maps(json))
            if (o['customer_reference'] == tutorialRepeatReference &&
                o['status'] != 'cancelled')
              '/api/v1/orders/${o['id']}/deliveries',
        ],
        done: (json, _) => _repeatDelivery(json) != null,
        capture: (json, _) => repeatDeliveryValues(_repeatDelivery(json)),
      ),
    ),
    MissionStep(
      id: 'list',
      hasHint: true,
      route: '/delivery/pick-lists',
      targets: const ['pick-make-save', 'pick-make', 'pick-plan'],
      // Several lists can be made at once, and the answer does not say which one has the delivery
      // of the repeat order: the probe looks that up.
      completion: OnApi('POST', '/pick-lists', predicate: (_, _) => false),
      recheckOn: const [OnApi('POST', '/pick-lists')],
      probe: Probe(
        '/api/v1/pick-lists',
        query: const {'q': '{packNumber}', 'limit': 20},
        done: (json, _) => _pickList(json) != null,
        capture: (json, _) {
          final p = _pickList(json);
          return p == null ? const {} : {'pickListId': '${p['id']}'};
        },
      ),
    ),
    MissionStep(
      id: 'pick',
      hasHint: true,
      route: '/delivery/pick-lists/{pickListId}',
      targets: const ['scan-field'],
      completion: OnApi(
        'POST',
        '/pick-lists/{pickListId}/lines/[^/]+/confirm',
        predicate: (json, _) => json is Map && json['status'] == 'completed',
      ),
      probe: Probe(
        '/api/v1/pick-lists/{pickListId}',
        done: (json, _) => json is Map && json['status'] == 'completed',
      ),
    ),
    MissionStep(
      id: 'pack',
      hasHint: true,
      route: '/delivery/{packDeliveryId}/pack',
      targets: const ['pack-rest'],
      completion: OnApi(
        'PUT',
        '/deliveries/{packDeliveryId}/packages/[^/]+/lines/[^/]+',
        predicate: (json, _) => json is Map && json['complete'] == true,
      ),
      probe: Probe(
        '/api/v1/deliveries/{packDeliveryId}/packing',
        done: (json, _) =>
            json is Map &&
            (json['status'] == 'shipped' ||
                json['complete'] == true && _maps(json['packages']).isNotEmpty),
      ),
    ),
    MissionStep(
      id: 'ship',
      route: '/delivery/{packDeliveryId}/pack',
      targets: const ['pack-ship-confirm', 'pack-ship'],
      completion: const OnApi('POST', '/deliveries/{packDeliveryId}/ship'),
      probe: Probe(
        '/api/v1/deliveries/{packDeliveryId}',
        done: (json, _) => json is Map && json['status'] == 'shipped',
      ),
    ),
    const MissionStep(id: 'done'),
  ],
);

/// The delivery of the repeat order among [json], the deliveries of the orders with its reference.
Map? _repeatDelivery(Object? json) => json is List
    ? json.expand(_maps).where((d) => d['status'] != 'cancelled').firstOrNull
    : null;

Map? _mayasTicket(Object? json) =>
    _maps(json)
        .where((t) => t['contact_email'] == tutorialCustomerMail)
        .firstOrNull;

/// Whether [json] is a meeting about the ticket of the story with a colleague and a room.
bool _planned(Object? json, MissionContext ctx) =>
    json is Map &&
    json['record_id'] == ctx.values['ticketId'] &&
    json['status'] != 'cancelled' &&
    _maps(json['resources']).any((r) => r['kind'] == 'room') &&
    _maps(json['attendees']).length > 1;

/// Chapter 21: a meeting from the ticket, at a time that suits everybody, in a room.
final calendarMission = Mission(
  id: 'calendar',
  steps: [
    MissionStep(
      id: 'needs',
      probe: Probe(
        '/api/v1/tickets',
        query: const {'q': 'CONV-BELT-1M', 'limit': 50},
        done: (json, _) => _mayasTicket(json) != null,
        capture: (json, _) {
          final t = _mayasTicket(json);
          return t == null ? const {} : {'ticketId': '${t['id']}'};
        },
      ),
    ),
    const MissionStep(
      id: 'open',
      route: '/calendar',
      completion: OnRoute('/calendar'),
    ),
    MissionStep(
      id: 'room',
      hasHint: true,
      route: '/calendar',
      targets: const ['cal-resource-add', 'cal-settings'],
      completion: OnApi(
        'POST',
        '/calendar/resources',
        predicate: (json, _) => json is Map && json['kind'] == 'room',
      ),
      probe: Probe(
        '/api/v1/calendar/resources',
        done: (json, _) =>
            _maps(json).any((r) => r['kind'] == 'room' && r['active'] != false),
      ),
    ),
    MissionStep(
      id: 'plan',
      hasHint: true,
      route: '/helpdesk/{ticketId}',
      targets: const ['meeting-save', 'ticket-plan-meeting'],
      completion: const OnApi('POST', '/calendar/events', predicate: _planned),
      capture: (json) => json is Map ? {'eventId': '${json['id']}'} : const {},
      probe: Probe(
        '/api/v1/calendar/events',
        query: const {'record_kind': 'ticket', 'record_id': '{ticketId}'},
        done: (json, ctx) => _maps(json).any((e) => _planned(e, ctx)),
        capture: (json, ctx) => {
          for (final e in _maps(json).where((e) => _planned(e, ctx)).take(1))
            'eventId': '${e['id']}',
        },
      ),
      // A meeting without a room or colleague can get them afterwards.
      recheckOn: const [OnApi('PATCH', '/calendar/events/[^/]+')],
    ),
    const MissionStep(id: 'look', hasHint: true, route: '/calendar'),
    MissionStep(
      id: 'move',
      hasHint: true,
      route: '/calendar',
      targets: const ['meeting-save', 'meeting-edit'],
      completion: const OnApi('PATCH', '/calendar/events/{eventId}'),
    ),
    const MissionStep(
      id: 'people',
      hasHint: true,
      route: '/calendar',
      targets: ['cal-people'],
    ),
    const MissionStep(id: 'done'),
  ],
);

Map? _secondSupplier(Object? json) =>
    _maps(json)
        .where((s) => s['code'] == 'TUT-SUP-B' && s['active'] != false)
        .firstOrNull;

Map? _drive(Object? json) =>
    _maps(json)
        .where((p) => p['product_code'] == tutorialDriveCode)
        .firstOrNull;

bool _hasBreaks(Map set) =>
    _maps(set['breaks'])
        .where((b) => _number(b['min_quantity']) <= tutorialBreakQuantity)
        .length >
    1;

bool _pricesNow(Object? json, MissionContext _) =>
    _maps(json).any((s) => s['in_effect'] == true && _hasBreaks(s));

bool _pricesLater(Object? json, MissionContext _) =>
    _maps(json).any((s) => s['planned'] == true);

/// Whether purchase order [json] buys enough drives from the second supplier for its lower price.
bool _buysDrives(Object? json, MissionContext ctx) =>
    json is Map &&
    json['supplier_id'] == ctx.values['supplierBId'] &&
    json['status'] != 'cancelled' &&
    _maps(json['lines']).any(
      (l) =>
          l['product_id'] == ctx.values['driveId'] &&
          _number(l['quantity']) >= tutorialBreakQuantity,
    );

/// Chapter 22: what a supplier asks per date and per quantity, and an order at the right price.
final offersMission = Mission(
  id: 'offers',
  steps: [
    MissionStep(
      id: 'needs',
      probe: Probe(
        '/api/v1/suppliers',
        query: const {'q': 'TUT-SUP-B'},
        done: (json, _) => _secondSupplier(json) != null,
        capture: (json, _) {
          final s = _secondSupplier(json);
          return s == null ? const {} : {'supplierBId': '${s['id']}'};
        },
      ),
    ),
    MissionStep(
      id: 'product',
      hasHint: true,
      route: '/suppliers/{supplierBId}',
      targets: const ['supplier-price-save', 'supplier-price-add'],
      completion: OnApi(
        'POST',
        '/suppliers/{supplierBId}/products/[^/]+',
        predicate: (json, _) =>
            json is Map && json['product_code'] == tutorialDriveCode,
      ),
      capture: (json) =>
          json is Map ? {'driveId': '${json['product_id']}'} : const {},
      probe: Probe(
        '/api/v1/suppliers/{supplierBId}/products',
        done: (json, _) => _drive(json) != null,
        capture: (json, _) {
          final d = _drive(json);
          return d == null ? const {} : {'driveId': '${d['product_id']}'};
        },
      ),
    ),
    const MissionStep(
      id: 'breaks',
      hasHint: true,
      route: '/suppliers/{supplierBId}',
      targets: [
        'price-set-save',
        'price-set-new',
        'price-sets-$tutorialDriveCode',
      ],
      completion: OnApi(
        'PUT',
        '/suppliers/{supplierBId}/products/{driveId}/prices',
        predicate: _pricesNow,
      ),
      probe: Probe(
        '/api/v1/suppliers/{supplierBId}/products/{driveId}/prices',
        done: _pricesNow,
      ),
    ),
    const MissionStep(
      id: 'later',
      hasHint: true,
      route: '/suppliers/{supplierBId}',
      targets: [
        'price-set-save',
        'price-set-new',
        'price-sets-$tutorialDriveCode',
      ],
      completion: OnApi(
        'PUT',
        '/suppliers/{supplierBId}/products/{driveId}/prices',
        predicate: _pricesLater,
      ),
      probe: Probe(
        '/api/v1/suppliers/{supplierBId}/products/{driveId}/prices',
        done: _pricesLater,
      ),
    ),
    MissionStep(
      id: 'order',
      hasHint: true,
      route: '/purchasing',
      targets: const ['po-form-save', 'po-create'],
      completion: const OnApi(
        'POST',
        '/purchase-orders',
        predicate: _buysDrives,
      ),
      capture: (json) =>
          json is Map ? {'offerPoId': '${json['id']}'} : const {},
      probe: Probe(
        '/api/v1/purchase-orders',
        query: const {'supplier_id': '{supplierBId}'},
        // Of a list, the lines are not given; the newest orders are looked at in full.
        expand: (json, _) => [
          for (final o in _maps(json).take(5))
            '/api/v1/purchase-orders/${o['id']}',
        ],
        done: (json, ctx) =>
            json is List && json.any((o) => _buysDrives(o, ctx)),
        capture: (json, ctx) => {
          if (json is List)
            for (final o in json.where((o) => _buysDrives(o, ctx)).take(1))
              'offerPoId': '${(o as Map)['id']}',
        },
      ),
    ),
    const MissionStep(
      id: 'read',
      hasHint: true,
      route: '/purchase-orders/{offerPoId}',
    ),
    const MissionStep(id: 'done'),
  ],
);
