import 'model.dart';
import 'simulated_orders.dart';

/// The motor of chapter 1. The planning of chapter 26 ordered 13 of them, which arrive here.
const _motor = 'MOT-3P-055';

/// The place where goods arrive, and the rack for the motors, both in warehouse MAIN.
const _arrivals = 'IN';
const _rack = 'M-01';

Map? _main(Object? json) =>
    tutorialRecords(json).where((w) => w['code'] == 'MAIN').firstOrNull;

/// The active location [code] of warehouse MAIN in the list of warehouses [json].
Map? _place(Object? json, String code) =>
    tutorialRecords(_main(json)?['locations'])
        .where((l) => l['code'] == code && l['active'] == true)
        .firstOrNull;

bool _hasPlaces(Object? json, MissionContext _) =>
    _place(json, _arrivals) != null && _place(json, _rack) != null;

/// Goods arrive in the one place and are kept in the other: a rule sends them nowhere else.
bool _receives(Object? json, MissionContext _) =>
    _place(json, _arrivals)?['purpose'] == 'receiving' &&
    const {'storage', 'picking'}.contains(_place(json, _rack)?['purpose']);

Map<String, String> _mainId(Object? json) => {
  'mainId': '${_main(json)?['id']}',
};

/// A step that is done when the warehouses are as [done] says. The page reads them again after
/// each change, so that answer finishes it.
MissionStep _warehouses(
  String id, {
  required List<String> targets,
  required bool Function(Object? json, MissionContext ctx) done,
}) => MissionStep(
  id: id,
  hasHint: true,
  route: '/stock/warehouses',
  targets: targets,
  completion: OnApi('GET', '/inventory/warehouses', predicate: done),
  capture: _mainId,
  probe: Probe(
    '/api/v1/inventory/warehouses',
    done: done,
    capture: (json, _) => _mainId(json),
  ),
);

/// Whether [rule] sends the motors to their rack.
bool _isMotorRule(Object? rule) =>
    rule is Map &&
    rule['product_code'] == _motor &&
    rule['location'] == 'MAIN/$_rack';

Iterable<Map> _boughtMotors(Object? proposals) =>
    tutorialRecords(proposals)
        .where((p) => p['kind'] == 'purchase' && p['product_code'] == _motor);

/// The approved order for the motors, among the [orders] the planning made.
Map? _motorOrder(Object? orders) => tutorialRecords(orders)
    .where(
      (o) => const {
        'approved',
        'sent',
        'partially_received',
        'received',
      }.contains(o['status']),
    )
    .firstOrNull;

/// The motors in the list of what still has to be put away.
Map? _waiting(Object? json) =>
    tutorialRecords(json is Map ? json['lines'] : null)
        .where((l) => l['product_code'] == _motor)
        .firstOrNull;

/// No motors wait any more: they were put away, in their rack or in another place.
final _putAway = Probe(
  '/api/v1/inventory/put-away',
  query: const {'warehouse_id': '{mainId}'},
  done: (json, _) => json is Map && _waiting(json) == null,
);

/// Motors in their rack: whoever has them there is past the scanning.
final _inRack = Probe(
  '/api/v1/inventory/stock',
  query: const {'q': _motor, 'limit': 50},
  done: (json, _) => _stored(json) != null,
  capture: (json, _) => _motorId(_stored(json)),
);

Map? _stored(Object? json) =>
    tutorialRecords(json is Map ? json['items'] : null)
        .where(
          (r) =>
              r['product_code'] == _motor &&
              r['location'] == 'MAIN/$_rack' &&
              (num.tryParse('${r['on_hand']}') ?? 0) > 0,
        )
        .firstOrNull;

Map<String, String> _motorId(Object? json) => {
  if (json is Map) 'motorId': '${json['product_id']}',
};

/// Chapter 33: the motors of chapter 26 arrive, and a rule says where they go.
final putAwayMission = Mission(
  id: 'putAway',
  steps: [
    MissionStep(
      id: 'needs',
      probe: Probe(
        '/api/v1/mrp/proposals',
        query: const {'status': 'converted', 'limit': 500},
        expand: (json, _) => [
          for (final p in _boughtMotors(json))
            '/api/v1/purchase-orders/${p['converted_to']}',
        ],
        done: (json, _) => _motorOrder(json) != null,
        capture: (json, _) => {'motorPoId': '${_motorOrder(json)!['id']}'},
      ),
    ),
    _warehouses(
      'places',
      targets: const ['location-new-MAIN', 'stock-warehouses'],
      done: _hasPlaces,
    ),
    _warehouses(
      'receiving',
      targets: const [
        'location-save',
        'location-MAIN/$_arrivals',
        'stock-warehouses',
      ],
      done: _receives,
    ),
    MissionStep(
      id: 'rule',
      hasHint: true,
      route: '/stock/put-away/rules',
      targets: const [
        'rule-save',
        'rule-new',
        'put-away-rules',
        'stock-put-away',
      ],
      completion: OnApi(
        'POST',
        '/inventory/put-away/rules',
        predicate: (json, _) => _isMotorRule(json),
      ),
      probe: Probe(
        '/api/v1/inventory/put-away/rules',
        query: const {'warehouse_id': '{mainId}'},
        done: (json, _) => tutorialRecords(json).any(_isMotorRule),
      ),
      recheckOn: const [OnApi('PUT', '/inventory/put-away/rules/[^/]+')],
    ),
    MissionStep(
      id: 'receive',
      hasHint: true,
      route: '/purchase-orders/{motorPoId}',
      targets: const ['po-receive-submit', 'po-receive'],
      completion: const OnApi('POST', '/purchase-orders/{motorPoId}/receipts'),
      probe: Probe(
        '/api/v1/purchase-orders/{motorPoId}',
        done: (json, _) =>
            json is Map &&
            const {'partially_received', 'received'}.contains(json['status']),
      ),
    ),
    MissionStep(
      id: 'list',
      hasHint: true,
      route: '/stock/put-away',
      targets: const ['stock-put-away'],
      completion: OnApi(
        'GET',
        '/inventory/put-away',
        predicate: (json, _) => _waiting(json) != null,
      ),
      capture: (json) => _motorId(_waiting(json)),
      probe: _inRack,
    ),
    MissionStep(
      id: 'goods',
      hasHint: true,
      route: '/stock/put-away',
      targets: const ['scan-field'],
      completion: OnApi(
        'GET',
        '/inventory/scan',
        predicate: (json, _) =>
            json is Map &&
            tutorialRecords(
              json['matches'],
            ).any((m) => m['kind'] == 'product' && m['product_code'] == _motor),
      ),
      probe: _putAway,
      // Everything can be done by hand too, without a scan.
      recheckOn: const [OnApi('POST', '/inventory/put-away')],
    ),
    MissionStep(
      id: 'rack',
      hasHint: true,
      route: '/stock/put-away',
      targets: const ['scan-field'],
      completion: OnApi(
        'POST',
        '/inventory/put-away',
        predicate: (json, _) => json is Map && json['product_code'] == _motor,
      ),
      capture: _motorId,
      probe: _putAway,
    ),
    const MissionStep(id: 'stock', route: '/stock/products/{motorId}'),
    const MissionStep(id: 'done'),
  ],
);
