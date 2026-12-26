import 'model.dart';
import 'simulated_orders.dart';

Map? _document(Object? json) =>
    json is Map && json['document'] is Map ? json['document'] as Map : null;

Map<String, String> _creditId(Map? note) =>
    note == null ? const {} : {'creditNoteId': '${note['id']}'};

Map? _creditNote(Object? json) => tutorialRecords(json).firstOrNull;

/// The credit note of an earlier attempt; the newest comes first.
Probe _noteExists() => Probe(
  '/api/v1/customer-invoices',
  query: const {'kind': 'credit_note', 'limit': 50},
  done: (json, _) => _creditNote(json) != null,
  capture: (json, _) => _creditId(_creditNote(json)),
);

/// Chapter 29: a paid invoice is corrected with a credit note, and the customer has money to come.
final creditMission = Mission(
  id: 'credit',
  steps: [
    MissionStep(
      id: 'open',
      hasHint: true,
      route: '/finance',
      targets: const ['finance-segment-customer-invoices'],
      completion: OnApi(
        'GET',
        '/customer-invoices/[^/]+',
        predicate: (json, _) {
          final d = _document(json);
          return d?['kind'] == 'invoice' && d?['status'] == 'posted';
        },
      ),
      probe: _noteExists(),
    ),
    MissionStep(
      id: 'draft',
      hasHint: true,
      route: '/finance',
      targets: const [
        'billing-save-draft',
        'billing-credit',
        'finance-segment-customer-invoices',
      ],
      completion: const OnApi('POST', '/customer-invoices/credits'),
      capture: (json) => _creditId(_document(json)),
      probe: _noteExists(),
    ),
    MissionStep(
      id: 'post',
      hasHint: true,
      route: '/finance',
      targets: const ['billing-post', 'finance-segment-customer-invoices'],
      // Any credit note: a draft with a mistake can be discarded and made again.
      completion: OnApi(
        'POST',
        '/customer-invoices/[^/]+/post',
        predicate: (json, _) => _document(json)?['kind'] == 'credit_note',
      ),
      capture: (json) => _creditId(_document(json)),
      probe: Probe(
        '/api/v1/customer-invoices/{creditNoteId}',
        done: (json, _) => _document(json)?['status'] == 'posted',
      ),
    ),
    MissionStep(
      id: 'owed',
      hasHint: true,
      route: '/accounting',
      targets: const ['acc-aged-customers', 'accounting-segment-aged'],
      completion: OnApi(
        'GET',
        '/accounting/aged-balances',
        predicate: (json, _) =>
            json is Map &&
            json['partners'] is List &&
            (json['partners'] as List).whereType<Map>().any(
              (p) => p['partner_type'] == 'customer',
            ),
      ),
    ),
    // Without a highlight, so that the list stays readable.
    const MissionStep(id: 'settle', hasHint: true),
    const MissionStep(id: 'done'),
  ],
);
