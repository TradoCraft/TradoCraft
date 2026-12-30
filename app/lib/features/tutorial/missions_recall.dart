import 'model.dart';
import 'simulated_orders.dart';

const _lotPath = '/inventory/lots/{lotId}';
const _path = '/inventory/recalls/{recallId}';

/// The two orders of the chapter in a page of orders; empty unless both are there.
List<Map> _orders(Object? json) {
  final found = [
    for (final o in tutorialRecallOrders) ?tutorialPickOrder(json, o.reference),
  ];
  return found.length < tutorialRecallOrders.length ? const [] : found;
}

/// The recall of the lot in a page of recalls: the open one goes before one that is over.
Map? _recall(Object? json, MissionContext ctx) {
  final mine = tutorialRecords(json)
      .where((r) => r['lot_id'] == ctx.values['lotId']);
  return mine.where((r) => r['status'] == 'open').firstOrNull ??
      mine.firstOrNull;
}

bool _blocked(Object? json, MissionContext _) =>
    json is Map &&
    json['lot'] is Map &&
    (json['lot'] as Map)['status'] == 'blocked';

/// The customer captured as [who] on a recall.
Map? _customer(Object? json, MissionContext ctx, String who) =>
    tutorialRecords(json is Map ? json['customers'] : null)
        .where((c) => c['customer_id'] == ctx.values[who])
        .firstOrNull;

bool _handled(Object? json, MissionContext ctx, String who) =>
    _customer(json, ctx, who)?['handled_at'] != null;

/// Brightwheel was written to, or needs no mail any more.
bool _mailed(Object? json, MissionContext ctx) =>
    _customer(json, ctx, 'mailCustomerId')?['mail'] != null ||
    _handled(json, ctx, 'mailCustomerId');

/// The mail to Brightwheel is complete, and says which goods it is about.
bool _written(Object? json, MissionContext ctx) =>
    tutorialRecords(json is Map ? json['audience'] : null).any(
      (r) =>
          r['customer_id'] == ctx.values['mailCustomerId'] &&
          r['issues'] is List &&
          (r['issues'] as List).isEmpty &&
          '${r['body']}'.contains(tutorialRecallLot),
    );

/// Whether a saved mail still goes to somebody who was dealt with since: the server then refuses to
/// send it until it is saved again. [answers] holds the recall and the saved mail.
bool _outdated(List<Object?> answers) {
  final handled = {
    for (final json in answers)
      for (final c in tutorialRecords(json is Map ? json['customers'] : null))
        if (c['handled_at'] != null) c['customer_id'],
  };
  return answers.any(
    (json) => tutorialRecords(json is Map ? json['audience'] : null).any(
      (r) =>
          handled.contains(r['customer_id']) &&
          r['issues'] is List &&
          (r['issues'] as List).isEmpty,
    ),
  );
}

bool _closed(Object? json, MissionContext _) =>
    json is Map &&
    json['recall'] is Map &&
    (json['recall'] as Map)['status'] == 'closed';

/// A step that a look at the recall tells to be done.
MissionStep _onRecall(
  String id, {
  required List<String> targets,
  required OnApi call,
  required bool Function(Object? json, MissionContext ctx) done,
  List<OnApi> recheckOn = const [],
}) => MissionStep(
  id: id,
  hasHint: true,
  route: '/stock/recalls/{recallId}',
  targets: targets,
  completion: call,
  probe: Probe('/api/v1$_path', done: done),
  // Somebody else may have done it, or the answer got lost.
  recheckOn: [const OnApi('GET', _path), ...recheckOn],
);

/// The step in which the customer captured as [who] is marked as dealt with.
MissionStep _handleStep(String id, String who) {
  bool done(Object? json, MissionContext ctx) => _handled(json, ctx, who);
  return _onRecall(
    id,
    targets: const ['recall-save', 'recall-edit'],
    call: OnApi('PUT', '$_path/customers/[^/]+', predicate: done),
    done: done,
  );
}

/// Chapter 37: a lot turns out to be bad, and the customers who have it are called back.
final recallMission = Mission(
  id: 'recall',
  steps: [
    MissionStep(
      id: 'goods',
      hasHint: true,
      completion: const ActionCompletion(prepareTutorialRecall),
      probe: Probe(
        '/api/v1/orders',
        query: const {'q': 'TUT-RECALL', 'limit': 50},
        expand: (json, _) {
          final orders = _orders(json);
          return [
            if (orders.isNotEmpty) ...[
              '/api/v1/inventory/lots/page?q=$tutorialRecallLot&limit=50',
              for (final o in orders) '/api/v1/orders/${o['id']}',
              for (final o in orders) '/api/v1/orders/${o['id']}/deliveries',
            ],
          ];
        },
        done: (json, _) =>
            json is List &&
            json.length == 5 &&
            tutorialLot(json.first) != null &&
            json
                .skip(3)
                .every((n) => tutorialPickNote(n)?['status'] == 'shipped'),
        capture: (json, _) {
          String customer(Object? order) =>
              '${((order! as Map)['order'] as Map)['customer_id']}';
          final [lots, mail, phone, ...] = json! as List;
          return {
            'lotId': '${tutorialLot(lots)!['id']}',
            'mailCustomerId': customer(mail),
            'phoneCustomerId': customer(phone),
          };
        },
      ),
    ),
    const MissionStep(
      id: 'open',
      hasHint: true,
      route: '/stock/lots/{lotId}',
      targets: ['stock-lots'],
      completion: OnRoute('/stock/lots/{lotId}'),
    ),
    const MissionStep(
      id: 'block',
      hasHint: true,
      route: '/stock/lots/{lotId}',
      targets: ['reason-confirm', 'lot-block'],
      completion: OnApi('PUT', '$_lotPath/status', predicate: _blocked),
      probe: Probe('/api/v1$_lotPath', done: _blocked),
      recheckOn: [OnApi('GET', _lotPath)],
    ),
    const MissionStep(
      id: 'trace',
      hasHint: true,
      route: '/stock/lots/{lotId}/trace',
      targets: ['lot-trace'],
    ),
    MissionStep(
      id: 'call',
      hasHint: true,
      route: '/stock/lots/{lotId}/trace',
      targets: const ['reason-confirm', 'trace-recall', 'lot-trace'],
      completion: OnApi(
        'POST',
        '/inventory/recalls',
        predicate: (json, ctx) =>
            json is Map &&
            json['recall'] is Map &&
            (json['recall'] as Map)['lot_id'] == ctx.values['lotId'],
      ),
      capture: (json) => {
        'recallId': '${((json! as Map)['recall'] as Map)['id']}',
      },
      probe: Probe(
        '/api/v1/inventory/recalls',
        query: const {'q': tutorialRecallLot, 'limit': 50},
        done: (json, ctx) => _recall(json, ctx) != null,
        capture: (json, ctx) => {'recallId': '${_recall(json, ctx)!['id']}'},
      ),
      // Somebody else may have started it: there is one open recall per lot.
      recheckOn: const [OnApi('GET', '/inventory/recalls(/[^/]+)?')],
    ),
    _handleStep('phone', 'phoneCustomerId'),
    MissionStep(
      id: 'write',
      hasHint: true,
      route: '/stock/recalls/{recallId}/mail',
      targets: const ['mail-preview', 'recall-mail'],
      completion: const OnApi(
        'PUT',
        '/customers/mail-merge',
        predicate: _written,
      ),
      probe: Probe(
        '/api/v1$_path',
        expand: (_, ctx) => [
          '/api/v1/inventory/recalls/${ctx.values['recallId']}',
          '/api/v1/customers/mail-merge?recall_id=${ctx.values['recallId']}',
        ],
        done: (json, ctx) =>
            json is List &&
            (json.any((r) => _mailed(r, ctx)) ||
                json.any((r) => _written(r, ctx)) && !_outdated(json)),
      ),
      recheckOn: const [OnApi('GET', _path)],
    ),
    _onRecall(
      'send',
      targets: const ['mail-queue', 'mail-confirm', 'recall-mail'],
      call: const OnApi('GET', _path, predicate: _mailed),
      done: _mailed,
      // The answer to sending is empty, so the recall itself is read.
      recheckOn: const [OnApi('POST', '/customers/mail-merge/[^/]+/confirm')],
    ),
    _handleStep('answer', 'mailCustomerId'),
    _onRecall(
      'close',
      targets: const ['recall-status'],
      call: const OnApi('PUT', '$_path/status', predicate: _closed),
      done: _closed,
    ),
    const MissionStep(id: 'done'),
  ],
);
