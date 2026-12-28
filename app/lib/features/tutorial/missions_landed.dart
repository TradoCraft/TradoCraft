import 'model.dart';

/// The number the story gives the transport invoice of chapter 32.
const tutorialTransportInvoice = 'TUT-INV-004';

const _invoice = '/supplier-invoices/{transportInvoiceId}';

/// The motor of chapter 1, which came in with the deliveries.
const _motor = 'MOT-3P-055';

Iterable<Map> _maps(Object? json) {
  final items = json is Map ? json['items'] : json;
  return items is List ? items.whereType<Map>() : const [];
}

bool _isTransportInvoice(Object? json) =>
    json is Map && json['invoice_number'] == tutorialTransportInvoice;

Map<String, String> _id(Iterable<Map> found) => {
  for (final x in found.take(1)) 'transportInvoiceId': '${x['id']}',
};

/// The story counts in euros per piece, so only a cost that is spread by quantity finishes a step.
bool _byQuantity(Object? json) => json is Map && json['basis'] == 'quantity';

/// Whether the transport is spread over receipts as in the story, and not taken back.
final _isSpread = Probe(
  '/api/v1$_invoice/landed-costs',
  done: (json, _) =>
      _maps(json).any((c) => _byQuantity(c) && c['cancelled_at'] == null),
);

/// Chapter 32: the bill for the transport of the goods of chapter 6 becomes a part of what those
/// goods cost, and the stock value shows it.
final landedMission = Mission(
  id: 'landed',
  steps: [
    MissionStep(
      id: 'needs',
      probe: Probe(
        '/api/v1/landed-costs/receipt-lines',
        done: (json, _) => _maps(json).isNotEmpty,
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
        predicate: (json, _) => _isTransportInvoice(json),
      ),
      capture: (json) => _id([if (json is Map) json]),
      probe: Probe(
        '/api/v1/supplier-invoices',
        query: const {'q': tutorialTransportInvoice},
        done: (json, _) => _maps(json).any(_isTransportInvoice),
        capture: (json, _) => _id(_maps(json).where(_isTransportInvoice)),
      ),
    ),
    MissionStep(
      id: 'approve',
      route: _invoice,
      targets: const ['inv-approve'],
      completion: const OnApi('POST', '$_invoice/approve'),
      probe: Probe(
        '/api/v1$_invoice',
        done: (json, _) => json is Map && json['status'] == 'approved',
      ),
    ),
    // No target in the dialog: a highlight of its button would dim the deliveries to tick.
    MissionStep(
      id: 'choose',
      hasHint: true,
      route: _invoice,
      targets: const ['inv-line-spread'],
      completion: OnApi(
        'POST',
        '$_invoice/lines/[^/]+/landed-cost/preview',
        predicate: (json, _) => _byQuantity(json),
      ),
      probe: _isSpread,
    ),
    MissionStep(
      id: 'book',
      hasHint: true,
      route: _invoice,
      // The basis can still be changed after the preview.
      completion: OnApi(
        'POST',
        '$_invoice/lines/[^/]+/landed-cost',
        predicate: (json, _) => _byQuantity(json),
      ),
      probe: _isSpread,
    ),
    const MissionStep(id: 'result', hasHint: true, route: _invoice),
    MissionStep(
      id: 'value',
      hasHint: true,
      route: '/stock',
      targets: const ['stock-value'],
      completion: const OnApi('GET', '/inventory/valuation'),
      capture: (json) => {
        for (final line in json is Map ? _maps(json['lines']) : const <Map>[])
          if (line['product_code'] == _motor)
            'motorId': '${line['product_id']}',
      },
    ),
    const MissionStep(
      id: 'motor',
      hasHint: true,
      route: '/stock/value',
      completion: OnApi('GET', '/inventory/products/{motorId}/cost'),
    ),
    const MissionStep(id: 'why', route: '/stock/products/{motorId}'),
    const MissionStep(id: 'done'),
  ],
);
