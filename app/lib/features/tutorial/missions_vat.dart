import 'model.dart';

/// The entries of a list field [name] of an answer.
List<Map> _list(Object? json, String name) => json is Map && json[name] is List
    ? (json[name] as List).whereType<Map>().toList()
    : const [];

/// Whether the VAT return [json] has amounts, for exactly one month or quarter.
bool _isReturn(Object? json) =>
    _list(json, 'grids').isNotEmpty &&
    !_list(json, 'problems').any((p) => p['code'] == 'period');

/// Chapter 30: the invoices and the credit note of the story in the Belgian VAT return, and the
/// yearly client listing.
final vatMission = Mission(
  id: 'vat',
  steps: [
    // Only a company in Belgium has this report, and it is empty without posted invoices.
    MissionStep(
      id: 'needs',
      probe: Probe(
        '/api/v1/accounting/reports/belgian-vat-return',
        done: (json, _) => _list(json, 'grids').isNotEmpty,
      ),
    ),
    const MissionStep(
      id: 'open',
      hasHint: true,
      route: '/accounting',
      targets: ['acc-report-belgian_vat_return', 'accounting-segment-reports'],
      completion: OnApi('GET', '/accounting/reports/belgian-vat-return'),
    ),
    MissionStep(
      id: 'month',
      hasHint: true,
      completion: OnApi(
        'GET',
        '/accounting/reports/belgian-vat-return',
        predicate: (json, _) => _isReturn(json),
      ),
    ),
    const MissionStep(id: 'sales', hasHint: true),
    MissionStep(
      id: 'behind',
      hasHint: true,
      completion: OnApi(
        'GET',
        '/accounting/reports/belgian-vat-return/lines',
        predicate: (json, _) => _list(json, 'lines').isNotEmpty,
      ),
    ),
    const MissionStep(id: 'result', hasHint: true),
    MissionStep(
      id: 'clients',
      hasHint: true,
      route: '/accounting',
      targets: const [
        'acc-report-belgian_client_listing',
        'accounting-segment-reports',
      ],
      completion: OnApi(
        'GET',
        '/accounting/belgian-client-listing',
        predicate: (json, _) => _list(json, 'lines').isNotEmpty,
      ),
    ),
    // Without a highlight, so that the listing stays readable.
    const MissionStep(id: 'listing', hasHint: true),
    const MissionStep(id: 'done'),
  ],
);
