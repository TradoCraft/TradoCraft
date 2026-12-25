import 'model.dart';
import 'simulated_orders.dart';

/// Chapter 20: two orders picked in one walk, one of them short, then packed and shipped (ADR 0144).

/// Whether pick list [json] is the wave of the demo orders: both delivery notes are on it.
bool _isWave(Object? json, MissionContext ctx) {
  if (json is! Map || json['status'] == 'cancelled') return false;
  final notes = {
    for (final l in tutorialRecords(json['lines'])) l['delivery_note_id'],
  };
  return notes.containsAll([
    ctx.values['pickNote1Id'],
    ctx.values['pickNote2Id'],
  ]);
}

/// How many picks of list [json] were really done; those released by closing it do not count.
int _done(Object? json) => json is! Map
    ? 0
    : tutorialRecords(json['lines'])
          .where((l) => const {'picked', 'short'}.contains(l['status']))
          .length;

bool _picked(Object? json, int count) => _done(json) >= count;

bool _allPicked(Object? json) =>
    json is Map &&
    _done(json) > 0 &&
    _done(json) == tutorialRecords(json['lines']).length;

/// A step on the pick list that is finished by confirming a pick.
MissionStep _pickStep(
  String id, {
  required List<String> targets,
  required bool Function(Object? json) done,
}) => MissionStep(
  id: id,
  hasHint: true,
  route: '/delivery/pick-lists/{pickListId}',
  targets: targets,
  completion: OnApi(
    'POST',
    '/pick-lists/{pickListId}/lines/[^/]+/confirm',
    predicate: (json, _) => done(json),
  ),
  probe: Probe(
    '/api/v1/pick-lists/{pickListId}',
    done: (json, _) => done(json),
  ),
  // Somebody else may have picked meanwhile: opening the list again shows it.
  recheckOn: const [OnApi('GET', '/pick-lists/{pickListId}')],
);

bool _shipped(Object? json) => json is Map && json['status'] == 'shipped';

bool _weighed(Object? json) =>
    json is Map &&
    tutorialRecords(json['packages']).any((p) => p['weight_kg'] != null);

/// Ships the delivery note captured as [note].
MissionStep _shipStep(String id, String note, List<String> targets) =>
    MissionStep(
      id: id,
      hasHint: true,
      route: '/delivery/{$note}/pack',
      targets: targets,
      completion: OnApi('POST', '/deliveries/{$note}/ship'),
      probe: Probe(
        '/api/v1/deliveries/{$note}',
        done: (json, _) => _shipped(json),
      ),
    );

const _firstShipped = [OnApi('POST', '/deliveries/{pickNote1Id}/ship')];

final pickingMission = Mission(
  id: 'picking',
  steps: [
    MissionStep(
      id: 'orders',
      hasHint: true,
      completion: const ActionCompletion(prepareTutorialPicking),
      probe: Probe(
        '/api/v1/orders',
        query: const {'q': 'TUT-PICK', 'limit': 50},
        expand: (json, _) {
          final ids = [
            for (final r in tutorialPickReferences)
              ?tutorialPickOrder(json, r)?['id'],
          ];
          return ids.length < tutorialPickReferences.length
              ? const []
              : [for (final id in ids) '/api/v1/orders/$id/deliveries'];
        },
        done: (json, _) =>
            json is List &&
            json.length == tutorialPickReferences.length &&
            json.every((notes) => tutorialPickNote(notes) != null),
        capture: (json, _) => {
          for (final (i, notes) in (json! as List).indexed) ...{
            'pickNote${i + 1}Id': '${tutorialPickNote(notes)!['id']}',
            'pickOrder${i + 1}Id': '${tutorialPickNote(notes)!['order_id']}',
          },
        },
      ),
    ),
    MissionStep(
      id: 'plan',
      hasHint: true,
      route: '/delivery/pick-lists/new',
      targets: const [
        'wave-create',
        'wave-make',
        'pick-lists-plan',
        'pick-lists',
      ],
      // The answer to making lists does not say which delivery notes are on them, so the list
      // itself is read: by the probe, or by whoever opens it.
      completion: const OnApi('GET', '/pick-lists/[^/]+', predicate: _isWave),
      capture: (json) => {'pickListId': '${(json! as Map)['id']}'},
      recheckOn: const [OnApi('POST', '/pick-lists')],
      probe: Probe(
        '/api/v1/pick-lists',
        query: const {'limit': 50},
        expand: (json, _) => [
          for (final p in tutorialRecords(json))
            if (p['warehouse_code'] == tutorialPickWarehouse &&
                p['status'] != 'cancelled')
              '/api/v1/pick-lists/${p['id']}',
        ],
        done: (json, ctx) => json is List && json.any((p) => _isWave(p, ctx)),
        capture: (json, ctx) => {
          'pickListId':
              '${((json! as List).firstWhere((p) => _isWave(p, ctx)) as Map)['id']}',
        },
      ),
    ),
    const MissionStep(
      id: 'open',
      route: '/delivery/pick-lists/{pickListId}',
      completion: OnRoute('/delivery/pick-lists/{pickListId}'),
    ),
    MissionStep(
      id: 'place',
      hasHint: true,
      route: '/delivery/pick-lists/{pickListId}',
      targets: const ['pick-scan'],
      completion: OnApi(
        'GET',
        '/inventory/scan',
        predicate: (json, _) =>
            json is Map &&
            tutorialRecords(json['matches']).any(
              (m) =>
                  m['kind'] == 'location' &&
                  '${m['label']}'.startsWith('$tutorialPickWarehouse/A-01'),
            ),
      ),
      probe: Probe(
        '/api/v1/pick-lists/{pickListId}',
        done: (json, _) => _picked(json, 1),
      ),
      // The goods can be confirmed without a scan too.
      recheckOn: const [
        OnApi('POST', '/pick-lists/{pickListId}/lines/[^/]+/confirm'),
      ],
    ),
    _pickStep(
      'goods',
      targets: const ['pick-scan'],
      done: (json) => _picked(json, 1),
    ),
    _pickStep(
      'button',
      targets: const ['pick-all'],
      done: (json) => _picked(json, 2),
    ),
    _pickStep(
      'short',
      targets: const ['pick-short-save', 'pick-less'],
      done: _allPicked,
    ),
    MissionStep(
      id: 'pack',
      hasHint: true,
      route: '/delivery/{pickNote1Id}/pack',
      targets: const ['pack-scan'],
      completion: OnApi(
        'PUT',
        '/deliveries/{pickNote1Id}/packages/[^/]+/lines/[^/]+',
        predicate: (json, _) => json is Map && json['complete'] == true,
      ),
      probe: Probe(
        '/api/v1/deliveries/{pickNote1Id}/packing',
        done: (json, _) =>
            _shipped(json) || json is Map && json['complete'] == true,
      ),
      recheckOn: _firstShipped,
    ),
    MissionStep(
      id: 'weight',
      hasHint: true,
      route: '/delivery/{pickNote1Id}/pack',
      targets: const ['package-save', 'package-edit'],
      completion: OnApi(
        'PUT',
        '/deliveries/{pickNote1Id}/packages/[^/]+',
        predicate: (json, _) => _weighed(json),
      ),
      probe: Probe(
        '/api/v1/deliveries/{pickNote1Id}/packing',
        done: (json, _) => _shipped(json) || _weighed(json),
      ),
      recheckOn: _firstShipped,
    ),
    const MissionStep(
      id: 'papers',
      route: '/delivery/{pickNote1Id}/pack',
      targets: ['packing-slips'],
    ),
    _shipStep('ship', 'pickNote1Id', const ['pack-ship-confirm', 'pack-ship']),
    _shipStep('second', 'pickNote2Id', const [
      'pack-ship-confirm',
      'pack-ship',
      'pack-scan',
    ]),
    const MissionStep(
      id: 'rest',
      hasHint: true,
      route: '/orders/{pickOrder2Id}',
    ),
    const MissionStep(id: 'done'),
  ],
);
