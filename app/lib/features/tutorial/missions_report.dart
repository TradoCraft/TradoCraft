import 'model.dart';
import 'simulated_orders.dart';

const _byCustomer = 'order.customer_name';
const _orders = 'order.records:count';
const _total = 'order.total:sum';

num _number(Object? value) => num.tryParse('$value') ?? 0;

/// Where the column [key] is in the result of a report; -1 when it is not in there.
int _column(Object? json, String key) => json is Map
    ? tutorialRecords(json['columns'])
          .toList()
          .indexWhere((c) => c['key'] == key)
    : -1;

bool _isCounted(Object? json, MissionContext _) =>
    _column(json, _byCustomer) >= 0 && _column(json, _orders) >= 0;

/// The customer with the highest total comes first.
bool _isRanked(Object? json, MissionContext ctx) {
  final total = _column(json, _total);
  if (total < 0 || !_isCounted(json, ctx)) return false;
  final totals = [
    for (final row in (json! as Map)['rows'] as List? ?? const [])
      if (row is List && row.length > total) _number(row[total]),
  ];
  return totals.length > 1 &&
      [for (var i = 1; i < totals.length; i++) totals[i - 1] >= totals[i]]
          .every((ok) => ok) &&
      totals.first > totals.last;
}

bool _hasPie(Object? chart) =>
    chart is Map &&
    chart['kind'] == 'pie' &&
    chart['x'] == _byCustomer &&
    chart['y'] == _total;

bool _isDrawn(Object? json, MissionContext _) =>
    json is Map && _hasPie(json['chart']);

/// The report of this chapter, however the learner calls it.
bool _isReport(Object? report, [MissionContext? _]) {
  final d = report is Map ? report['definition'] : null;
  return d is Map &&
      d['object'] == 'order' &&
      report is Map &&
      report['shared'] == true &&
      report['mine'] == true &&
      tutorialRecords(d['group_by']).any((g) => g['field'] == _byCustomer) &&
      _hasPie(d['chart']);
}

/// A report of the learner that was just saved, finished or not.
bool _isMine(Object? report, MissionContext _) =>
    report is Map && report['definition'] is Map && report['mine'] == true;

Map<String, String> _reportId(Object? report) =>
    report is Map && report['definition'] is Map
    ? {'reportId': '${report['id']}'}
    : const {};

Map<String, String> _noReport(Object? _) => const {'reportId': ''};

/// After the report was deleted, a new one takes its place.
const _replaced = [
  OnApi('POST', '/custom-reports', predicate: _isReport),
  OnApi('PUT', '/custom-reports/[^/]+', predicate: _isReport),
];

final _saved = Probe(
  '/api/v1/custom-reports',
  done: (json, _) => tutorialRecords(json).any(_isReport),
  capture: (json, _) => {
    'reportId': '${tutorialRecords(json).firstWhere(_isReport)['id']}',
  },
);

/// For who left the builder. Nothing is highlighted in the builder itself: that would darken the form
/// and the result, and all of it is needed.
const _newReport = ['report-new'];

/// Saving at once skips the steps before it.
const _onSave = [
  OnApi('POST', '/custom-reports'),
  OnApi('PUT', '/custom-reports/[^/]+'),
];

bool _isScheduled(Object? schedule, MissionContext ctx) =>
    schedule is Map &&
    schedule['source'] == 'custom' &&
    schedule['report_id'] == ctx.values['reportId'] &&
    schedule['frequency'] == 'weekly' &&
    schedule['active'] != false;

/// Chapter 42: a report of one's own, from a question to a weekly mail.
final reportMission = Mission(
  id: 'report',
  steps: [
    MissionStep(
      id: 'needs',
      route: '/orders',
      probe: Probe(
        '/api/v1/orders',
        query: const {'limit': 200},
        // One customer is not a list to compare.
        done: (json, _) =>
            tutorialRecords(json).map((o) => o['customer_id']).toSet().length >
            1,
      ),
      recheckOn: const [
        OnApi('POST', '/orders'),
        OnApi('POST', '/quotations/[^/]+/convert'),
      ],
    ),
    const MissionStep(
      id: 'open',
      route: '/reports',
      targets: ['report-new'],
      completion: OnApi('GET', '/custom-reports/catalog'),
      // That of an earlier time may be gone.
      capture: _noReport,
    ),
    MissionStep(
      id: 'count',
      hasHint: true,
      route: '/reports/new',
      targets: _newReport,
      completion: const OnApi(
        'POST',
        '/custom-reports/run',
        predicate: _isCounted,
      ),
      probe: _saved,
      recheckOn: _onSave,
    ),
    MissionStep(
      id: 'total',
      hasHint: true,
      route: '/reports/new',
      targets: _newReport,
      completion: const OnApi(
        'POST',
        '/custom-reports/run',
        predicate: _isRanked,
      ),
      probe: _saved,
      recheckOn: _onSave,
    ),
    MissionStep(
      id: 'chart',
      hasHint: true,
      route: '/reports/new',
      targets: _newReport,
      completion: const OnApi(
        'POST',
        '/custom-reports/run',
        predicate: _isDrawn,
      ),
      probe: _saved,
      recheckOn: _onSave,
    ),
    MissionStep(
      id: 'save',
      hasHint: true,
      route: '/reports/new',
      reopenRoute: '/reports/{reportId}/edit',
      targets: _newReport,
      completion: const OnApi('POST', '/custom-reports', predicate: _isReport),
      capture: _reportId,
      captureOn: const [OnApi('POST', '/custom-reports', predicate: _isMine)],
      probe: _saved,
      // Forgot to share it, or the chart: that can still be changed.
      recheckOn: _onSave,
    ),
    const MissionStep(
      id: 'pdf',
      hasHint: true,
      route: '/reports/{reportId}',
      targets: ['report-pdf'],
      completion: OnApi(
        'GET',
        r'/custom-reports/{reportId}/export\?format=pdf.*',
      ),
      capture: _reportId,
      captureOn: _replaced,
    ),
    const MissionStep(
      id: 'mail',
      hasHint: true,
      route: '/reports/schedules',
      targets: ['schedule-new', 'report-schedules'],
      completion: OnApi('POST', '/report-schedules', predicate: _isScheduled),
      probe: Probe('/api/v1/report-schedules', done: _anyScheduled),
      recheckOn: [OnApi('PUT', '/report-schedules/[^/]+')],
      capture: _reportId,
      captureOn: _replaced,
    ),
    const MissionStep(id: 'done', hasHint: true, route: '/reports'),
  ],
);

bool _anyScheduled(Object? json, MissionContext ctx) =>
    tutorialRecords(json).any((s) => _isScheduled(s, ctx));
