import 'model.dart';
import 'simulated_orders.dart';

Map? _document(Object? json) =>
    json is Map && json['document'] is Map ? json['document'] as Map : null;

/// Whether document [d] is for the customer of the story: a company can have other customers too.
bool _forBrightwheel(Map? d) =>
    '${d?['customer_name']}'.toLowerCase().contains('brightwheel');

/// Asks for the newest credit note of the story, also when it replaces a draft that was discarded.
Probe _creditNote(bool Function(Map note) done) => Probe(
  '/api/v1/customer-invoices',
  query: const {'kind': 'credit_note', 'limit': 50},
  done: (json, _) {
    final note = tutorialRecords(json).where(_forBrightwheel).firstOrNull;
    return note != null && done(note);
  },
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
          return d?['kind'] == 'invoice' &&
              d?['status'] == 'posted' &&
              _forBrightwheel(d);
        },
      ),
      probe: _creditNote((_) => true),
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
      completion: OnApi(
        'POST',
        '/customer-invoices/credits',
        predicate: (json, _) => _forBrightwheel(_document(json)),
      ),
      probe: _creditNote((_) => true),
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
        predicate: (json, _) {
          final d = _document(json);
          return d?['kind'] == 'credit_note' && _forBrightwheel(d);
        },
      ),
      probe: _creditNote((note) => note['status'] == 'posted'),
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
