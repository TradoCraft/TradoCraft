import 'model.dart';
import 'simulated_orders.dart';

const _motor = 'MOT-3P-055';
const _supplierCode = 'TUT-SUP-A';
const _closures = '/suppliers/{supplierId}/closures';

/// The forecast of the story in a list of forecasts: 20 conveyors for the whole month after next.
/// For an earlier month the motors would come too late, and the planning does not look much further.
Map? _forecast(Object? json) {
  final now = DateTime.now();
  return tutorialRecords(json).where((f) {
    if (f['product_code'] != tutorialConveyorCode) return false;
    final start = DateTime.tryParse('${f['period_start']}');
    final end = DateTime.tryParse('${f['period_end']}');
    return start != null &&
        end != null &&
        start.day == 1 &&
        end == DateTime(start.year, start.month + 1, 0) &&
        (start.year - now.year) * 12 + start.month - now.month == 2 &&
        num.tryParse('${f['quantity']}') == tutorialAheadQuantity;
  }).firstOrNull;
}

Map<String, String> _forecastStart(Object? json) => {
  'forecastStart': '${_forecast(json)!['period_start']}',
};

/// Whether [json] is about the price of the motor, of a supplier that is the preferred one.
bool _preferred(Object? json) =>
    json is Map &&
    json['product_code'] == _motor &&
    json['is_preferred'] == true;

/// Whether the closure [c] is about a week long and falls in the month before the forecast, so
/// that it is in the way of the motors.
bool _inTheWay(Object? c, MissionContext ctx) {
  if (c is! Map) return false;
  final need = tutorialAheadStart(ctx);
  final from = DateTime.tryParse('${c['starts_on']}');
  final until = DateTime.tryParse('${c['ends_on']}');
  if (from == null || until == null) return false;
  return from.isBefore(need) &&
      !until.isBefore(DateTime(need.year, need.month - 1)) &&
      until.difference(from).inDays >= 4;
}

bool _automatic(Object? json, MissionContext _) =>
    json is Map && json['active'] == true;

const _run = ['mrp-run', 'mrp-open'];

/// Chapter 38: buying and building for what will probably be sold, around the days on which the
/// supplier is closed.
final aheadMission = Mission(
  id: 'ahead',
  steps: [
    MissionStep(
      id: 'forecast',
      hasHint: true,
      route: '/mrp/forecasts',
      targets: const [
        'forecast-save',
        'forecast-new',
        'mrp-forecasts',
        'mrp-open',
      ],
      completion: OnApi(
        'POST',
        '/mrp/forecasts',
        predicate: (json, _) => _forecast(json) != null,
      ),
      capture: _forecastStart,
      probe: Probe(
        '/api/v1/mrp/forecasts',
        query: const {'limit': 500},
        done: (json, _) => _forecast(json) != null,
        capture: (json, _) => _forecastStart(json),
      ),
      // A forecast with another quantity can be corrected.
      recheckOn: const [OnApi('PUT', '/mrp/forecasts/[^/]+')],
    ),
    const MissionStep(
      id: 'run',
      hasHint: true,
      route: '/mrp',
      targets: _run,
      completion: OnApi('POST', '/mrp/runs'),
    ),
    const MissionStep(id: 'read', hasHint: true, route: '/mrp'),
    MissionStep(
      id: 'supplier',
      hasHint: true,
      route: '/purchasing',
      completion: OnApi(
        'GET',
        '/suppliers/[^/]+',
        predicate: (json, _) => json is Map && json['code'] == _supplierCode,
      ),
      capture: (json) => {'supplierId': '${(json! as Map)['id']}'},
    ),
    MissionStep(
      id: 'preferred',
      hasHint: true,
      route: '/suppliers/{supplierId}',
      targets: const ['supplier-price-save', 'price-edit-$_motor'],
      completion: OnApi(
        'POST',
        '/suppliers/{supplierId}/products/[^/]+',
        predicate: (json, _) => _preferred(json),
      ),
      probe: Probe(
        '/api/v1/suppliers/{supplierId}/products',
        done: (json, _) => tutorialRecords(json).any(_preferred),
      ),
    ),
    const MissionStep(
      id: 'again',
      hasHint: true,
      route: '/mrp',
      targets: _run,
      completion: OnApi('POST', '/mrp/runs'),
    ),
    MissionStep(
      id: 'closed',
      hasHint: true,
      route: '/suppliers/{supplierId}',
      targets: const ['closure-save', 'closure-add'],
      completion: const OnApi('POST', _closures, predicate: _inTheWay),
      probe: Probe(
        '/api/v1$_closures',
        done: (json, ctx) =>
            tutorialRecords(json).any((c) => _inTheWay(c, ctx)),
      ),
    ),
    const MissionStep(
      id: 'earlier',
      hasHint: true,
      route: '/mrp',
      targets: _run,
      completion: OnApi('POST', '/mrp/runs'),
    ),
    MissionStep(
      id: 'order',
      hasHint: true,
      completion: const ActionCompletion(prepareTutorialAhead),
      probe: Probe(
        '/api/v1/orders',
        query: const {'q': 'TUT-AHEAD', 'limit': 50},
        done: (json, ctx) =>
            tutorialOrderCounts(json, tutorialAheadReference(ctx)),
      ),
    ),
    const MissionStep(id: 'sold', hasHint: true, route: '/mrp/forecasts'),
    const MissionStep(
      id: 'automatic',
      hasHint: true,
      route: '/mrp',
      targets: ['mrp-automatic-save', 'mrp-automatic', 'mrp-open'],
      completion: OnApi('PUT', '/mrp/schedule', predicate: _automatic),
      probe: Probe('/api/v1/mrp/schedule', done: _automatic),
    ),
    const MissionStep(id: 'done'),
  ],
);
