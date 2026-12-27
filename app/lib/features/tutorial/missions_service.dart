import 'model.dart';
import 'simulated_orders.dart';

Map? _job(Object? json) =>
    json is Map && json['job'] is Map ? json['job'] as Map : null;

/// A job somebody can go to: with a technician and something to do.
bool _ready(Map? job) =>
    job != null &&
    job['status'] != 'cancelled' &&
    job['technicians'] is List &&
    (job['technicians'] as List).isNotEmpty &&
    (num.tryParse('${job['tasks_total']}') ?? 0) > 0;

Map<String, String> _jobId(Map? job) =>
    job == null ? const {} : {'fieldJobId': '${job['id']}'};

/// The job of the list in answer [json] to go on with; the server puts finished jobs last.
Map? _planned(Object? json) => tutorialRecords(json).where(_ready).firstOrNull;

bool _started(Object? json) =>
    const {'in_progress', 'completed'}.contains(_job(json)?['status']);

bool _allDone(Object? json) {
  final job = _job(json);
  return job != null &&
      _ready(job) &&
      '${job['tasks_done']}' == '${job['tasks_total']}';
}

bool _completed(Object? json) => _job(json)?['status'] == 'completed';

bool Function(Object? json) _has(String list) =>
    (json) =>
        json is Map && json[list] is List && (json[list] as List).isNotEmpty;

/// A step on the job itself: done when a POST to [path] below it, or the job as it is, says so.
MissionStep _onJob(
  String id,
  String path,
  List<String> targets,
  bool Function(Object? json) done, {
  bool hasHint = true,
}) => MissionStep(
  id: id,
  hasHint: hasHint,
  route: '/jobs/{fieldJobId}',
  targets: targets,
  completion: OnApi(
    'POST',
    '/field/jobs/{fieldJobId}/$path',
    predicate: (json, _) => done(json),
  ),
  probe: Probe(
    '/api/v1/field/jobs/{fieldJobId}',
    done: (json, _) => done(json),
  ),
);

/// Chapter 28: a technician goes to the customer, does the work and lets the customer sign.
final serviceMission = Mission(
  id: 'service',
  steps: [
    MissionStep(
      id: 'plan',
      hasHint: true,
      route: '/jobs',
      targets: const ['job-save', 'job-new'],
      completion: OnApi(
        'POST',
        '/field/jobs',
        predicate: (json, _) => _ready(_job(json)),
      ),
      capture: (json) => _jobId(_job(json)),
      // A technician or a task that was forgotten can be added to the job afterwards.
      recheckOn: const [
        OnApi('PUT', '/field/jobs/[^/]+'),
        OnApi('POST', '/field/jobs/[^/]+/tasks'),
      ],
      probe: Probe(
        '/api/v1/field/jobs',
        done: (json, _) => _planned(json) != null,
        capture: (json, _) => _jobId(_planned(json)),
      ),
    ),
    _onJob('start', 'start', const ['job-start'], _started),
    _onJob(
      'tasks',
      'tasks/[^/]+/done',
      const ['job-tasks'],
      _allDone,
      hasHint: false,
    ),
    _onJob('time', 'work-logs', const [
      'job-time-save',
      'job-time',
    ], _has('work_logs')),
    _onJob('part', 'parts', const ['job-part-save', 'job-part'], _has('parts')),
    _onJob('sign', 'signature(/declined)?', const [
      'job-sign-pad',
      'job-sign-save',
      'job-sign',
    ], (json) => json is Map && json['signature'] is Map),
    _onJob('complete', 'complete', const [
      'job-complete-save',
      'job-complete',
    ], _completed),
    const MissionStep(
      id: 'report',
      hasHint: true,
      route: '/jobs/{fieldJobId}',
      targets: ['job-report'],
    ),
    const MissionStep(id: 'done'),
  ],
);
