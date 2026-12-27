import 'model.dart';

/// The entries of a list field [name] of an answer.
List<Map> _list(Object? json, String name) => json is Map && json[name] is List
    ? (json[name] as List).whereType<Map>().toList()
    : const [];

/// Whether the VAT return [json] is for exactly one month or quarter, with the sale to Brightwheel
/// (grid 45). The purchases and the credit note may be in another one: the texts say what to do.
bool _hasSale(Object? json) =>
    _list(json, 'grids').any((g) => g['grid'] == '45') &&
    !_list(json, 'problems').any((p) => p['code'] == 'period');

/// Chapter 30: the invoices and the credit note of the story in the Belgian VAT return, and the
/// yearly client listing.
final vatMission = Mission(
  id: 'vat',
  steps: [
    // Only a company in Belgium has this report, and it is empty without posted invoices. Those
    // may be from last year.
    MissionStep(
      id: 'needs',
      probe: Probe(
        '/api/v1/accounting/fiscal-years',
        expand: (json, _) => [
          if (json is List)
            for (final y in json.whereType<Map>())
              '/api/v1/accounting/reports/belgian-vat-return'
                  '?fiscal_year_id=${y['id']}',
        ],
        done: (json, _) =>
            json is List && json.any((r) => _list(r, 'grids').isNotEmpty),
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
        predicate: (json, _) => _hasSale(json),
      ),
    ),
    const MissionStep(id: 'sales', hasHint: true),
    MissionStep(
      id: 'behind',
      hasHint: true,
      completion: OnApi(
        'GET',
        '/accounting/reports/belgian-vat-return/lines',
        query: const {'grid': '59'},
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
        // It opens on last year, which may have other customers.
        predicate: (json, _) => _list(
          json,
          'lines',
        ).any((x) => '${x['name']}'.toLowerCase().contains('brightwheel')),
      ),
    ),
    // Without a highlight, so that the listing stays readable.
    const MissionStep(id: 'listing', hasHint: true),
    const MissionStep(id: 'done'),
  ],
);
