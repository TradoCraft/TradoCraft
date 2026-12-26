import 'model.dart';

/// The code the story gives the cost centre of chapter 25.
const tutorialWorkshopCode = 'WORK';

/// What the first budget gives the workshop; the second one gives it more.
const _firstWorkshopBudget = 500;

Iterable<Map> _maps(Object? json) {
  final items = json is Map ? json['items'] : json;
  return items is List ? items.whereType<Map>() : const [];
}

Map<String, String> _id(Object? json, String name) =>
    json is Map ? {name: '${json['id']}'} : const {};

bool _isWorkshop(Object? json) =>
    json is Map &&
    '${json['code']}'.toUpperCase() == tutorialWorkshopCode &&
    json['active'] != false;

/// Whether a budget line or purchase order is for the workshop.
bool _forWorkshop(Object? json, MissionContext ctx) =>
    json is Map &&
    _maps(json['analytics'])
        .any((a) => a['analytic_account_id'] == ctx.values['workshopId']);

bool _isDepreciation(Object? json) =>
    json is Map && json['account_code'] == '6100';

/// Whether budget line [json] gives the workshop more than the first budget did.
bool _raised(Object? json, MissionContext ctx) =>
    _forWorkshop(json, ctx) &&
    (num.tryParse('${(json as Map)['total']}') ?? 0) > _firstWorkshopBudget;

bool _boughtForWorkshop(Object? json, MissionContext ctx) =>
    _forWorkshop(json, ctx) && (json as Map)['status'] != 'cancelled';

/// Finds the first budget line that [accept] takes in the budget at `{[budget]}`.
Probe _lineProbe(
  String budget,
  bool Function(Object? json, MissionContext ctx) accept,
) => Probe(
  '/api/v1/accounting/budgets/{$budget}',
  done: (json, ctx) =>
      json is Map && _maps(json['lines']).any((l) => accept(l, ctx)),
);

MissionStep _approve(String id, String budget) => MissionStep(
  id: id,
  hasHint: true,
  route: '/accounting/budgets/{$budget}',
  targets: const ['acc-budget-ask-yes', 'acc-budget-approve'],
  completion: OnApi('POST', '/accounting/budgets/{$budget}/approve'),
  probe: Probe(
    '/api/v1/accounting/budgets/{$budget}',
    done: (json, _) =>
        json is Map &&
        json['budget'] is Map &&
        (json['budget'] as Map)['status'] == 'approved',
  ),
);

/// Chapter 25: a budget for the year, an order that goes over it, and a second budget.
final budgetsMission = Mission(
  id: 'budgets',
  steps: [
    MissionStep(
      id: 'needs',
      probe: Probe(
        '/api/v1/accounting/settings',
        done: (json, _) => json is Map && json['automatic_posting'] == true,
      ),
    ),
    MissionStep(
      id: 'centre',
      hasHint: true,
      route: '/accounting',
      targets: const [
        'acc-analytic-save',
        'acc-analytic-create',
        'accounting-segment-analytic',
      ],
      completion: OnApi(
        'POST',
        '/accounting/analytic-accounts',
        predicate: (json, _) => _isWorkshop(json),
      ),
      capture: (json) => _id(json, 'workshopId'),
      probe: Probe(
        '/api/v1/accounting/analytic-accounts',
        done: (json, _) => _maps(json).any(_isWorkshop),
        capture: (json, _) =>
            _id(_maps(json).where(_isWorkshop).firstOrNull, 'workshopId'),
      ),
    ),
    MissionStep(
      id: 'budget',
      hasHint: true,
      route: '/accounting',
      targets: const [
        'acc-budget-save',
        'acc-budget-create',
        'accounting-segment-budgets',
      ],
      completion: const OnApi('POST', '/accounting/budgets'),
      capture: (json) => _id(json is Map ? json['budget'] : null, 'budgetId'),
      probe: Probe(
        '/api/v1/accounting/budgets',
        done: (json, _) => _maps(json).isNotEmpty,
        capture: (json, _) => _id(_maps(json).firstOrNull, 'budgetId'),
      ),
    ),
    MissionStep(
      id: 'year',
      hasHint: true,
      route: '/accounting/budgets/{budgetId}',
      targets: const ['acc-budget-line-save', 'acc-budget-add-line'],
      completion: OnApi(
        'POST',
        '/accounting/budgets/{budgetId}/lines',
        predicate: (json, _) => _isDepreciation(json),
      ),
      probe: _lineProbe('budgetId', (json, _) => _isDepreciation(json)),
    ),
    MissionStep(
      id: 'workshop',
      route: '/accounting/budgets/{budgetId}',
      targets: const ['acc-budget-line-save', 'acc-budget-add-line'],
      completion: const OnApi(
        'POST',
        '/accounting/budgets/{budgetId}/lines',
        predicate: _forWorkshop,
      ),
      probe: _lineProbe('budgetId', _forWorkshop),
    ),
    _approve('approve', 'budgetId'),
    const MissionStep(
      id: 'compare',
      route: '/accounting',
      targets: ['acc-report-budget', 'accounting-segment-reports'],
      completion: OnApi('GET', '/accounting/budget-report'),
    ),
    const MissionStep(id: 'read', hasHint: true),
    MissionStep(
      id: 'order',
      hasHint: true,
      route: '/purchasing',
      targets: const ['po-form-save', 'po-create'],
      completion: const OnApi(
        'POST',
        '/purchase-orders',
        predicate: _boughtForWorkshop,
      ),
      capture: (json) => _id(json, 'workshopPoId'),
      probe: Probe(
        '/api/v1/purchase-orders',
        // A list does not give the cost centres; the newest orders are looked at in full.
        expand: (json, _) => [
          for (final o in _maps(json).take(20))
            '/api/v1/purchase-orders/${o['id']}',
        ],
        done: (json, ctx) => _maps(json).any((o) => _boughtForWorkshop(o, ctx)),
        capture: (json, ctx) => _id(
          _maps(json).where((o) => _boughtForWorkshop(o, ctx)).firstOrNull,
          'workshopPoId',
        ),
      ),
    ),
    const MissionStep(
      id: 'warning',
      hasHint: true,
      route: '/purchase-orders/{workshopPoId}',
    ),
    MissionStep(
      id: 'copy',
      hasHint: true,
      route: '/accounting/budgets/{budgetId}',
      targets: const ['acc-budget-save', 'acc-budget-copy'],
      completion: const OnApi('POST', '/accounting/budgets'),
      capture: (json) => _id(json is Map ? json['budget'] : null, 'budget2Id'),
      probe: Probe(
        '/api/v1/accounting/budgets',
        done: (json, ctx) =>
            _maps(json).any((b) => b['id'] != ctx.values['budgetId']),
        capture: (json, ctx) => _id(
          _maps(json)
              .where((b) => b['id'] != ctx.values['budgetId'])
              .firstOrNull,
          'budget2Id',
        ),
      ),
    ),
    MissionStep(
      id: 'raise',
      hasHint: true,
      route: '/accounting/budgets/{budget2Id}',
      targets: const [
        'acc-budget-per-year',
        'acc-budget-line-save',
        'acc-budget-line-$tutorialWorkshopCode',
      ],
      completion: const OnApi(
        'PUT',
        '/accounting/budgets/{budget2Id}/lines/[^/]+',
        predicate: _raised,
      ),
      probe: _lineProbe('budget2Id', _raised),
    ),
    _approve('again', 'budget2Id'),
    MissionStep(
      id: 'buy',
      route: '/purchase-orders/{workshopPoId}',
      targets: const ['po-approve'],
      completion: const OnApi(
        'POST',
        '/purchase-orders/{workshopPoId}/approve',
      ),
      probe: Probe(
        '/api/v1/purchase-orders/{workshopPoId}',
        done: (json, _) => json is Map && json['status'] != 'draft',
      ),
    ),
    const MissionStep(id: 'done'),
  ],
);
