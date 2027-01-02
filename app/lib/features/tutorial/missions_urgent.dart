import 'missions_helpdesk.dart';
import 'model.dart';
import 'simulated_mail.dart';
import 'simulated_orders.dart';

const _rules = '/helpdesk/automation/rules';

/// The conditions that the rule of the story leaves empty: with one of them it may let the urgent
/// mail through.
const _otherConditions = [
  'priorities',
  'categories',
  'statuses',
  'customer_languages',
  'ticket_languages',
  'channels',
  'link_relations',
  'customer_id',
  'sender_domain',
  'tag',
  'team_id',
  'owner',
];

/// The language of the mails that [rule] sorts as the story wants: only the mail about the stopped
/// conveyor becomes urgent and gets a tag, and its customer an answer. Null for any other rule.
String? _language(Map rule, [String preferred = 'en']) {
  final conditions = rule['conditions'];
  final actions = tutorialRecords({'items': rule['actions']});
  bool has(String kind, bool Function(Map) test) =>
      actions.any((a) => a['kind'] == kind && test(a));
  if (rule['active'] == false ||
      rule['trigger'] != 'created' ||
      conditions is! Map ||
      _otherConditions.any(
        (c) => switch (conditions[c]) {
          null => false,
          final String s => s.isNotEmpty,
          final List l => l.isNotEmpty,
          _ => true,
        },
      ) ||
      // They run from top to bottom, so the last one counts.
      actions.lastWhere(
            (a) => a['kind'] == 'set_priority',
            orElse: () => const {},
          )['value'] !=
          'urgent' ||
      !has('add_tag', (a) => '${a['value'] ?? ''}'.trim().isNotEmpty) ||
      !has('send_email', (a) => a['recipient'] == 'customer')) {
    return null;
  }
  return tutorialMondayLanguage(
    '${conditions['subject_contains'] ?? ''}',
    preferred,
  );
}

bool _isRule(Object? json, MissionContext _) =>
    json is Map && _language(json) != null;

/// A rule like the one of the story is there, and switched on.
final _ruleProbe = Probe(
  '/api/v1$_rules',
  done: (json, ctx) => tutorialRecords(json).any((r) => _isRule(r, ctx)),
  capture: (json, ctx) =>
      _ruleId(tutorialRecords(json).firstWhere((r) => _isRule(r, ctx))),
);

Map<String, String> _ruleId(Object? json) =>
    json is Map && _language(json) != null
    ? {'urgentRuleId': '${json['id']}'}
    : const {};

const _onRule = [OnApi('POST', _rules), OnApi('PUT', '$_rules/[^/]+')];

/// The learner's own rule leaves the tested ticket alone. Any ticket about something else will do.
bool _leavesAlone(Object? json, MissionContext ctx) {
  if (json is! Map || json['trigger'] != 'created') return false;
  final id = ctx.values['urgentRuleId'];
  return tutorialRecords(
    {'items': json['rules']},
  ).any((r) => r['result'] == 'no_match' && (id == null || r['rule_id'] == id));
}

/// A step in the window of the new rule. Saving too early, or repairing a rule later, counts too.
/// [targets] are the buttons that the card must not cover on a small screen.
MissionStep _ruleStep(
  String id, {
  List<String> targets = const [],
  Completion completion = const ManualNext(),
}) => MissionStep(
  id: id,
  hasHint: true,
  route: '/helpdesk/automation',
  targets: targets,
  dimmed: false,
  completion: completion,
  probe: _ruleProbe,
  recheckOn: _onRule,
  capture: _ruleId,
);

/// Maya's ticket about the stopped conveyor, sorted by the rule and still open. Null as long as one
/// of the three mails of that Monday is missing.
Map? _stopped(Object? json) {
  final tickets = tutorialRecords(json);
  Iterable<Map> of(TutorialMondayMail mail) => tickets.where(
    (t) => t['contact_email'] == mail.address && t['subject'] == mail.subject,
  );
  for (final lang in tutorialMailLanguages) {
    final mails = tutorialMondayMails(lang);
    if (mails.any((m) => of(m).isEmpty)) continue;
    final found = of(mails.firstWhere((m) => m.kind == 'stopped'))
        .where((t) => t['priority'] == 'urgent' && t['status'] != 'closed')
        .firstOrNull;
    if (found != null) return found;
  }
  return null;
}

/// Maya's ticket of that Monday is there and still open.
final tutorialStoppedProbe = Probe(
  '/api/v1/tickets',
  query: const {'limit': 200},
  done: (json, _) => _stopped(json) != null,
  capture: (json, _) {
    final t = _stopped(json);
    return t == null
        ? const {}
        : {'urgentTicketId': '${t['id']}', 'urgentSubject': '${t['subject']}'};
  },
);

Future<Map<String, String>?> _mondayMorning(ActionHost host) async {
  final rules = tutorialRecords(
    (await host.dio.get<Object?>('/api/v1$_rules')).data,
  );
  // Without the rule, the mails would arrive and nothing would be sorted.
  final lang = rules
      .map((r) => _language(r, host.languageCode))
      .nonNulls
      .firstOrNull;
  if (lang == null) throw TutorialProblem((l) => l.tutUrgentNoRule);
  final captured = <String, String>{};
  for (final mail in tutorialMondayMails(lang)) {
    final r = await sendTutorialMondayMail(
      host.dio,
      mail,
      messageId: host.messageId(mail.kind),
    );
    if (mail.kind == 'stopped') {
      captured['urgentTicketId'] = r.ticketId;
      captured['urgentSubject'] = mail.subject;
    }
  }
  return captured;
}

/// Chapter 43: a rule sorts the mail of the helpdesk, so that what is urgent comes first.
final urgentMission = Mission(
  id: 'urgent',
  steps: [
    // The rule is tried out on the ticket of chapter 10.
    MissionStep(id: 'needs', probe: tutorialTicketProbe),
    const MissionStep(
      id: 'open',
      hasHint: true,
      route: '/helpdesk/automation',
      targets: ['helpdesk-automation', 'helpdesk-settings'],
      completion: OnRoute('/helpdesk/automation'),
    ),
    _ruleStep('rule'),
    _ruleStep('actions'),
    _ruleStep(
      'mail',
      targets: const ['rule-save'],
      completion: const OnApi('POST', _rules, predicate: _isRule),
    ),
    MissionStep(
      id: 'dryRun',
      hasHint: true,
      route: '/helpdesk/automation',
      completion: const OnApi(
        'POST',
        '/helpdesk/automation/dry-run',
        predicate: _leavesAlone,
      ),
      // The rule may still be changed or replaced here.
      captureOn: _onRule,
      capture: _ruleId,
    ),
    MissionStep(
      id: 'monday',
      hasHint: true,
      targets: const ['dry-run-close'],
      dimmed: false,
      completion: const ActionCompletion(_mondayMorning),
      probe: tutorialStoppedProbe,
    ),
    const MissionStep(
      id: 'list',
      hasHint: true,
      route: '/helpdesk',
      completion: OnRoute('/helpdesk/{urgentTicketId}'),
    ),
    const MissionStep(
      id: 'read',
      hasHint: true,
      route: '/helpdesk/{urgentTicketId}',
    ),
    const MissionStep(id: 'done', hasHint: true, route: '/helpdesk'),
  ],
);
