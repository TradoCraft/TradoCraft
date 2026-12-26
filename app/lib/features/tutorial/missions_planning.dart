import 'model.dart';
import 'simulated_orders.dart';

Map<String, String> _orderId(Object? json) =>
    json is Map ? {'plannedPoId': '${json['converted_to']}'} : const {};

bool _builds(Map p) =>
    p['kind'] == 'production' && p['product_code'] == tutorialConveyorCode;

bool _buys(Map p) => p['kind'] == 'purchase';

bool _moves(Map p) => '${p['kind']}'.startsWith('reschedule');

/// The answer to turning a proposal that [accept] takes into an order.
OnApi _converted(bool Function(Map proposal) accept) => OnApi(
  'POST',
  '/mrp/proposals/[^/]+/convert',
  predicate: (json, _) =>
      json is Map && json['proposal'] is Map && accept(json['proposal'] as Map),
);

/// Looks at the proposals with [status], or at all of them.
Probe _proposals(
  String status, {
  required bool Function(List<Map> proposals) done,
  Map<String, String> Function(List<Map> proposals)? capture,
}) => Probe(
  '/api/v1/mrp/proposals',
  query: {'status': status, 'limit': 500},
  done: (json, _) => json is List && done(tutorialRecords(json)),
  capture: capture == null ? null : (json, _) => capture(tutorialRecords(json)),
);

const _run = ['mrp-run', 'mrp-open'];

/// Chapter 26: a big order, and what the planning proposes to build, buy and move.
final planningMission = Mission(
  id: 'planning',
  steps: [
    MissionStep(
      id: 'order',
      hasHint: true,
      completion: const ActionCompletion(prepareTutorialPlanning),
      probe: Probe(
        '/api/v1/orders',
        query: const {'q': tutorialPlanReference, 'limit': 20},
        done: (json, _) =>
            switch (tutorialPickOrder(json, tutorialPlanReference)?['status']) {
              null || 'draft' || 'sent' => false,
              _ => true,
            },
      ),
    ),
    MissionStep(
      id: 'run',
      hasHint: true,
      route: '/mrp',
      targets: _run,
      completion: const OnApi('POST', '/mrp/runs'),
      probe: _proposals('all', done: (p) => p.any(_builds)),
    ),
    const MissionStep(id: 'read', hasHint: true, route: '/mrp'),
    MissionStep(
      id: 'build',
      hasHint: true,
      route: '/mrp',
      targets: const ['mrp-convert-production', 'mrp-open'],
      completion: _converted(_builds),
      probe: _proposals('converted', done: (p) => p.any(_builds)),
    ),
    MissionStep(
      id: 'buy',
      hasHint: true,
      route: '/mrp',
      targets: const ['mrp-supplier-save', 'mrp-convert-purchase', 'mrp-open'],
      completion: _converted(_buys),
      capture: _orderId,
      probe: _proposals(
        'converted',
        done: (p) => p.any(_buys),
        capture: (p) => _orderId(p.where(_buys).firstOrNull),
      ),
    ),
    MissionStep(
      id: 'approve',
      hasHint: true,
      route: '/purchase-orders/{plannedPoId}',
      targets: const ['po-approve'],
      completion: const OnApi('POST', '/purchase-orders/{plannedPoId}/approve'),
      probe: Probe(
        '/api/v1/purchase-orders/{plannedPoId}',
        done: (json, _) => json is Map && json['status'] != 'draft',
      ),
    ),
    MissionStep(
      id: 'sooner',
      hasHint: true,
      route: '/mrp',
      targets: const ['mrp-convert-reschedule', 'mrp-open'],
      completion: _converted(_moves),
      // Without an order of chapter 25 that comes too late, there is nothing to move.
      probe: _proposals('open', done: (p) => !p.any(_moves)),
    ),
    const MissionStep(
      id: 'again',
      hasHint: true,
      route: '/mrp',
      targets: _run,
      completion: OnApi('POST', '/mrp/runs'),
    ),
    const MissionStep(id: 'done'),
  ],
);
