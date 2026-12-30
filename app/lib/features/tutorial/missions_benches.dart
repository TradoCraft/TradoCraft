import 'model.dart';
import 'simulated_orders.dart';

const _centres = '/production/work-centres';

/// The two benches of the workshop.
const tutorialBench1 = 'BENCH-1', tutorialBench2 = 'BENCH-2';
const _order = '/production-orders/{benchOrderId}';

num? _number(Object? value) => num.tryParse('$value');

/// Whether [w] is the work centre [code] of the story, at the hourly cost the texts count with.
bool _isBench(Object? w, String code) =>
    w is Map &&
    w['code'] == code &&
    w['active'] != false &&
    _number(w['cost_per_hour']) == 45;

/// The step that adds the work centre [code].
MissionStep _bench(String id, String code) => MissionStep(
  id: id,
  hasHint: true,
  route: _centres,
  targets: const ['wc-save', 'add-work-centre', 'production-work-centres'],
  completion: OnApi(
    'POST',
    _centres,
    predicate: (json, _) => _isBench(json, code),
  ),
  probe: Probe(
    '/api/v1$_centres',
    done: (json, _) => tutorialRecords(json).any((w) => _isBench(w, code)),
  ),
  // A wrong code or cost can be corrected.
  recheckOn: const [OnApi('PUT', '$_centres/[^/]+')],
);

/// Whether [json] holds the two work steps of the story: 60 minutes and 60 for each conveyor, and
/// then 15 for each conveyor, both on the first bench. What they are called does not matter.
bool tutorialHasBenchSteps(Object? json, MissionContext ctx) {
  if (json is! Map || json['product_id'] != ctx.values['cartId']) return false;
  final steps = tutorialRecords(json['operations']).toList();
  return tutorialBenchMinutes(steps) &&
      steps.every((s) => s['work_centre_code'] == tutorialBench1);
}

/// Whether [steps] are the two of the story: 60 minutes and 60 for each conveyor, then 15 for each.
bool tutorialBenchMinutes(List<Map> steps) {
  bool takes(Map step, num setup, num run) =>
      _number(step['setup_minutes']) == setup &&
      _number(step['run_minutes_per_unit']) == run;
  return steps.length == 2 &&
      takes(steps.first, 60, 60) &&
      takes(steps.last, 0, 15);
}

Map<String, String> _revisionId(Object? json) => {
  'stepsBomId': '${(json! as Map)['bom_id']}',
};

/// Looks at the work steps of the draft and of the active revision of the conveyor.
Probe _routings({
  required bool Function(Object? routing, MissionContext ctx) done,
  bool capture = false,
}) => Probe(
  '/api/v1/products/{cartId}/boms',
  expand: (json, _) => [
    for (final status in const ['draft', 'active'])
      for (final b in tutorialRecords(json).where((b) => b['status'] == status))
        '/api/v1/boms/${b['id']}/routing',
  ],
  done: (json, ctx) => tutorialRecords(json).any((r) => done(r, ctx)),
  capture: capture
      ? (json, ctx) =>
            _revisionId(tutorialRecords(json).firstWhere((r) => done(r, ctx)))
      : null,
);

/// Whether [o], from the list of orders, can be the order of this chapter: one conveyor, in two
/// steps. Which steps, only the order itself tells.
bool _mayBeBuild(Map o, MissionContext ctx) =>
    o['product_id'] == ctx.values['cartId'] &&
    _number(o['quantity']) == 1 &&
    _number(o['operation_count']) == 2;

/// Whether [o] is an order for one conveyor with the work steps of the story. An order keeps the
/// steps and the cost per hour it was released with, whatever the bill of materials says now.
bool _isBuild(Object? o, MissionContext ctx) {
  if (o is! Map ||
      o['product_id'] != ctx.values['cartId'] ||
      _number(o['quantity']) != 1) {
    return false;
  }
  final steps = tutorialRecords(o['operations']).toList();
  // Without the right to see costs there is no cost per hour in the answer.
  return tutorialBenchMinutes(steps) &&
      steps.every((s) => const {null, 45}.contains(_number(s['cost_rate']))) &&
      // The minutes of a completed order can no longer be corrected.
      (const {'released', 'in_progress'}.contains(o['status']) ||
          o['status'] == 'completed' && _finished(o, ctx));
}

Map<String, String> _buildId(Object? o) => {
  'benchOrderId': '${(o! as Map)['id']}',
};

Map? _firstStep(Object? order) =>
    order is Map ? tutorialRecords(order['operations']).firstOrNull : null;

bool _started(Object? order, MissionContext _) =>
    const {'in_progress', 'done'}.contains(_firstStep(order)?['status']);

/// Whether the first work step took the 150 minutes the texts count with.
bool _finished(Object? order, MissionContext _) =>
    _firstStep(order)?['status'] == 'done' &&
    _number(_firstStep(order)?['actual_minutes']) == 150;

/// Chapter 39: the benches of the workshop, the steps in which a conveyor is built, and what the
/// work costs.
final benchesMission = Mission(
  id: 'benches',
  steps: [
    MissionStep(
      id: 'needs',
      probe: Probe(
        '/api/v1/products',
        query: const {'code': tutorialConveyorCode},
        done: (json, _) =>
            tutorialRecords(json).any((p) => p['code'] == tutorialConveyorCode),
        capture: (json, _) => {
          'cartId':
              '${tutorialRecords(json).firstWhere((p) => p['code'] == tutorialConveyorCode)['id']}',
        },
      ),
    ),
    _bench('first', tutorialBench1),
    _bench('second', tutorialBench2),
    MissionStep(
      id: 'revision',
      hasHint: true,
      route: '/products/{cartId}',
      targets: const ['bom-new-revision'],
      completion: const OnApi('POST', '/products/{cartId}/boms'),
      probe: _routings(
        done: (r, ctx) =>
            r is Map && r['bom_status'] == 'draft' ||
            tutorialHasBenchSteps(r, ctx),
      ),
    ),
    MissionStep(
      id: 'steps',
      hasHint: true,
      route: '/products/{cartId}',
      // The whole table: the card then stays clear of its columns.
      targets: const ['bom-routing', 'bom-save-draft'],
      completion: const OnApi(
        'PUT',
        '/boms/[^/]+/routing',
        predicate: tutorialHasBenchSteps,
      ),
      capture: _revisionId,
      probe: _routings(done: tutorialHasBenchSteps, capture: true),
    ),
    MissionStep(
      id: 'activate',
      hasHint: true,
      route: '/products/{cartId}',
      targets: const ['bom-activate'],
      completion: const OnApi('POST', '/boms/{stepsBomId}/activate'),
      probe: Probe(
        '/api/v1/boms/{stepsBomId}',
        done: (json, _) => json is Map && json['status'] == 'active',
      ),
    ),
    const MissionStep(
      id: 'cost',
      hasHint: true,
      route: '/products/{cartId}',
      targets: ['bom-cost-rollup'],
    ),
    MissionStep(
      id: 'build',
      hasHint: true,
      route: '/production',
      targets: const ['production-build-save', 'production-build'],
      completion: const OnApi(
        'POST',
        '/production-orders',
        predicate: _isBuild,
      ),
      capture: _buildId,
      probe: Probe(
        '/api/v1/production-orders',
        query: const {'q': tutorialConveyorCode, 'limit': 100},
        expand: (json, ctx) => [
          for (final o in tutorialRecords(json))
            if (_mayBeBuild(o, ctx)) '/api/v1/production-orders/${o['id']}',
        ],
        done: (json, ctx) => tutorialRecords(json).any((o) => _isBuild(o, ctx)),
        capture: (json, ctx) =>
            _buildId(tutorialRecords(json).firstWhere((o) => _isBuild(o, ctx))),
      ),
    ),
    const MissionStep(
      id: 'start',
      hasHint: true,
      route: '/production/{benchOrderId}',
      targets: ['operation-start-1'],
      completion: OnApi(
        'POST',
        '$_order/operations/[^/]+/start',
        predicate: _started,
      ),
      probe: Probe('/api/v1$_order', done: _started),
      // A step can also be finished without starting it first.
      recheckOn: [OnApi('POST', '$_order/operations/[^/]+/finish')],
    ),
    const MissionStep(
      id: 'finish',
      hasHint: true,
      route: '/production/{benchOrderId}',
      targets: ['operation-finish-save', 'operation-finish-1'],
      completion: OnApi(
        'POST',
        '$_order/operations/[^/]+/finish',
        predicate: _finished,
      ),
      probe: Probe('/api/v1$_order', done: _finished),
    ),
    const MissionStep(
      id: 'compare',
      hasHint: true,
      route: '/production/{benchOrderId}',
    ),
    const MissionStep(id: 'done'),
  ],
);
