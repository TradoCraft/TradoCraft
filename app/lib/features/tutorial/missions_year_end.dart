import 'package:decimal/decimal.dart';

import 'model.dart';

const _years = '/accounting/fiscal-years';

/// Whether [preview] of closing a year is of the year in which the story sold something.
bool _hasSales(Object? preview) =>
    preview is Map &&
    (Decimal.tryParse('${preview['income']}') ?? Decimal.zero) > Decimal.zero;

/// Whether the year of [preview] has a year after it.
bool _hasNextYear(Object? preview) =>
    preview is Map &&
    preview['warnings'] is List &&
    !(preview['warnings'] as List).any(
      (w) => w is Map && w['code'] == 'no_next_year',
    );

/// Looks at what closing each open year would do; done when [test] is true for one of them.
Probe _anyYear(bool Function(Object? preview) test) => Probe(
  '/api/v1$_years',
  expand: (json, _) => [
    if (json is List)
      for (final y in json.whereType<Map>())
        if (y['closed_at'] == null) '/api/v1$_years/${y['id']}/close-preview',
  ],
  done: (json, _) => json is List && json.any(test),
);

bool _isOfficial(Object? json, MissionContext _) =>
    json is Map && json['mode'] == 'book_of_record';

/// Chapter 31: what closing the fiscal year of the story does. The year can only be closed after its
/// last day, so the story ends at the preview.
final yearEndMission = Mission(
  id: 'yearEnd',
  steps: [
    MissionStep(id: 'needs', probe: _anyYear(_hasSales)),
    const MissionStep(
      id: 'open',
      hasHint: true,
      route: '/accounting',
      targets: ['accounting-segment-years'],
      completion: OnApi('GET', _years),
    ),
    MissionStep(
      id: 'next',
      hasHint: true,
      route: '/accounting',
      targets: const ['acc-year-create', 'accounting-segment-years'],
      // A new year may also be an earlier one, and its answer does not tell. So the new year itself
      // finishes nothing: it makes the probe look at the year of the sales again.
      completion: OnApi('POST', _years, predicate: (_, _) => false),
      recheckOn: const [OnApi('POST', _years)],
      probe: _anyYear((p) => _hasSales(p) && _hasNextYear(p)),
    ),
    const MissionStep(
      id: 'official',
      hasHint: true,
      route: '/accounting',
      targets: ['acc-book-of-record', 'accounting-segment-years'],
      completion: OnApi('PUT', '/accounting/settings', predicate: _isOfficial),
      probe: Probe('/api/v1/accounting/settings', done: _isOfficial),
    ),
    MissionStep(
      id: 'close',
      hasHint: true,
      route: '/accounting',
      // The year has to be opened first; a highlight of the tab would only dim the years.
      targets: const ['acc-year-close'],
      completion: OnApi(
        'GET',
        '$_years/[^/]+/close-preview',
        // The new year can be opened too, and is empty.
        predicate: (json, _) => _hasSales(json),
      ),
    ),
    const MissionStep(id: 'result', hasHint: true),
    const MissionStep(id: 'done'),
  ],
);
