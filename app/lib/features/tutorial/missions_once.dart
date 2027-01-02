import 'missions_urgent.dart';
import 'model.dart';
import 'simulated_mail.dart';
import 'simulated_orders.dart';

const _entries = '/kb/entries';

/// The word that every title or text of the story has, and every mail about it: on that word the
/// helpdesk finds the article.
const _conveyor = {
  'en': 'conveyor',
  'nl': 'transportband',
  'fr': 'convoyeur',
  'de': 'förderband',
  'es': 'cinta',
};

/// The language of the second text, and of the next customer, for a learner who reads [own].
String _second(String own) => own == 'en' ? 'nl' : 'en';

/// The company writes in both languages of the story: an article has a tab for each of them.
bool _hasTabs(Object? me, MissionContext ctx) {
  final company = me is Map ? me['company'] : null;
  final list = company is Map ? company['languages'] : null;
  // A server from before ADR 0101 sends no list and has them all.
  if (list is! List || list.isEmpty) return company is Map;
  return list.contains(ctx.languageCode) &&
      list.contains(_second(ctx.languageCode));
}

/// The languages in which [entry] tells customers what to do with a conveyor that stands still.
List<String> _languages(Object? entry) {
  if (entry is! Map ||
      entry['status'] == 'archived' ||
      // Customers get this text, so it is not only for the staff.
      entry['visibility'] == 'internal') {
    return const [];
  }
  return [
    for (final t in tutorialRecords({'items': entry['texts']}))
      if (_conveyor[t['language']] case final word?
          when '${t['title']} ${t['body']}'.toLowerCase().contains(word) &&
              '${t['body'] ?? ''}'.trim().isNotEmpty)
        '${t['language']}',
  ];
}

bool _written(Object? json, MissionContext _) => _languages(json).isNotEmpty;

bool _translated(Object? json, MissionContext _) => _languages(json).length > 1;

bool _published(Object? json, MissionContext ctx) =>
    _translated(json, ctx) && (json as Map)['status'] == 'published';

Map<String, String> _entryId(Object? json) => _languages(json).isNotEmpty
    ? {'onceEntryId': '${(json as Map)['id']}'}
    : const {};

/// An article about the conveyor that passes [test]. The list shows one title of each article, so
/// those about a conveyor are read in full.
Probe _entryProbe(bool Function(Object? json, MissionContext ctx) test) =>
    Probe(
      '/api/v1$_entries',
      query: const {'limit': 200},
      expand: (json, _) => [
        for (final e in tutorialRecords(json))
          if (_conveyor.values.any(
            '${e['title']} ${e['snippet']}'.toLowerCase().contains,
          ))
            '/api/v1$_entries/${e['id']}',
      ],
      done: (json, ctx) => tutorialRecords(json).any((e) => test(e, ctx)),
      capture: (json, ctx) => _entryId(
        tutorialRecords(json).where((e) => test(e, ctx)).firstOrNull,
      ),
    );

/// Any change of an article may finish a step, such as choosing other customers afterwards.
const _onEntry = [
  OnApi('POST', _entries),
  OnApi('PUT', '$_entries/[^/]+'),
  OnApi('POST', '$_entries/[^/]+/(publish|unpublish|archive)'),
];

MissionStep _entryStep(
  String id, {
  required String route,
  required List<String> targets,
  required bool Function(Object? json, MissionContext ctx) test,
  required Completion completion,
  bool dimmed = false,
}) => MissionStep(
  id: id,
  hasHint: true,
  route: route,
  targets: targets,
  dimmed: dimmed,
  completion: completion,
  probe: _entryProbe(test),
  recheckOn: _onEntry,
  capture: _entryId,
);

/// The ticket of the next customer, still open.
Map? _nextTicket(Object? json) => tutorialRecords(json)
    .where(
      (t) =>
          t['status'] != 'closed' &&
          tutorialMailLanguages.any((lang) {
            final m = tutorialNextMail(lang);
            return t['contact_email'] == m.address && t['subject'] == m.subject;
          }),
    )
    .firstOrNull;

Future<Map<String, String>?> _nextCustomer(ActionHost host) async {
  final id = host.context.values['onceEntryId'];
  final entry = id == null
      ? null
      : (await host.dio.get<Object?>('/api/v1$_entries/$id')).data;
  // Without the article there is nothing to suggest.
  if (!_published(entry, host.context)) {
    throw TutorialProblem((l) => l.tutOnceNoArticle);
  }
  // Another language than the one of the learner, who wrote to Maya in it.
  final written = _languages(entry);
  final wanted = _second(host.languageCode);
  final lang = written.contains(wanted)
      ? wanted
      : written.firstWhere((c) => c != host.languageCode);
  final mail = tutorialNextMail(lang);
  final r = await sendTutorialMondayMail(
    host.dio,
    mail,
    messageId: host.messageId(mail.kind),
  );
  return {'onceTicketId': r.ticketId, 'onceSubject': mail.subject};
}

/// Chapter 44: an answer that is written once helps the next customer too, in their own language.
final onceMission = Mission(
  id: 'once',
  steps: [
    // Maya still waits for an answer since chapter 43.
    MissionStep(id: 'needs', probe: tutorialStoppedProbe),
    // An administrator may have taken a language away.
    const MissionStep(
      id: 'languages',
      hasHint: true,
      route: '/admin?tab=company',
      probe: Probe('/api/v1/me', done: _hasTabs),
      recheckOn: [OnApi('PUT', '/admin/company/languages')],
    ),
    const MissionStep(
      id: 'open',
      hasHint: true,
      route: '/kb',
      targets: ['kb-new'],
      completion: OnRoute('/kb/new'),
    ),
    _entryStep(
      'write',
      route: '/kb/new',
      targets: const ['kb-save'],
      test: _written,
      completion: const OnApi('POST', _entries, predicate: _written),
    ),
    _entryStep(
      'translate',
      route: '/kb/{onceEntryId}',
      targets: const ['kb-save'],
      test: _translated,
      completion: const OnApi('PUT', '$_entries/[^/]+', predicate: _translated),
    ),
    _entryStep(
      'publish',
      route: '/kb/{onceEntryId}',
      targets: const ['kb-publish'],
      dimmed: true,
      test: _published,
      completion: const OnApi(
        'POST',
        '$_entries/[^/]+/publish',
        predicate: _published,
      ),
    ),
    const MissionStep(
      id: 'insert',
      hasHint: true,
      route: '/helpdesk/{urgentTicketId}',
      targets: ['kb-insert'],
      completion: OnApi(
        'GET',
        '/tickets/{urgentTicketId}/kb-entries/[^/]+/render',
      ),
    ),
    const MissionStep(
      id: 'send',
      hasHint: true,
      route: '/helpdesk/{urgentTicketId}',
      targets: ['ticket-send'],
      completion: OnApi('POST', '/tickets/{urgentTicketId}/replies'),
    ),
    MissionStep(
      id: 'next',
      hasHint: true,
      completion: const ActionCompletion(_nextCustomer),
      probe: Probe(
        '/api/v1/tickets',
        query: const {'limit': 200},
        done: (json, _) => _nextTicket(json) != null,
        capture: (json, _) {
          final t = _nextTicket(json);
          return t == null
              ? const {}
              : {
                  'onceTicketId': '${t['id']}',
                  'onceSubject': '${t['subject']}',
                };
        },
      ),
    ),
    // On its own, or the next step would point at the article in Maya's ticket.
    const MissionStep(
      id: 'find',
      hasHint: true,
      route: '/helpdesk/{onceTicketId}',
      completion: OnRoute('/helpdesk/{onceTicketId}'),
    ),
    const MissionStep(
      id: 'again',
      hasHint: true,
      route: '/helpdesk/{onceTicketId}',
      targets: ['kb-insert'],
      completion: OnApi(
        'GET',
        '/tickets/{onceTicketId}/kb-entries/[^/]+/render',
      ),
    ),
    const MissionStep(id: 'done', hasHint: true, route: '/kb'),
  ],
);
