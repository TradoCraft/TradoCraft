import 'model.dart';
import 'simulated_orders.dart';

/// The customer reference of the repair that Brightwheel announces in chapter 27.
const tutorialRepairReference = 'TUT-REPAIR';

/// What is wrong with the conveyor, in the languages of the app.
const _fault = {
  'en': 'The belt stops after ten minutes.',
  'nl': 'De band stopt na tien minuten.',
  'fr': 'La bande s\'arrête après dix minutes.',
  'de': 'Das Band bleibt nach zehn Minuten stehen.',
  'es': 'La cinta se para después de diez minutos.',
};

/// The way a repair goes; a step is done when the repair is at its status or further.
const _way = [
  'announced',
  'received',
  'routed',
  'in_progress',
  'waiting_customer',
  'waiting_parts',
  'completed',
  'shipped',
];

Map? _part(Object? json, String name) =>
    json is Map && json[name] is Map ? json[name] as Map : null;

/// Whether the repair in answer [json] is at [status] or further.
bool _reached(Object? json, String status) =>
    _way.indexOf('${_part(json, 'repair')?['status']}') >= _way.indexOf(status);

Map<String, String> _repairIds(Map? repair) => repair == null
    ? const {}
    : {
        'repairId': '${repair['id']}',
        'repairCustomerId': '${repair['customer_id']}',
      };

Map? _announced(Object? json) => tutorialRecords(json)
    .where(
      (r) =>
          r['customer_reference'] == tutorialRepairReference &&
          r['status'] != 'cancelled',
    )
    .firstOrNull;

Map<String, String> _packageId(Map? parcel) =>
    parcel == null ? const {} : {'repairPackageId': '${parcel['id']}'};

bool _fromCustomer(Map? parcel, MissionContext ctx) =>
    parcel != null && parcel['customer_id'] == ctx.values['repairCustomerId'];

/// Makes the repair that Brightwheel announces, or finds the one an earlier attempt made.
Future<Map<String, String>> prepareTutorialRepair(ActionHost host) async {
  Future<Object?> read(String path, String q) async =>
      (await host.dio.get<Object?>(
        '/api/v1$path',
        queryParameters: {'q': q, 'limit': 20},
      )).data;
  Future<Map> byCode(String path, String code) async =>
      tutorialRecords(await read(path, code))
          .where((r) => r['code'] == code)
          .firstOrNull ??
      (throw StateError('$code of the earlier chapters is missing.'));

  final known = _announced(await read('/repairs', tutorialConveyorCode));
  if (known != null) return _repairIds(known);
  final customer = await byCode('/customers', 'TUT-CUST');
  final conveyor = await byCode('/products', tutorialConveyorCode);
  final made = await host.dio.post<Object?>(
    '/api/v1/repairs',
    data: {
      'customer_id': customer['id'],
      'product_id': conveyor['id'],
      'product_description': conveyor['name'],
      'fault_description': _fault[host.languageCode] ?? _fault['en'],
      'customer_reference': tutorialRepairReference,
      'announced': true,
    },
  );
  return _repairIds(_part(made.data, 'repair'));
}

/// A step on the repair itself that brings it to [status].
MissionStep _statusStep(
  String id,
  String status,
  String target, {
  bool hasHint = true,
}) => MissionStep(
  id: id,
  hasHint: hasHint,
  route: '/repairs/{repairId}',
  targets: [target],
  completion: OnApi(
    'POST',
    '/repairs/{repairId}/status',
    predicate: (json, _) => _reached(json, status),
  ),
  probe: _repairProbe((json) => _reached(json, status)),
);

Probe _repairProbe(bool Function(Object? json) done) =>
    Probe('/api/v1/repairs/{repairId}', done: (json, _) => done(json));

/// Chapter 27: a conveyor comes back, is repaired and returns to the customer.
final repairsMission = Mission(
  id: 'repairs',
  steps: [
    MissionStep(
      id: 'announce',
      hasHint: true,
      completion: const ActionCompletion(prepareTutorialRepair),
      probe: Probe(
        '/api/v1/repairs',
        // The search does not look at the customer reference.
        query: const {'q': tutorialConveyorCode, 'limit': 20},
        done: (json, _) => _announced(json) != null,
        capture: (json, _) => _repairIds(_announced(json)),
      ),
    ),
    MissionStep(
      id: 'register',
      hasHint: true,
      route: '/packages',
      targets: const ['parcel-register'],
      completion: OnApi(
        'POST',
        '/packages',
        predicate: (json, ctx) => _fromCustomer(_part(json, 'package'), ctx),
      ),
      capture: (json) => _packageId(_part(json, 'package')),
      probe: Probe(
        '/api/v1/packages',
        // Every parcel that is not closed: a closed one cannot get a repair any more.
        query: const {'status': 'open', 'limit': 100},
        done: (json, ctx) =>
            tutorialRecords(json).any((p) => _fromCustomer(p, ctx)),
        capture: (json, ctx) => _packageId(
          tutorialRecords(json).where((p) => _fromCustomer(p, ctx)).firstOrNull,
        ),
      ),
    ),
    MissionStep(
      id: 'open',
      hasHint: true,
      route: '/intake',
      targets: const ['parcel-open-save', 'parcel-open'],
      // Any parcel of the customer: one opened as something else is closed, and then the next
      // one is the one to go on with.
      completion: OnApi(
        'POST',
        '/packages/[^/]+/open',
        predicate: (json, ctx) =>
            _opened(json) && _fromCustomer(_part(json, 'package'), ctx),
      ),
      capture: (json) => _packageId(_part(json, 'package')),
      probe: Probe(
        '/api/v1/packages/{repairPackageId}',
        done: (json, _) => _opened(json),
      ),
    ),
    MissionStep(
      id: 'match',
      hasHint: true,
      route: '/intake',
      targets: const [
        'parcel-link-confirm',
        'parcel-suggestion',
        'parcel-link',
        'intake-process',
      ],
      // A new repair, made instead of matching, is the one to go on with.
      completion: OnApi(
        'POST',
        '/packages/{repairPackageId}/repairs',
        predicate: (json, _) => _reached(json, 'received'),
      ),
      capture: (json) => _repairIds(_part(json, 'repair')),
      // The parcel knows its repair, also when the answer to the match never arrived.
      probe: Probe(
        '/api/v1/packages/{repairPackageId}',
        done: (json, _) => _linked(json) != null,
        capture: (json, _) => {'repairId': '${_linked(json)!['id']}'},
      ),
    ),
    MissionStep(
      id: 'route',
      hasHint: true,
      route: '/intake',
      targets: const ['repair-route-save', 'repair-route', 'intake-route'],
      completion: const OnApi('POST', '/repairs/{repairId}/route'),
      probe: _repairProbe((json) => _reached(json, 'routed')),
    ),
    _statusStep('start', 'in_progress', 'repair-start'),
    MissionStep(
      id: 'findings',
      hasHint: true,
      route: '/repairs/{repairId}',
      targets: const ['repair-findings-save'],
      completion: OnApi(
        'PUT',
        '/repairs/{repairId}/findings',
        predicate: (json, _) => _found(json),
      ),
      probe: _repairProbe(_found),
    ),
    _statusStep('ready', 'completed', 'repair-complete'),
    _statusStep('ship', 'shipped', 'repair-ship', hasHint: false),
    const MissionStep(id: 'done'),
  ],
);

/// Whether the parcel in answer [json] was opened as a repair.
bool _opened(Object? json) =>
    const {'opened', 'linked'}.contains(_part(json, 'package')?['status']);

/// The repair that the parcel in answer [json] belongs to.
Map? _linked(Object? json) => json is Map && json['repairs'] is List
    ? (json['repairs'] as List).whereType<Map>().firstOrNull
    : null;

/// Whether somebody wrote down what was found.
bool _found(Object? json) =>
    '${_part(json, 'repair')?['findings'] ?? ''}'.trim().isNotEmpty;
