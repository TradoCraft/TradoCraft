import 'missions_benches.dart';
import 'model.dart';
import 'simulated_orders.dart';

const _board = '/production/planning-board';
const _small = '/production-orders/{smallOrderId}';

/// The board, opened in the week of the two orders.
const _boardRoute = '/production/board?day={benchDay}';

/// What leads to the work of the first bench on that day.
const _toQueue = [
  'board-queue-$tutorialBench1',
  'board-next',
  'board-open',
  'production-capacity',
];

num? _number(Object? value) => num.tryParse('$value');

/// The two benches of chapter 39, both in use and in the same division: a free slot is only looked
/// for within the division.
bool _hasBenches(Iterable<Map> centres) {
  Map? bench(String code) => centres
      .where((w) => w['code'] == code && w['active'] == true)
      .firstOrNull;
  final first = bench(tutorialBench1), second = bench(tutorialBench2);
  return first != null &&
      second != null &&
      first['division_id'] == second['division_id'];
}

/// The centre with [code] on the board.
Map? _centre(Object? json, String code) =>
    tutorialRecords(json is Map ? json['centres'] : null)
        .where((c) => c['code'] == code)
        .firstOrNull;

/// The board shows the first bench on the day of the two orders.
bool _showsDay(Object? json, MissionContext ctx) =>
    tutorialRecords(_centre(json, tutorialBench1)?['days'])
        .any((d) => d['date'] == ctx.values['benchDay']);

/// The assembly of the small order is off the first bench, and is still done in time for its test
/// run. An earlier day on the first bench does not help: the board counts late work on the first day
/// it shows, so that Monday stays too full.
bool _moved(Object? order, MissionContext ctx) {
  final day = ctx.values['benchDay'];
  final step = order is Map
      ? tutorialRecords(order['operations']).firstOrNull
      : null;
  if (step == null || day == null) return false;
  return '${step['planned_end']}'.compareTo(day) <= 0 &&
      step['work_centre_code'] != tutorialBench1;
}

/// On the first bench, the test run of the small order comes before that of the big one.
bool _inOrder(Object? json, MissionContext ctx) {
  final bench = _centre(json, tutorialBench1)?['id'];
  final tests = [
    for (final o in tutorialRecords(json is Map ? json['operations'] : null))
      if (bench != null &&
          o['work_centre_id'] == bench &&
          o['planned_start'] == ctx.values['benchDay'] &&
          _number(o['position']) == 2)
        o['production_order_id'],
  ];
  final small = tests.indexOf(ctx.values['smallOrderId']);
  return small >= 0 && small < tests.indexOf(ctx.values['bigOrderId']);
}

/// Chapter 40: more work than a bench can do in a day, and how the planner solves that.
final fullBenchMission = Mission(
  id: 'fullBench',
  steps: [
    MissionStep(
      id: 'needs',
      route: '/production/work-centres',
      probe: Probe(
        '/api/v1/products',
        query: const {'code': tutorialConveyorCode},
        expand: (_, _) => const [
          '/api/v1/production/work-centres',
          '/api/v1/products?code=$tutorialConveyorCode',
        ],
        done: (json, _) =>
            json is List &&
            json.length == 2 &&
            _hasBenches(tutorialRecords(json.first)) &&
            tutorialRecords(json.last)
                .any((p) => p['code'] == tutorialConveyorCode),
        capture: (json, _) => {
          'cartId':
              '${tutorialRecords((json! as List).last).firstWhere((p) => p['code'] == tutorialConveyorCode)['id']}',
        },
      ),
      recheckOn: const [
        OnApi('POST', '/production/work-centres'),
        OnApi('PUT', '/production/work-centres/[^/]+'),
      ],
    ),
    MissionStep(
      id: 'routing',
      route: '/products/{cartId}',
      probe: Probe(
        '/api/v1/products/{cartId}/boms',
        expand: (json, _) => [
          for (final b in tutorialRecords(json))
            if (b['status'] == 'active') '/api/v1/boms/${b['id']}/routing',
        ],
        done: (json, ctx) =>
            tutorialRecords(json).any((r) => tutorialHasBenchSteps(r, ctx)),
      ),
      recheckOn: const [OnApi('POST', '/boms/[^/]+/activate')],
    ),
    MissionStep(
      id: 'orders',
      hasHint: true,
      completion: const ActionCompletion(prepareTutorialFullBench),
      probe: Probe(
        '/api/v1/production-orders',
        query: const {'q': tutorialConveyorCode, 'limit': 100},
        expand: (json, _) => tutorialBenchCandidates(json),
        done: (json, _) => tutorialBenchOrders(json) != null,
        capture: (json, _) => tutorialBenchOrders(json)!,
      ),
    ),
    const MissionStep(
      id: 'open',
      hasHint: true,
      route: _boardRoute,
      targets: ['board-next', 'board-open', 'production-capacity'],
      completion: OnApi('GET', _board, predicate: _showsDay),
    ),
    const MissionStep(id: 'full', hasHint: true, route: _boardRoute),
    const MissionStep(
      id: 'move',
      hasHint: true,
      route: _boardRoute,
      targets: ['slot-search', 'queue-waiting', ..._toQueue],
      completion: OnApi('GET', _small, predicate: _moved),
      probe: Probe('/api/v1$_small', done: _moved),
      // By a free slot or by dragging the block; the answer of a move holds the order in a wrapper.
      recheckOn: [OnApi('PUT', '$_small/operations/[^/]+/move')],
    ),
    const MissionStep(
      id: 'queue',
      hasHint: true,
      route: _boardRoute,
      targets: ['queue-waiting', ..._toQueue],
      // Saving the order gives an empty answer; the board tells.
      completion: OnApi('GET', _board, predicate: _inOrder),
      probe: Probe(
        '/api/v1$_board',
        query: {'from': '{benchDay}', 'to': '{benchDay}'},
        done: _inOrder,
      ),
      recheckOn: [OnApi('PUT', '/production/work-centres/[^/]+/queue')],
    ),
    const MissionStep(id: 'done', hasHint: true),
  ],
);
