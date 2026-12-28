import 'package:flutter/foundation.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:intl/intl.dart';
import 'package:material_ui/material_ui.dart';

import '../../app/api.dart';
import '../../app/workspace.dart';
import '../../core/theme/tokens.dart';
import '../../framework/views/calendar/calendar_views.dart';
import '../../l10n/l10n.dart';
import '../../shared/app_icons.dart';
import 'calendar_repository.dart';
import 'calendar_settings_dialog.dart';
import 'calendar_zone.dart';
import 'meeting_detail.dart';
import 'meeting_dialog.dart';
import 'scope_dialog.dart';
import '../tutorial/targets.dart';

const double _phoneWidth = 720;

/// The colour of each kind of item.
Color kindColor(ThemeData theme, AgendaKind kind) => switch (kind) {
  AgendaKind.meeting => theme.colorScheme.primary,
  AgendaKind.busy => theme.colorScheme.outline,
  AgendaKind.fieldJob => const Color(0xFFB45309),
  AgendaKind.activity => const Color(0xFF15803D),
  AgendaKind.absence => const Color(0xFF7E22CE),
  _ => theme.colorScheme.outline,
};

String kindLabel(AppLocalizations l, AgendaKind kind) => switch (kind) {
  AgendaKind.meeting => l.calKindMeeting,
  AgendaKind.busy => l.calBusy,
  AgendaKind.fieldJob => l.calKindFieldJob,
  AgendaKind.activity => l.calKindActivity,
  AgendaKind.absence => l.calKindAbsence,
  _ => '',
};

/// The agenda items as calendar entries, in wall times of [zone] (see [CalendarZone]). A
/// meeting that is on the agenda of several of the chosen people is shown once.
List<CalendarEntry> entriesFromAgenda(
  ThemeData theme,
  Agenda agenda, {
  AppLocalizations? l,
  CalendarZone zone = CalendarZone.device,
}) {
  final names = {for (final u in agenda.users) u.userId: u.displayName};
  final seen = <String>{};
  final out = <CalendarEntry>[];
  for (final i in agenda.items) {
    if (i.kind == AgendaKind.meeting && i.eventId != null) {
      final k = '${i.eventId}|${i.recurrenceId?.toIso8601String()}';
      if (!seen.add(k)) continue;
    }
    final DateTime start;
    final DateTime end;
    if (i.allDay && i.startDate != null) {
      final s = i.startDate!;
      final e = i.endDate ?? s;
      start = wallDay(s);
      end = addDays(wallDay(e), 1);
    } else {
      start = zone.wall(i.startsAt);
      end = zone.wall(i.endsAt);
    }
    final sub = [
      if (agenda.users.length > 1) names[i.userId],
      if (i.location != null && i.location!.isNotEmpty) i.location,
    ].whereType<String>().join(' · ');
    out.add(
      CalendarEntry(
        id: i.key,
        title: i.kind == AgendaKind.busy && l != null ? l.calBusy : i.title,
        subtitle: sub.isEmpty ? null : sub,
        start: start,
        end: end,
        allDay: i.allDay,
        color: kindColor(theme, i.kind),
        faded:
            i.kind == AgendaKind.busy ||
            i.response == AttendeeResponse.declined,
        payload: i,
      ),
    );
  }
  return out;
}

/// The shared calendar: day, week and month views of the meetings of yourself, colleagues or
/// teams, with the jobs, activities and absences that are already known elsewhere. On a phone
/// the views are lists.
class MeetingCalendarPage extends ConsumerStatefulWidget {
  const MeetingCalendarPage({super.key, this.initialDay});
  final DateTime? initialDay;

  @override
  ConsumerState<MeetingCalendarPage> createState() =>
      _MeetingCalendarPageState();
}

class _MeetingCalendarPageState extends ConsumerState<MeetingCalendarPage> {
  CalendarMode _mode = CalendarMode.week;

  /// The first shown day, a wall time (see [CalendarZone]). Until the zone is known, the
  /// device's today stands in; nothing is loaded before then.
  late DateTime _anchor = wallDay(widget.initialDay ?? DateTime.now());
  Set<String> _users = {};
  Set<String> _teams = {};
  Future<Agenda>? _agenda;

  /// The zone the times are shown in; null until the settings have been read.
  CalendarZone? _zone;

  @override
  void initState() {
    super.initState();
    // The zone comes from the settings, and changes when they are saved.
    ref.listenManual<AsyncValue<CalendarZone>>(calendarZoneProvider, (_, next) {
      final z = next.value;
      if (z == null || z == _zone) return;
      final first = _zone == null;
      _zone = z;
      if (first && widget.initialDay == null) _anchor = dayOnly(z.now());
      _reload();
    }, fireImmediately: true);
  }

  List<DateTime> get _days => daysOf(_mode, _anchor);

  CalendarZone get _shownZone => _zone ?? CalendarZone.device;

  Future<Agenda> _load(CalendarZone zone) {
    final days = _days;
    return ref
        .read(calendarRepositoryProvider)
        .agenda(
          zone.instant(days.first),
          zone.instant(addDays(days.last, 1)),
          users: _users,
          teams: _teams,
        );
  }

  void _reload() {
    final zone = _zone;
    if (zone == null) return;
    setState(() {
      _agenda = _load(zone);
    });
  }

  /// Loads again what is on the screen, which stays there until the answer is in (and with it
  /// how far it was scrolled).
  Future<void> _refresh() async {
    final zone = _zone;
    final shown = _agenda;
    if (zone == null || shown == null) return;
    Future<Agenda> next;
    try {
      next = SynchronousFuture(await _load(zone));
    } catch (_) {
      // What is shown may be out of date: load it the usual way, which offers to try again.
      if (mounted && identical(shown, _agenda)) _reload();
      return;
    }
    // Something else was loaded in the meantime, which is newer.
    if (!mounted || !identical(shown, _agenda)) return;
    setState(() {
      _agenda = next;
    });
  }

  void _go(CalendarMode mode, DateTime anchor) {
    _mode = mode;
    _anchor = dayOnly(anchor);
    _reload();
  }

  bool get _canWrite =>
      ref.read(meProvider).value?.permissions.contains('calendar.write') ??
      false;

  String _title(BuildContext context) {
    final locale = Localizations.localeOf(context).toString();
    switch (_mode) {
      case CalendarMode.day:
        return DateFormat.yMMMMEEEEd(locale).format(_anchor);
      case CalendarMode.month:
        return DateFormat.yMMMM(locale).format(_anchor);
      case CalendarMode.week:
        final d = _days;
        final a = DateFormat.MMMd(locale).format(d.first);
        final b = DateFormat.yMMMd(locale).format(d.last);
        return '$a – $b';
    }
  }

  Future<void> _open(CalendarEntry e) async {
    final i = e.payload as AgendaItem;
    if (i.kind == AgendaKind.meeting && i.eventId != null) {
      final changed = await showMeetingDetail(
        context,
        eventId: i.eventId!,
        occurrence: i.recurrenceId,
        canWrite: _canWrite,
      );
      if (changed && mounted) _reload();
    } else if (i.linkLocation != null) {
      context.push(i.linkLocation!);
    }
  }

  Future<void> _create([DateTime? start]) async {
    final saved = await showMeetingDialog(context, start: start);
    if (saved != null && mounted) _reload();
  }

  /// Only the organizer's own meetings move; a series asks which occurrences.
  bool _canMove(CalendarEntry e) {
    final i = e.payload;
    return i is AgendaItem &&
        i.kind == AgendaKind.meeting &&
        i.eventId != null &&
        !i.allDay &&
        (i.canEdit ?? false);
  }

  /// Where a meeting dragged to [start] (a wall time) really starts and ends, as [_move] saves
  /// it: a start in a clock-change gap lands later, and the end is its real length after that.
  ({DateTime start, DateTime end}) _movedSpan(CalendarEntry e, DateTime start) {
    final zone = _zone;
    final i = e.payload;
    if (zone == null || i is! AgendaItem) {
      return (start: start, end: start.add(e.end.difference(e.start)));
    }
    final startsAt = zone.instant(start);
    return (
      start: zone.wall(startsAt),
      end: zone.wall(startsAt.add(i.endsAt.difference(i.startsAt))),
    );
  }

  /// A meeting dragged to [start] (a wall time): it keeps its length.
  Future<void> _move(CalendarEntry e, DateTime start) async {
    final zone = _zone;
    final i = e.payload as AgendaItem;
    if (zone == null || i.eventId == null) return;
    final startsAt = zone.instant(start);
    if (startsAt.isAtSameMomentAs(i.startsAt)) return;
    final endsAt = startsAt.add(i.endsAt.difference(i.startsAt));
    RecurrenceScope? scope;
    if (i.recurrenceId != null) {
      scope = await askRecurrenceScope(context, cancel: false);
      if (scope == null || !mounted) return;
    }
    final l = context.l10n;
    final messenger = ScaffoldMessenger.of(context);
    try {
      await ref
          .read(calendarRepositoryProvider)
          .update(
            i.eventId!,
            EventPatch(startsAt: startsAt, endsAt: endsAt),
            scope: scope,
            occurrence: i.recurrenceId,
          );
      messenger.showSnackBar(
        SnackBar(
          content: Text(
            // The saved time: a start in a clock-change gap lands later.
            l.calMovedTo(
              DateFormat.MMMEd(l.localeName)
                  .add_Hm()
                  .format(zone.wall(startsAt)),
            ),
          ),
        ),
      );
    } catch (err) {
      messenger.showSnackBar(SnackBar(content: Text(errorMessage(err))));
    }
    if (mounted) _reload();
  }

  Future<void> _pickPeople() async {
    final repo = ref.read(calendarRepositoryProvider);
    CalendarDirectory dir;
    try {
      dir = await repo.directory();
    } catch (e) {
      if (!mounted) return;
      ScaffoldMessenger.of(context)
          .showSnackBar(SnackBar(content: Text(errorMessage(e))));
      return;
    }
    if (!mounted) return;
    final me = ref.read(meProvider).value?.userId;
    final result = await showDialog<(Set<String>, Set<String>)>(
      context: context,
      builder: (_) =>
          _PeopleDialog(dir: dir, me: me, users: _users, teams: _teams),
    );
    if (result == null) return;
    _users = result.$1;
    _teams = result.$2;
    _reload();
  }

  @override
  Widget build(BuildContext context) {
    // A ticket opens in a tab of its own, and a meeting can be planned there.
    ref.listen(workspaceProvider.select((w) => w.active), (_, active) {
      if (active == null) _refresh();
    });
    final l = context.l10n;
    final theme = Theme.of(context);
    final phone = MediaQuery.sizeOf(context).width < _phoneWidth;
    final me = ref.watch(meProvider).value?.userId;
    final others = _users.where((u) => u != me).length;
    final peopleLabel = (others == 0 && _teams.isEmpty)
        ? l.calOnlyMe
        : l.calPeopleCount(
            others +
                _teams.length +
                (_users.contains(me) || (_users.isEmpty && _teams.isEmpty)
                    ? 1
                    : 0),
          );
    return Scaffold(
      floatingActionButton: _canWrite && phone
          ? FloatingActionButton(
              key: const ValueKey('cal-new-fab'),
              tooltip: l.calNewMeeting,
              onPressed: _create,
              child: const Icon(AppIcons.add),
            )
          : null,
      body: Column(
        children: [
          Padding(
            padding: const EdgeInsets.fromLTRB(Space.md, Space.sm, Space.md, 0),
            child: Wrap(
              spacing: Space.sm,
              runSpacing: Space.xs,
              crossAxisAlignment: WrapCrossAlignment.center,
              children: [
                OutlinedButton(
                  key: const ValueKey('cal-today'),
                  onPressed: () => _go(_mode, _shownZone.now()),
                  child: Text(l.calToday),
                ),
                IconButton(
                  key: const ValueKey('cal-prev'),
                  tooltip: l.calPrevious,
                  icon: const Icon(AppIcons.chevronLeft),
                  onPressed: () => _go(_mode, stepAnchor(_mode, _anchor, -1)),
                ),
                IconButton(
                  key: const ValueKey('cal-next'),
                  tooltip: l.calNext,
                  icon: const Icon(AppIcons.chevronRight),
                  onPressed: () => _go(_mode, stepAnchor(_mode, _anchor, 1)),
                ),
                Text(
                  _title(context),
                  key: const ValueKey('cal-title'),
                  style: theme.textTheme.titleMedium,
                ),
                if (_zone?.name != null)
                  Tooltip(
                    message: l.calZoneHint,
                    child: ActionChip(
                      key: const ValueKey('cal-zone'),
                      avatar: const Icon(AppIcons.schedule, size: 16),
                      label: Text(l.calTimesIn(_zone!.name!)),
                      onPressed: () => showCalendarSettings(context),
                    ),
                  ),
                SegmentedButton<CalendarMode>(
                  key: const ValueKey('cal-modes'),
                  showSelectedIcon: false,
                  segments: [
                    ButtonSegment(
                      value: CalendarMode.day,
                      label: Text(l.calDay),
                    ),
                    ButtonSegment(
                      value: CalendarMode.week,
                      label: Text(l.calWeek),
                    ),
                    ButtonSegment(
                      value: CalendarMode.month,
                      label: Text(l.calMonth),
                    ),
                  ],
                  selected: {_mode},
                  onSelectionChanged: (s) => _go(s.first, _anchor),
                ),
                TutorialTarget(
                  id: 'cal-people',
                  child: OutlinedButton.icon(
                    key: const ValueKey('cal-people'),
                    icon: const Icon(AppIcons.people),
                    label: Text(peopleLabel),
                    onPressed: _pickPeople,
                  ),
                ),
                TutorialTarget(
                  id: 'cal-settings',
                  child: IconButton(
                    key: const ValueKey('cal-settings'),
                    tooltip: l.calSettings,
                    icon: const Icon(AppIcons.settings),
                    onPressed: () => showCalendarSettings(context),
                  ),
                ),
                if (_canWrite && !phone)
                  FilledButton.icon(
                    key: const ValueKey('cal-new'),
                    icon: const Icon(AppIcons.add),
                    label: Text(l.calNewMeeting),
                    onPressed: _create,
                  ),
              ],
            ),
          ),
          const SizedBox(height: Space.xs),
          Expanded(
            child: FutureBuilder<Agenda>(
              future: _agenda,
              builder: (context, snap) {
                if (snap.connectionState != ConnectionState.done) {
                  return const Center(child: CircularProgressIndicator());
                }
                if (snap.hasError) {
                  return Center(
                    child: Column(
                      mainAxisSize: MainAxisSize.min,
                      children: [
                        Text(l.calLoadFailed),
                        TextButton(onPressed: _reload, child: Text(l.calRetry)),
                      ],
                    ),
                  );
                }
                final agenda = snap.data!;
                final entries = entriesFromAgenda(
                  theme,
                  agenda,
                  l: l,
                  zone: _shownZone,
                );
                return Column(
                  children: [
                    if (agenda.truncated)
                      MaterialBanner(
                        content: Text(l.calTruncated),
                        actions: const [SizedBox.shrink()],
                      ),
                    Expanded(child: _view(context, entries, phone)),
                    _Legend(
                      hint: _canWrite && !phone && _mode != CalendarMode.month
                          ? l.calMoveHint
                          : null,
                    ),
                  ],
                );
              },
            ),
          ),
        ],
      ),
    );
  }

  Widget _view(BuildContext context, List<CalendarEntry> entries, bool phone) {
    if (_mode == CalendarMode.month) {
      return CalendarMonthGrid(
        month: _anchor,
        today: _shownZone.now(),
        entries: entries,
        onEntryTap: _open,
        onDayTap: (d) => _go(phone ? CalendarMode.day : CalendarMode.day, d),
      );
    }
    if (phone) {
      return CalendarAgendaList(
        days: _days,
        entries: entries,
        onEntryTap: _open,
      );
    }
    return CalendarTimeGrid(
      days: _days,
      entries: entries,
      onEntryTap: _open,
      onSlotTap: _canWrite ? _create : null,
      onDayTap: (d) => _go(CalendarMode.day, d),
      canMove: _canMove,
      onEntryMove: _move,
      movedSpan: _movedSpan,
      now: _shownZone.now,
    );
  }
}

class _Legend extends StatelessWidget {
  const _Legend({this.hint});

  /// A line on how to use the view, after the colours.
  final String? hint;

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final theme = Theme.of(context);
    return Padding(
      padding: const EdgeInsets.all(Space.xs),
      child: Wrap(
        spacing: Space.md,
        children: [
          for (final k in const [
            AgendaKind.meeting,
            AgendaKind.fieldJob,
            AgendaKind.activity,
            AgendaKind.absence,
            AgendaKind.busy,
          ])
            Row(
              mainAxisSize: MainAxisSize.min,
              children: [
                Container(
                  width: 10,
                  height: 10,
                  decoration: BoxDecoration(
                    color: kindColor(theme, k),
                    borderRadius: BorderRadius.circular(2),
                  ),
                ),
                const SizedBox(width: 4),
                Text(kindLabel(l, k), style: theme.textTheme.labelSmall),
              ],
            ),
          if (hint != null)
            Text(
              hint!,
              key: const ValueKey('cal-move-hint'),
              style: theme.textTheme.labelSmall?.copyWith(
                color: theme.colorScheme.onSurfaceVariant,
              ),
            ),
        ],
      ),
    );
  }
}

/// The phone layout: the days as a list, each with its entries in time order.
class CalendarAgendaList extends StatelessWidget {
  const CalendarAgendaList({
    super.key,
    required this.days,
    required this.entries,
    required this.onEntryTap,
  });
  final List<DateTime> days;
  final List<CalendarEntry> entries;
  final void Function(CalendarEntry) onEntryTap;

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final theme = Theme.of(context);
    final locale = Localizations.localeOf(context).toString();
    final dayFmt = DateFormat.MMMEd(locale);
    final time = DateFormat.Hm(locale);
    final single = days.length == 1;
    return ListView(
      key: const ValueKey('calendar-agenda'),
      padding: const EdgeInsets.all(Space.md),
      children: [
        for (final d in days)
          ...() {
            final list = entriesOn(d, entries);
            if (list.isEmpty && !single) return <Widget>[];
            return <Widget>[
              Padding(
                padding: const EdgeInsets.only(top: Space.md, bottom: Space.xs),
                child: Text(
                  dayFmt.format(d),
                  style: theme.textTheme.titleSmall,
                ),
              ),
              if (list.isEmpty) Text(l.calEmptyDay),
              for (final e in list)
                ListTile(
                  key: ValueKey('agenda-${e.id}-${d.day}'),
                  dense: true,
                  contentPadding: EdgeInsets.zero,
                  onTap: () => onEntryTap(e),
                  leading: SizedBox(
                    width: 56,
                    child: Text(
                      e.allDay
                          ? l.calAllDay
                          : '${time.format(e.start)}\n${time.format(e.end)}',
                      style: theme.textTheme.labelSmall,
                    ),
                  ),
                  title: Text(e.title),
                  subtitle: e.subtitle == null ? null : Text(e.subtitle!),
                  trailing: Container(
                    width: 6,
                    height: 28,
                    decoration: BoxDecoration(
                      color: e.color,
                      borderRadius: BorderRadius.circular(3),
                    ),
                  ),
                ),
            ];
          }(),
      ],
    );
  }
}

class _PeopleDialog extends StatefulWidget {
  const _PeopleDialog({
    required this.dir,
    required this.me,
    required this.users,
    required this.teams,
  });
  final CalendarDirectory dir;
  final String? me;
  final Set<String> users;
  final Set<String> teams;

  @override
  State<_PeopleDialog> createState() => _PeopleDialogState();
}

class _PeopleDialogState extends State<_PeopleDialog> {
  // Nobody chosen means "me": start from that explicitly, so that adding a colleague or a
  // team keeps me in the selection until I uncheck myself.
  late final Set<String> _users = {
    ...widget.users,
    if (widget.users.isEmpty && widget.teams.isEmpty && widget.me != null)
      widget.me!,
  };
  late final Set<String> _teams = {...widget.teams};

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final me = widget.me;
    final meOn = me == null
        ? _users.isEmpty && _teams.isEmpty
        : _users.contains(me);
    return AlertDialog(
      title: Text(l.calPeople),
      content: SizedBox(
        width: 360,
        height: 440,
        child: ListView(
          children: [
            CheckboxListTile(
              key: const ValueKey('people-me'),
              dense: true,
              title: Text(l.calMe),
              value: meOn,
              onChanged: me == null
                  ? null
                  : (v) => setState(
                      () => v == true ? _users.add(me) : _users.remove(me),
                    ),
            ),
            if (widget.dir.teams.isNotEmpty)
              Padding(
                padding: const EdgeInsets.all(Space.sm),
                child: Text(
                  l.calTeams,
                  style: Theme.of(context).textTheme.titleSmall,
                ),
              ),
            for (final t in widget.dir.teams)
              CheckboxListTile(
                key: ValueKey('people-team-${t.id}'),
                dense: true,
                title: Text(t.name),
                value: _teams.contains(t.id),
                onChanged: (v) => setState(
                  () => v == true ? _teams.add(t.id) : _teams.remove(t.id),
                ),
              ),
            Padding(
              padding: const EdgeInsets.all(Space.sm),
              child: Text(
                l.calColleagues,
                style: Theme.of(context).textTheme.titleSmall,
              ),
            ),
            for (final u in widget.dir.users)
              if (u.id != me)
                CheckboxListTile(
                  key: ValueKey('people-user-${u.id}'),
                  dense: true,
                  title: Text(u.displayName),
                  value: _users.contains(u.id),
                  onChanged: (v) => setState(
                    () => v == true ? _users.add(u.id) : _users.remove(u.id),
                  ),
                ),
          ],
        ),
      ),
      actions: [
        TextButton(
          onPressed: () => Navigator.pop(context),
          child: Text(l.cancel),
        ),
        FilledButton(
          key: const ValueKey('people-apply'),
          onPressed: () {
            // "Me" alone is the default: the server answers for the caller when nobody is named.
            final users = {..._users};
            if (me != null &&
                users.length == 1 &&
                users.contains(me) &&
                _teams.isEmpty) {
              users.clear();
            }
            Navigator.pop(context, (users, {..._teams}));
          },
          child: Text(l.calShow),
        ),
      ],
    );
  }
}
