import 'model.dart';
import 'simulated_orders.dart';

const _chance = '/opportunities/{chanceId}';
const _thread = '/chatter/opportunity/{chanceId}';
const _quotation = '/quotations/{chanceQuotationId}';

num? _number(Object? value) => num.tryParse('$value');

/// The possible sale of this chapter: Brightwheel, for the 20 conveyors of the second hall.
bool _isChance(Object? o, MissionContext ctx) =>
    o is Map &&
    o['customer_id'] == ctx.values['chanceCustomerId'] &&
    _number(o['expected_value']) == 29000;

/// The one to go on with: an open one first, so an attempt that was closed does not end the chapter.
Map? _ourChance(Object? json, MissionContext ctx) {
  final ours = tutorialRecords(json).where((o) => _isChance(o, ctx)).toList();
  return ours
          .where((o) => o['stage'] != 'won' && o['stage'] != 'lost')
          .firstOrNull ??
      ours.where((o) => o['stage'] == 'won').firstOrNull;
}

bool _isCallDone(Object? json, MissionContext _) => tutorialRecords(json).any(
  (m) =>
      tutorialRecords(m['changes']).any((c) => c['field'] == 'activity_done'),
);

/// Past the first stage; a lost chance has to be opened again.
bool _isQualified(Object? json, MissionContext _) =>
    json is Map && !const {'lead', 'lost'}.contains(json['stage']);

/// A quotation for the 20 conveyors that belongs to the chance and is still worth something.
bool _isQuotation(Object? q, MissionContext ctx) =>
    q is Map &&
    q['opportunity_id'] == ctx.values['chanceId'] &&
    !const {'rejected', 'superseded'}.contains(q['status']) &&
    tutorialRecords(q['lines']).any(
      (l) =>
          l['product_id'] == ctx.values['cartId'] &&
          _number(l['quantity']) == 20,
    );

bool _isWon(Object? json, MissionContext _) =>
    json is Map && json['stage'] == 'won';

/// Chapter 41: a possible sale, from the first idea to an accepted quotation.
final chancesMission = Mission(
  id: 'chances',
  steps: [
    MissionStep(
      id: 'needs',
      route: '/customers',
      probe: Probe(
        '/api/v1/customers',
        query: const {'q': 'Brightwheel', 'limit': 20},
        expand: (_, _) => const [
          '/api/v1/customers?q=Brightwheel&limit=20',
          '/api/v1/products?code=$tutorialConveyorCode',
        ],
        done: (json, _) =>
            json is List &&
            json.length == 2 &&
            _customer(json) != null &&
            _cart(json) != null,
        capture: (json, _) => {
          'chanceCustomerId': '${_customer(json! as List)!['id']}',
          'cartId': '${_cart(json as List)!['id']}',
        },
      ),
      recheckOn: const [
        OnApi('POST', '/customers'),
        OnApi('PUT', '/customers/[^/]+'),
      ],
    ),
    const MissionStep(
      id: 'open',
      route: '/opportunities',
      targets: ['opportunities-view'],
      // Only the board asks for the closed stages too.
      completion: OnApi('GET', '/opportunities', query: {'stage': 'won'}),
    ),
    MissionStep(
      id: 'add',
      hasHint: true,
      route: '/opportunities',
      targets: const ['opportunity-save'],
      completion: const OnApi('POST', '/opportunities', predicate: _isChance),
      capture: (json) => json is Map ? {'chanceId': '${json['id']}'} : const {},
      probe: Probe(
        '/api/v1/opportunities',
        query: const {'customer_id': '{chanceCustomerId}', 'limit': 100},
        done: (json, ctx) => _ourChance(json, ctx) != null,
        capture: (json, ctx) => {'chanceId': '${_ourChance(json, ctx)!['id']}'},
      ),
      // A wrong value can be corrected on the opportunity.
      recheckOn: const [OnApi('PUT', '/opportunities/[^/]+')],
    ),
    MissionStep(
      id: 'call',
      hasHint: true,
      route: _chance,
      targets: const ['opportunity-activities'],
      completion: const OnApi('POST', '$_thread/activities'),
      probe: Probe(
        '/api/v1$_thread/activities',
        expand: (_, ctx) => [
          ctx.resolve('/api/v1$_thread/activities')!,
          ctx.resolve('/api/v1$_thread/thread')!,
        ],
        done: (json, ctx) =>
            json is List &&
            json.length == 2 &&
            (tutorialRecords(json.first).isNotEmpty ||
                _isCallDone(json.last, ctx)),
      ),
    ),
    const MissionStep(
      id: 'called',
      hasHint: true,
      route: _chance,
      targets: ['opportunity-activities'],
      // The answer of the button is empty; the history is read right after it.
      completion: OnApi('GET', '$_thread/thread', predicate: _isCallDone),
      probe: Probe('/api/v1$_thread/thread', done: _isCallDone),
    ),
    const MissionStep(
      id: 'qualify',
      hasHint: true,
      route: '/opportunities',
      targets: ['opportunities-view'],
      completion: OnApi('POST', '$_chance/stage', predicate: _isQualified),
      probe: Probe('/api/v1$_chance', done: _isQualified),
    ),
    MissionStep(
      id: 'quote',
      hasHint: true,
      route:
          '/quotations/new?customer={chanceCustomerId}&opportunity={chanceId}',
      targets: const ['quotation-save', 'opportunity-quote'],
      completion: const OnApi('POST', '/quotations', predicate: _isQuotation),
      capture: (json) =>
          json is Map ? {'chanceQuotationId': '${json['id']}'} : const {},
      probe: Probe(
        '/api/v1/quotations',
        query: const {'opportunity_id': '{chanceId}', 'limit': 5},
        expand: (json, _) => [
          for (final q in tutorialRecords(json))
            '/api/v1/quotations/${q['id']}',
        ],
        done: (json, ctx) =>
            tutorialRecords(json).any((q) => _isQuotation(q, ctx)),
        capture: (json, ctx) => {
          'chanceQuotationId':
              '${tutorialRecords(json).firstWhere((q) => _isQuotation(q, ctx))['id']}',
        },
      ),
      // A wrong quantity is corrected in the draft.
      recheckOn: const [OnApi('PUT', '/quotations/[^/]+')],
    ),
    const MissionStep(
      id: 'proposal',
      hasHint: true,
      route: '/opportunities',
      targets: ['opportunities-view'],
    ),
    MissionStep(
      id: 'lost',
      hasHint: true,
      route: '/opportunities',
      targets: const ['opportunities-view'],
      completion: OnApi(
        'POST',
        '/opportunities/[^/]+/stage',
        predicate: (json, ctx) =>
            json is Map &&
            json['stage'] == 'lost' &&
            json['id'] != ctx.values['chanceId'],
      ),
      probe: Probe(
        '/api/v1/opportunities',
        query: const {'stage': 'lost', 'limit': 20},
        done: (json, ctx) =>
            tutorialRecords(json).any((o) => o['id'] != ctx.values['chanceId']),
      ),
    ),
    const MissionStep(
      id: 'accept',
      hasHint: true,
      route: _quotation,
      targets: ['quotation-accept', 'quotation-send'],
      completion: OnApi('POST', '$_quotation/accept'),
      probe: Probe('/api/v1$_chance', done: _isWon),
      // A new revision, an order at once, or the button Won on the opportunity.
      recheckOn: [
        OnApi('POST', '/quotations/[^/]+/(accept|convert)'),
        OnApi('POST', '$_chance/stage'),
      ],
    ),
    const MissionStep(
      id: 'done',
      hasHint: true,
      route: '/opportunities',
      targets: ['opportunities-view'],
    ),
  ],
);

Map? _customer(List json) => tutorialRecords(json.first)
    .where(
      (c) =>
          '${c['name']}'.toLowerCase().contains('brightwheel') &&
          c['active'] != false,
    )
    .firstOrNull;

Map? _cart(List json) =>
    tutorialRecords(json.last)
        .where((p) => p['code'] == tutorialConveyorCode)
        .firstOrNull;
