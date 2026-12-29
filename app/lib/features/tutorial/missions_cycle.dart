import 'model.dart';
import 'simulated_orders.dart';

/// The motor of chapter 1: the product that is counted twice.
const _motor = 'MOT-3P-055';

Map? _stock(Object? stocks) =>
    [
          for (final json in tutorialRecords(stocks))
            ...tutorialRecords(json['items']),
        ]
        .where(
          (r) =>
              r['product_code'] == _motor &&
              (num.tryParse('${r['on_hand']}') ?? 0) > 0,
        )
        .firstOrNull;

/// The plan makes counts, and asks for a second count.
bool _planned(Object? plan, MissionContext _) =>
    plan is Map &&
    plan['configured'] == true &&
    plan['active'] == true &&
    plan['tolerance_percent'] != null;

/// The planned count of the warehouse in [details]: the open one of the plan, or a page of posted
/// counts, of which the last planned one counts.
Map? _count(Object? details) {
  for (final d in tutorialRecords(details)) {
    if (d['count'] case final Map open) return open;
    return tutorialRecords(d['items'])
        .where((c) => c['planned'] == true && c['status'] == 'posted')
        .firstOrNull;
  }
  return null;
}

bool _posted(Object? detail, [MissionContext? _]) =>
    detail is Map &&
    detail['count'] is Map &&
    (detail['count'] as Map)['status'] == 'posted';

/// A line has to be counted again, or was.
bool _again(Object? detail, MissionContext _) =>
    _posted(detail) ||
    tutorialRecords(detail is Map ? detail['lines'] : null)
        .any((l) => l['recount'] == true);

const _path = '/inventory/count-plans/{warehouseId}';
const _countPath = '/inventory/counts/{countId}';

/// A step on the screen of the count: done when a [call] answers with a count that is as [done]
/// says.
MissionStep _onCount(
  String id, {
  required List<String> targets,
  required OnApi call,
  required bool Function(Object? detail, MissionContext ctx) done,
}) => MissionStep(
  id: id,
  hasHint: true,
  route: '/stock/counts/{countId}',
  targets: targets,
  completion: call,
  probe: Probe('/api/v1$_countPath', done: done),
  // Somebody else may have checked or posted it, or the answer got lost.
  recheckOn: const [OnApi('GET', _countPath)],
);

/// Chapter 36: TradoCraft plans the counts, and a wrong number is counted a second time.
final cycleMission = Mission(
  id: 'cycle',
  steps: [
    MissionStep(
      id: 'needs',
      probe: Probe(
        '/api/v1/inventory/warehouses',
        expand: (json, _) => [
          for (final w in tutorialRecords(json))
            if (w['active'] == true && w['code'] == 'MAIN')
              '/api/v1/inventory/stock?q=$_motor&limit=200'
                  '&warehouse_id=${w['id']}',
        ],
        done: (json, _) => _stock(json) != null,
        capture: (json, _) => {
          'warehouseId': '${_stock(json)!['warehouse_id']}',
        },
      ),
    ),
    const MissionStep(
      id: 'plan',
      hasHint: true,
      route: '/stock/count-plan',
      targets: ['plan-save', 'plan-settings', 'count-plan', 'stock-counts'],
      completion: OnApi('PUT', _path, predicate: _planned),
      probe: Probe('/api/v1$_path', done: _planned),
    ),
    const MissionStep(id: 'classes', hasHint: true, route: '/stock/count-plan'),
    MissionStep(
      id: 'now',
      hasHint: true,
      route: '/stock/count-plan',
      targets: const ['plan-now', 'count-plan', 'stock-counts'],
      completion: const OnApi('POST', '$_path/counts'),
      capture: (json) => {
        'countId':
            '${json is Map && json['count'] is Map ? (json['count'] as Map)['id'] : null}',
      },
      probe: Probe(
        '/api/v1$_path',
        expand: (plan, ctx) => [
          if (plan is Map && plan['open_count_id'] != null)
            '/api/v1/inventory/counts/${plan['open_count_id']}'
          else
            '/api/v1/inventory/counts?status=posted&limit=200'
                '&warehouse_id=${ctx.values['warehouseId']}',
        ],
        done: (json, _) => _count(json) != null,
        capture: (json, _) => {'countId': '${_count(json)?['id']}'},
      ),
      // The count may be there already, for instance when the answer got lost.
      recheckOn: const [OnApi('GET', _path)],
    ),
    _onCount(
      'first',
      targets: const ['count-check'],
      call: const OnApi('POST', '$_countPath/(check|post)', predicate: _again),
      done: _again,
    ),
    _onCount(
      'second',
      targets: const ['count-post-confirm', 'count-post'],
      call: const OnApi('POST', '$_countPath/post'),
      done: _posted,
    ),
    const MissionStep(id: 'accuracy', route: '/stock/count-accuracy'),
    const MissionStep(id: 'done'),
  ],
);
