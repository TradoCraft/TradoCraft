import 'model.dart';

/// The number the story gives the invoice of the machine of chapter 24.
const tutorialMachineInvoice = 'TUT-INV-003';

Iterable<Map> _maps(Object? json) {
  final items = json is Map ? json['items'] : json;
  return items is List ? items.whereType<Map>() : const [];
}

bool _isMachineInvoice(Object? json) =>
    json is Map && json['invoice_number'] == tutorialMachineInvoice;

Map<String, String> _ids(Iterable<Map> found, String name) => {
  for (final x in found.take(1)) name: '${x['id']}',
};

/// Chapter 24: a machine that is bought, becomes a fixed asset, and costs a part of its price each
/// month.
final assetsMission = Mission(
  id: 'assets',
  steps: [
    MissionStep(
      id: 'needs',
      probe: Probe(
        '/api/v1/accounting/settings',
        done: (json, _) => json is Map && json['automatic_posting'] == true,
      ),
    ),
    MissionStep(
      id: 'category',
      hasHint: true,
      route: '/accounting',
      targets: const [
        'acc-asset-category-save',
        'acc-asset-category-new',
        'acc-asset-categories',
        'accounting-segment-assets',
      ],
      completion: const OnApi('POST', '/accounting/asset-categories'),
      probe: Probe(
        '/api/v1/accounting/asset-categories',
        done: (json, _) => _maps(json).any((c) => c['active'] != false),
      ),
    ),
    MissionStep(
      id: 'invoice',
      hasHint: true,
      route: '/finance',
      targets: const ['inv-form-save', 'finance-segment-invoices'],
      completion: OnApi(
        'POST',
        '/supplier-invoices',
        predicate: (json, _) => _isMachineInvoice(json),
      ),
      capture: (json) => _ids([if (json is Map) json], 'machineInvoiceId'),
      probe: Probe(
        '/api/v1/supplier-invoices',
        query: const {'q': tutorialMachineInvoice},
        done: (json, _) => _maps(json).any(_isMachineInvoice),
        capture: (json, _) =>
            _ids(_maps(json).where(_isMachineInvoice), 'machineInvoiceId'),
      ),
    ),
    MissionStep(
      id: 'approve',
      hasHint: true,
      route: '/supplier-invoices/{machineInvoiceId}',
      targets: const ['inv-approve'],
      completion: const OnApi(
        'POST',
        '/supplier-invoices/{machineInvoiceId}/approve',
      ),
      probe: Probe(
        '/api/v1/supplier-invoices/{machineInvoiceId}',
        done: (json, _) => json is Map && json['status'] == 'approved',
      ),
    ),
    MissionStep(
      id: 'create',
      hasHint: true,
      route: '/supplier-invoices/{machineInvoiceId}',
      targets: const ['inv-asset-create', 'inv-line-asset'],
      completion: const OnApi(
        'POST',
        '/supplier-invoices/{machineInvoiceId}/lines/[^/]+/assets',
      ),
      capture: (json) => _ids(_maps(json), 'assetId'),
      probe: Probe(
        '/api/v1/accounting/assets',
        query: const {
          'source_type': 'supplier_invoice',
          'source_id': '{machineInvoiceId}',
        },
        done: (json, _) => _maps(json).isNotEmpty,
        capture: (json, _) => _ids(_maps(json), 'assetId'),
      ),
    ),
    MissionStep(
      id: 'activate',
      route: '/accounting/assets/{assetId}',
      targets: const ['acc-asset-ask-yes', 'acc-asset-activate'],
      completion: const OnApi('POST', '/accounting/assets/{assetId}/activate'),
      probe: Probe(
        '/api/v1/accounting/assets/{assetId}',
        done: (json, _) => json is Map && json['status'] != 'draft',
      ),
    ),
    const MissionStep(
      id: 'plan',
      hasHint: true,
      route: '/accounting/assets/{assetId}',
    ),
    MissionStep(
      id: 'month',
      hasHint: true,
      route: '/accounting',
      targets: const [
        'acc-depreciation-post',
        'acc-depreciation-through',
        'acc-asset-depreciation',
        'accounting-segment-assets',
      ],
      completion: OnApi(
        'POST',
        '/accounting/depreciation',
        predicate: (json, _) =>
            json is Map && (num.tryParse('${json['posted']}') ?? 0) > 0,
      ),
      probe: Probe(
        '/api/v1/accounting/assets/{assetId}',
        done: (json, _) => json is Map && _maps(json['posted']).isNotEmpty,
      ),
    ),
    MissionStep(
      id: 'profit',
      route: '/accounting',
      targets: const ['acc-report-profit_loss', 'accounting-segment-reports'],
      completion: OnApi(
        'GET',
        '/accounting/reports/statement',
        predicate: (json, _) => json is Map && json['kind'] == 'profit_loss',
      ),
    ),
    const MissionStep(id: 'read', hasHint: true),
    const MissionStep(id: 'done'),
  ],
);
