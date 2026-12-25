import 'dart:async';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:intl/intl.dart';
import 'package:material_ui/material_ui.dart';

import '../../app/api.dart';
import '../../core/theme/tokens.dart';
import '../../l10n/l10n.dart';
import '../../shared/app_icons.dart';
import '../../shared/photos.dart' show newClientId;
import 'calendar_repository.dart';
import 'calendar_zone.dart';
import 'zone_picker.dart';
import 'recurrence_spec.dart';
import 'scope_dialog.dart';
import '../tutorial/targets.dart';

/// The record a meeting is about, as the form shows it.
class MeetingLink {
  const MeetingLink({
    required this.kind,
    required this.id,
    required this.label,
    this.customerId,
  });
  final MeetingRecordKind kind;
  final String id;
  final String label;

  /// The customer whose contacts can be invited.
  final String? customerId;
}

/// One invited person in the form.
class AttendeeDraft {
  AttendeeDraft({
    this.userId,
    this.contactId,
    this.email,
    required this.name,
    this.role = AttendeeRole.valueRequired,
  });
  final String? userId;
  final String? contactId;
  final String? email;
  final String name;
  AttendeeRole role;

  String get key => userId ?? contactId ?? email!.toLowerCase();

  AttendeeInput toInput() => AttendeeInput(
    userId: userId,
    contactId: contactId,
    email: email,
    role: role,
  );
}

final _emailPattern = RegExp(r'^[^@\s]+@[^@\s]+\.[^@\s]+$');

/// Why the form cannot be saved yet; null when it can. Pure, so it can be tested.
String? meetingFormError(
  AppLocalizations l, {
  required String title,
  required DateTime start,
  required DateTime end,
  required bool allDay,
  required String url,
  required RecurrenceSpec recurrence,
  DateTime? startsAt,
  DateTime? endsAt,
}) {
  if (title.trim().isEmpty) return l.calErrTitle;
  // A timed meeting is checked by its instants when known: around a clock change the clock
  // can read an end before the start.
  final ordered = allDay
      ? !end.isBefore(start)
      : (startsAt != null && endsAt != null
            ? endsAt.isAfter(startsAt)
            : end.isAfter(start));
  if (!ordered) return l.calErrEnd;
  final u = url.trim();
  if (u.isNotEmpty && !u.startsWith('http://') && !u.startsWith('https://')) {
    return l.calErrUrl;
  }
  if (recurrence.custom == null && recurrence.freq != RepeatFreq.none) {
    if (recurrence.interval < 1) return l.calErrInterval;
    if (recurrence.freq == RepeatFreq.weekly && recurrence.weekdays.isEmpty) {
      return l.calErrWeekdays;
    }
    if (recurrence.end == RepeatEnd.afterCount && recurrence.count < 1) {
      return l.calErrCount;
    }
    if (recurrence.end == RepeatEnd.onDate) {
      final until = recurrence.until;
      // By the calendar: [until] is a date, [start] the clock of the form's zone.
      if (until == null ||
          DateTime.utc(until.year, until.month, until.day + 1).isBefore(
            DateTime.utc(
              start.year,
              start.month,
              start.day,
              start.hour,
              start.minute,
            ),
          )) {
        return l.calErrUntil;
      }
    }
  }
  return null;
}

/// The last day when a meeting from [start] to [end] (days) moves to [newStart]: as many
/// calendar days after it as before. Counted on the calendar, not as elapsed time, which is an
/// hour short across the spring clock change.
DateTime keepDaySpan(DateTime start, DateTime end, DateTime newStart) {
  final days = DateTime.utc(
    end.year,
    end.month,
    end.day,
  ).difference(DateTime.utc(start.year, start.month, start.day)).inDays;
  return newStart.isUtc
      ? DateTime.utc(newStart.year, newStart.month, newStart.day + days)
      : DateTime(newStart.year, newStart.month, newStart.day + days);
}

/// The meeting form. Pass [existing] to change a meeting (an occurrence of a series when
/// `recurrenceId` is set); [link] pre-links a record; [start] pre-fills the start, a wall time
/// of the calendar's zone. Times are shown and typed in the zone of the calendar screens
/// ([calendarZoneProvider]). Returns the saved meeting, or null when the form was closed.
Future<CalendarEvent?> showMeetingDialog(
  BuildContext context, {
  CalendarEvent? existing,
  MeetingLink? link,
  DateTime? start,
  List<AttendeeDraft> attendees = const [],
}) async {
  CalendarZone zone;
  try {
    zone = await ProviderScope.containerOf(
      context,
      listen: false,
    ).read(calendarZoneProvider.future);
  } catch (_) {
    zone = CalendarZone.device;
  }
  if (!context.mounted) return null;
  return showDialog<CalendarEvent>(
    context: context,
    builder: (_) => MeetingDialog(
      existing: existing,
      link: link,
      start: start,
      attendees: attendees,
      zone: zone,
    ),
  );
}

class MeetingDialog extends ConsumerStatefulWidget {
  const MeetingDialog({
    super.key,
    this.existing,
    this.link,
    this.start,
    this.attendees = const [],
    this.zone = CalendarZone.device,
  });
  final CalendarEvent? existing;
  final MeetingLink? link;
  final DateTime? start;
  final List<AttendeeDraft> attendees;

  /// The zone the times are shown and typed in.
  final CalendarZone zone;

  @override
  ConsumerState<MeetingDialog> createState() => _MeetingDialogState();
}

class _MeetingDialogState extends ConsumerState<MeetingDialog> {
  final _title = TextEditingController();
  final _location = TextEditingController();
  final _url = TextEditingController();
  final _description = TextEditingController();
  final _zone = TextEditingController();
  final _interval = TextEditingController(text: '1');
  final _count = TextEditingController(text: '10');

  bool _allDay = false;
  late DateTime _startDay;
  late DateTime _endDay;
  late TimeOfDay _startTime;
  late TimeOfDay _endTime;
  RecurrenceSpec _rec = const RecurrenceSpec();
  MeetingVisibility _visibility = MeetingVisibility.public;
  MeetingLink? _link;
  final List<AttendeeDraft> _attendees = [];
  CalendarDirectory? _directory;
  List<Contact> _contacts = const [];

  /// The rooms and other resources that can be booked (ADR 0137), those the meeting booked
  /// when opened (still offered when no longer bookable, so that untaking one can be undone),
  /// and those it books now: by id, with the name to show.
  List<CalendarResource> _resources = const [];
  late final List<EventResource> _bookedBefore =
      widget.existing?.resources ?? const <EventResource>[];
  late final Map<String, String> _booked = {
    for (final r in _bookedBefore) r.id: r.name,
  };
  String? _error;
  bool _saving = false;
  String? _conflict;
  bool _conflictClear = false;

  /// Invited colleagues for whom the times fall outside their working hours.
  String? _outside;

  /// Free times found for the meeting's length; `null` until asked.
  List<(DateTime, DateTime)>? _found;
  bool _finding = false;

  /// Counts the edits of times and people, to drop free times asked for before one. Apart from
  /// [_token], which every busy check also moves on.
  int _formGen = 0;

  /// The start and end of the free time taken: the wall time each filled in and its instant.
  /// While the form still shows that wall time the meeting keeps the instant, also when a clock
  /// time comes twice; each end on its own, so changing one keeps the other.
  (DateTime, DateTime)? _pickedStart;
  (DateTime, DateTime)? _pickedEnd;

  /// The instant kept for a shown wall time, if [p] is still shown.
  DateTime? _kept((DateTime, DateTime)? p, DateTime shown) =>
      p != null && !_allDay && shown == p.$1 ? p.$2 : null;
  Timer? _debounce;
  int _token = 0;

  /// What the form showed when it opened, to send only what the user changed.
  late final RecurrenceSpec _recLoaded;
  late final bool _allDayLoaded;
  late final DateTime _fromLoaded;
  late final DateTime _toLoaded;

  CalendarEvent? get _ev => widget.existing;

  @override
  void initState() {
    super.initState();
    final e = _ev;
    if (e != null) {
      _title.text = e.title;
      _location.text = e.location;
      _url.text = e.onlineUrl;
      _description.text = e.description;
      _zone.text = e.timeZone;
      _allDay = e.allDay;
      final s = widget.zone.wall(e.startsAt);
      final en = widget.zone.wall(e.endsAt);
      if (e.allDay) {
        _startDay = _dayOf(e.startDate ?? s);
        _endDay = _dayOf(e.endDate ?? _startDay);
        _startTime = const TimeOfDay(hour: 9, minute: 0);
        _endTime = const TimeOfDay(hour: 10, minute: 0);
      } else {
        _startDay = _dayOf(s);
        _endDay = _dayOf(en);
        _startTime = TimeOfDay.fromDateTime(s);
        _endTime = TimeOfDay.fromDateTime(en);
      }
      _rec = RecurrenceSpec.parse(e.rrule, zone: widget.zone);
      _visibility = e.visibility;
      if (e.recordKind != null && e.recordId != null) {
        _link = MeetingLink(
          kind: e.recordKind!,
          id: e.recordId!,
          label: e.recordLabel ?? '',
          customerId: widget.link?.customerId,
        );
      }
      for (final a in e.attendees) {
        if (a.isOrganizer) continue;
        _attendees.add(
          AttendeeDraft(
            userId: a.userId,
            contactId: a.contactId,
            email: a.email,
            name: a.displayName,
            role: a.role,
          ),
        );
      }
    } else {
      final s = widget.start ?? _nextHour();
      _startDay = _dayOf(s);
      _endDay = _startDay;
      _startTime = TimeOfDay(hour: s.hour, minute: s.minute);
      final end = s.add(const Duration(hours: 1));
      _endDay = _dayOf(end);
      _endTime = TimeOfDay(hour: end.hour, minute: end.minute);
      _link = widget.link;
      _attendees.addAll(widget.attendees);
      // A new meeting is planned in the zone the times are shown in.
      _zone.text = widget.zone.name ?? '';
    }
    _interval.text = '${_rec.interval}';
    _count.text = '${_rec.count}';
    _recLoaded = _rec;
    _allDayLoaded = _allDay;
    _fromLoaded = _from;
    _toLoaded = _to;
    _loadLookups();
    _scheduleCheck();
  }

  @override
  void dispose() {
    _debounce?.cancel();
    for (final c in [
      _title,
      _location,
      _url,
      _description,
      _zone,
      _interval,
      _count,
    ]) {
      c.dispose();
    }
    super.dispose();
  }

  /// The form's days and times are wall times of [MeetingDialog.zone] (see [CalendarZone]).
  static DateTime _dayOf(DateTime d) => wallDay(d);

  DateTime _nextHour() {
    final n = widget.zone.now();
    return DateTime.utc(n.year, n.month, n.day, n.hour + 1);
  }

  Future<void> _loadLookups() async {
    final repo = ref.read(calendarRepositoryProvider);
    try {
      final d = await repo.directory();
      if (mounted) setState(() => _directory = d);
    } catch (_) {
      // The picker simply stays empty.
    }
    try {
      final r = await repo.resources();
      if (mounted) setState(() => _resources = r);
    } catch (_) {
      // Nothing to book then.
    }
    if (_ev == null && _zone.text.isEmpty) {
      try {
        final s = await repo.settings();
        if (mounted && _zone.text.isEmpty) {
          setState(() => _zone.text = s.effectiveTimeZone);
        }
      } catch (_) {}
    }
    final customer =
        _link?.customerId ??
        (_link?.kind == MeetingRecordKind.customer ? _link?.id : null);
    if (customer != null) {
      try {
        final c = await ref
            .read(apiProvider)
            .crm
            .listCustomerContacts(id: customer);
        if (mounted) setState(() => _contacts = c);
      } catch (_) {}
    }
  }

  DateTime get _from => _allDay
      ? _startDay
      : DateTime.utc(
          _startDay.year,
          _startDay.month,
          _startDay.day,
          _startTime.hour,
          _startTime.minute,
        );

  /// Exclusive end.
  DateTime get _to => _allDay
      ? DateTime.utc(_endDay.year, _endDay.month, _endDay.day + 1)
      : DateTime.utc(
          _endDay.year,
          _endDay.month,
          _endDay.day,
          _endTime.hour,
          _endTime.minute,
        );

  bool get _repeating => _ev?.rrule != null;

  /// The zone the meeting is planned in: its own zone field, else the zone of the screens.
  CalendarZone get _meetingZone {
    final own = CalendarZone.named(_zone.text.trim());
    return own.name == null ? widget.zone : own;
  }

  /// The real start of a timed meeting: the stored one while the form still shows it (a time
  /// the clock passes twice keeps its own occurrence), else the shown clock in the view's zone.
  DateTime get _startsAt {
    final kept = _kept(_pickedStart, _from);
    if (kept != null) return kept;
    final e = _ev;
    if (e != null && !_allDay && !_allDayLoaded && _from == _fromLoaded) {
      return e.startsAt;
    }
    return widget.zone.instant(_from);
  }

  DateTime get _endsAt {
    final kept = _kept(_pickedEnd, _to);
    if (kept != null) return kept;
    final e = _ev;
    if (e != null && !_allDay && !_allDayLoaded && _to == _toLoaded) {
      return e.endsAt;
    }
    return widget.zone.instant(_to);
  }

  /// The busy-check window: the meeting's instants, or for an all-day meeting its days from
  /// midnight to midnight in the meeting's zone.
  (DateTime, DateTime) get _window => _allDay
      ? (_meetingZone.instant(_from), _meetingZone.instant(_to))
      : (_startsAt, _endsAt);

  /// The weekday a weekly repeat starts on: that of the first meeting in its own zone.
  int get _startWeekday =>
      _allDay ? _startDay.weekday : _meetingZone.wall(_startsAt).weekday;

  void _changed() {
    setState(() => _error = null);
    _scheduleCheck();
  }

  void _scheduleCheck() {
    _debounce?.cancel();
    // The shown answer was for the previous times and people: drop it, and make a reply to an
    // earlier request that is still under way count for nothing.
    _token++;
    _formGen++;
    // An end of a free time taken stops counting once the time shown is no longer its own,
    // even if it is set back.
    if (_kept(_pickedStart, _from) == null) _pickedStart = null;
    if (_kept(_pickedEnd, _to) == null) _pickedEnd = null;
    _conflict = null;
    _conflictClear = false;
    _outside = null;
    _found = null;
    _debounce = Timer(const Duration(milliseconds: 400), _checkBusy);
  }

  Future<void> _checkBusy() async {
    final token = ++_token;
    final (from, to) = _window;
    if (!to.isAfter(from)) {
      if (mounted) {
        setState(() {
          _conflict = null;
          _conflictClear = false;
          _outside = null;
        });
      }
      return;
    }
    final users = _colleagues;
    try {
      final fb = await ref
          .read(calendarRepositoryProvider)
          .freeBusy(
            from,
            to,
            users: users,
            resources: _booked.keys,
            excludeEvent: _ev?.id,
          );
      if (!mounted || token != _token) return;
      bool touches(BusyBlock b) =>
          b.startsAt.isBefore(to) && b.endsAt.isAfter(from);
      final busy = [
        for (final u in fb.users)
          if (u.busy.any(touches)) u.displayName,
        // A server from before resources leaves them out.
        for (final r in fb.resources ?? const <FreeBusyResource>[])
          if (r.busy.any(touches)) r.name,
      ];
      final outside = [
        for (final u in fb.users)
          // A server from before working hours leaves them out.
          if ((u.outsideHours ?? const []).any(touches)) u.displayName,
      ];
      setState(() {
        _conflict = busy.isEmpty ? null : busy.join(', ');
        _outside = outside.isEmpty ? null : outside.join(', ');
        _conflictClear = busy.isEmpty && outside.isEmpty;
      });
    } catch (_) {
      if (mounted && token == _token) {
        setState(() {
          _conflict = null;
          _conflictClear = false;
          _outside = null;
        });
      }
    }
  }

  /// The invited colleagues and the user.
  List<String> get _colleagues {
    final users = [
      for (final a in _attendees)
        if (a.userId != null) a.userId!,
    ];
    final me = ref.read(meProvider).value?.userId;
    if (me != null) users.add(me);
    return users;
  }

  /// Free times for everybody, for the length of the meeting, from the start of its day on
  /// and for two weeks, within their working hours.
  Future<void> _findTime() async {
    final l = context.l10n;
    final (from, to) = _window;
    final minutes = to.difference(from).inMinutes;
    if (minutes < 5 || minutes > 1440) {
      setState(() => _error = l.calFindLength);
      return;
    }
    final gen = _formGen;
    final day = widget.zone.instant(wallDay(_startDay));
    setState(() {
      _finding = true;
      _error = null;
    });
    try {
      final s = await ref
          .read(calendarRepositoryProvider)
          .suggestions(
            day,
            day.add(const Duration(days: 14)),
            minutes,
            users: _colleagues,
            resources: _booked.keys,
            excludeEvent: _ev?.id,
            limit: 6,
          );
      if (!mounted || gen != _formGen) return;
      setState(
        () => _found = [for (final b in s.slots) (b.startsAt, b.endsAt)],
      );
    } catch (e) {
      if (mounted && gen == _formGen) setState(() => _error = '$e');
    } finally {
      if (mounted) setState(() => _finding = false);
    }
  }

  void _takeTime(DateTime start, DateTime end) {
    final s = widget.zone.wall(start);
    final e = widget.zone.wall(end);
    setState(() {
      _startDay = _dayOf(s);
      _startTime = TimeOfDay(hour: s.hour, minute: s.minute);
      _endDay = _dayOf(e);
      _endTime = TimeOfDay(hour: e.hour, minute: e.minute);
      _pickedStart = (_from, start);
      _pickedEnd = (_to, end);
      _found = null;
    });
    _changed();
  }

  Future<void> _pickDate({required bool start}) async {
    // The picker works with local dates; the form keeps wall times.
    final c = start ? _startDay : _endDay;
    final cur = DateTime(c.year, c.month, c.day);
    final n = widget.zone.now();
    final now = DateTime(n.year, n.month, n.day);
    final d = await showDatePicker(
      context: context,
      initialDate: cur,
      firstDate: cur.isBefore(now)
          ? cur.subtract(const Duration(days: 365))
          : now.subtract(const Duration(days: 365)),
      lastDate: now.add(const Duration(days: 365 * 5)),
    );
    if (d == null) return;
    setState(() {
      if (start) {
        final newStart = _dayOf(d);
        _endDay = keepDaySpan(_startDay, _endDay, newStart);
        _startDay = newStart;
      } else {
        _endDay = _dayOf(d);
      }
      if (_rec.freq == RepeatFreq.weekly && _rec.weekdays.isEmpty) {
        _rec = _rec.copyWith(weekdays: {_startWeekday});
      }
    });
    _changed();
  }

  Future<void> _pickTime({required bool start}) async {
    final t = await showTimePicker(
      context: context,
      initialTime: start ? _startTime : _endTime,
    );
    if (t == null) return;
    setState(() {
      if (start) {
        final shift = _to.difference(_from);
        _startTime = t;
        final end = _from.add(shift);
        _endDay = _dayOf(end);
        _endTime = TimeOfDay(hour: end.hour, minute: end.minute);
      } else {
        _endTime = t;
        // An end at or before the start on the same day is the next morning only when the
        // user did not choose a later day: keep it simple and leave the error to validation.
      }
    });
    _changed();
  }

  void _setFreq(RepeatFreq f) {
    setState(() {
      _rec = _rec.copyWith(
        freq: f,
        weekdays: f == RepeatFreq.weekly && _rec.weekdays.isEmpty
            ? {_startWeekday}
            : null,
      );
    });
  }

  RecurrenceSpec get _recNow => _rec.custom != null
      ? _rec
      : _rec.copyWith(
          interval: int.tryParse(_interval.text.trim()) ?? 0,
          count: int.tryParse(_count.text.trim()) ?? 0,
        );

  Future<void> _pickPeople() async {
    final l = context.l10n;
    final me = ref.read(meProvider).value?.userId;
    final taken = {for (final a in _attendees) a.key};
    final users = [
      for (final u in _directory?.users ?? const <DirectoryUser>[])
        if (u.id != me) u,
    ];
    final ids = await _pickMany(
      context,
      title: l.calAddColleague,
      options: [for (final u in users) (u.id, u.displayName)],
      selected: {
        for (final u in users)
          if (taken.contains(u.id)) u.id,
      },
    );
    if (ids == null) return;
    setState(() {
      _attendees.removeWhere(
        (a) => a.userId != null && !ids.contains(a.userId),
      );
      for (final u in users) {
        if (ids.contains(u.id) && !taken.contains(u.id)) {
          _attendees.add(AttendeeDraft(userId: u.id, name: u.displayName));
        }
      }
    });
    _changed();
  }

  Future<void> _pickTeams() async {
    final l = context.l10n;
    final dir = _directory;
    if (dir == null) return;
    final ids = await _pickMany(
      context,
      title: l.calAddTeam,
      options: [for (final t in dir.teams) (t.id, t.name)],
      selected: const {},
    );
    if (ids == null || ids.isEmpty) return;
    final me = ref.read(meProvider).value?.userId;
    final names = {for (final u in dir.users) u.id: u.displayName};
    setState(() {
      for (final t in dir.teams) {
        if (!ids.contains(t.id)) continue;
        for (final m in t.memberIds) {
          if (m == me || _attendees.any((a) => a.userId == m)) continue;
          _attendees.add(AttendeeDraft(userId: m, name: names[m] ?? m));
        }
      }
    });
    _changed();
  }

  Future<void> _pickContacts() async {
    final l = context.l10n;
    final taken = {for (final a in _attendees) a.key};
    final withMail = [
      for (final c in _contacts)
        if (c.emails.isNotEmpty) c,
    ];
    final ids = await _pickMany(
      context,
      title: l.calAddContact,
      options: [for (final c in withMail) (c.id, c.fullName)],
      selected: {
        for (final c in withMail)
          if (taken.contains(c.id)) c.id,
      },
    );
    if (ids == null) return;
    setState(() {
      _attendees.removeWhere(
        (a) => a.contactId != null && !ids.contains(a.contactId),
      );
      for (final c in withMail) {
        if (ids.contains(c.id) && !taken.contains(c.id)) {
          _attendees.add(AttendeeDraft(contactId: c.id, name: c.fullName));
        }
      }
    });
    _changed();
  }

  Future<void> _addEmail() async {
    final l = context.l10n;
    final c = TextEditingController();
    String? err;
    final mail = await showDialog<String>(
      context: context,
      builder: (ctx) => StatefulBuilder(
        builder: (ctx, set) => AlertDialog(
          title: Text(l.calAddEmail),
          content: TextField(
            key: const ValueKey('meeting-email-field'),
            controller: c,
            autofocus: true,
            keyboardType: TextInputType.emailAddress,
            decoration: InputDecoration(labelText: l.calEmail, errorText: err),
            onSubmitted: (_) {
              if (_emailPattern.hasMatch(c.text.trim())) {
                Navigator.pop(ctx, c.text.trim());
              } else {
                set(() => err = l.calErrEmail);
              }
            },
          ),
          actions: [
            TextButton(
              onPressed: () => Navigator.pop(ctx),
              child: Text(l.cancel),
            ),
            FilledButton(
              onPressed: () {
                if (_emailPattern.hasMatch(c.text.trim())) {
                  Navigator.pop(ctx, c.text.trim());
                } else {
                  set(() => err = l.calErrEmail);
                }
              },
              child: Text(l.calAddEmail),
            ),
          ],
        ),
      ),
    );
    c.dispose();
    if (mail == null) return;
    if (_attendees.any((a) => a.key == mail.toLowerCase())) return;
    setState(() => _attendees.add(AttendeeDraft(email: mail, name: mail)));
  }

  String? _validate() => meetingFormError(
    context.l10n,
    title: _title.text,
    start: _from,
    end: _allDay ? _endDay : _to,
    allDay: _allDay,
    url: _url.text,
    recurrence: _recNow,
    startsAt: _allDay ? null : _startsAt,
    endsAt: _allDay ? null : _endsAt,
  );

  Future<void> _save() async {
    final err = _validate();
    if (err != null) {
      setState(() => _error = err);
      return;
    }
    final repo = ref.read(calendarRepositoryProvider);
    final ev = _ev;
    RecurrenceScope? scope;
    DateTime? occurrence;
    if (ev != null && _repeating) {
      scope = await askRecurrenceScope(context, cancel: false);
      if (scope == null || !mounted) return;
      occurrence = ev.recurrenceId ?? ev.startsAt;
      // One occurrence keeps the series' all-day setting, guests, visibility, zone and rule:
      // say so instead of saving without those changes.
      if (scope == RecurrenceScope.valueThis && _seriesOnlyChanged(ev)) {
        setState(() => _error = context.l10n.calErrOccurrenceOnly);
        return;
      }
    }
    setState(() {
      _saving = true;
      _error = null;
    });
    try {
      final zone = _zone.text.trim();
      // An untouched repeat section keeps the stored rule as it is: the form cannot always
      // write it back the same (an end one second before a split, a weekly rule without days).
      final rule = ev != null && _recUnchanged
          ? ev.rrule
          : _recNow.toRrule(zone: widget.zone);
      final CalendarEvent saved;
      if (ev == null) {
        saved = await repo.create(
          EventInput(
            clientId: _clientId,
            title: _title.text.trim(),
            description: _description.text.trim(),
            location: _location.text.trim(),
            onlineUrl: _url.text.trim(),
            allDay: _allDay,
            startsAt: _allDay ? null : _startsAt,
            endsAt: _allDay ? null : _endsAt,
            startDate: _allDay ? _startDay : null,
            endDate: _allDay ? _endDay : null,
            timeZone: zone.isEmpty ? null : zone,
            rrule: rule,
            visibility: _visibility,
            recordKind: _link?.kind,
            recordId: _link?.id,
            attendees: [for (final a in _attendees) a.toInput()],
            resourceIds: _booked.isEmpty ? null : _booked.keys.toList(),
          ),
        );
      } else {
        final series = scope != RecurrenceScope.valueThis;
        final attendeesChanged = _attendeesChanged(ev);
        final ruleChanged = rule != ev.rrule;
        // Times the user did not touch are left out, so a text change of a moved occurrence
        // does not move the series.
        final timesChanged = _timesChanged;
        final zoneChanged = series && zone.isNotEmpty && zone != ev.timeZone;
        // Days are sent only when changed. For a new zone alone the server keeps the series'
        // days as midnights of the new zone: the days shown here can be those of a moved
        // occurrence, which would move the whole series.
        final daysSent = _allDay && timesChanged;
        final patch = EventPatch(
          title: _title.text.trim(),
          description: _description.text.trim(),
          location: _location.text.trim(),
          onlineUrl: _url.text.trim(),
          allDay: series && _allDay != ev.allDay ? _allDay : null,
          startsAt: timesChanged && !_allDay ? _startsAt : null,
          endsAt: timesChanged && !_allDay ? _endsAt : null,
          startDate: daysSent ? _startDay : null,
          endDate: daysSent ? _endDay : null,
          timeZone: zoneChanged ? zone : null,
          rrule: series && ruleChanged ? rule : null,
          clearRrule: series && ruleChanged && rule == null ? true : null,
          visibility: series && _visibility != ev.visibility
              ? _visibility
              : null,
          attendees: series && attendeesChanged
              ? [for (final a in _attendees) a.toInput()]
              : null,
          resourceIds: series && _resourcesChanged(ev)
              ? _booked.keys.toList()
              : null,
        );
        saved = await repo.update(
          ev.id,
          patch,
          scope: scope,
          occurrence: occurrence,
        );
      }
      if (mounted) Navigator.pop(context, saved);
    } catch (e) {
      if (mounted) {
        setState(() {
          _saving = false;
          _error = errorMessage(e);
        });
      }
    }
  }

  final String _clientId = newClientId();

  bool get _recUnchanged => _recNow.sameAs(_recLoaded);

  /// A free time taken can show the same wall times as the meeting and still be another hour
  /// (one that comes twice): its instants decide.
  bool get _pickedMoved {
    final e = _ev;
    if (e == null) return false;
    final start = _kept(_pickedStart, _from);
    final end = _kept(_pickedEnd, _to);
    return (start != null && !start.isAtSameMomentAs(e.startsAt)) ||
        (end != null && !end.isAtSameMomentAs(e.endsAt));
  }

  bool get _timesChanged =>
      _pickedMoved ||
      _allDay != _allDayLoaded ||
      !_from.isAtSameMomentAs(_fromLoaded) ||
      !_to.isAtSameMomentAs(_toLoaded);

  bool _attendeesChanged(CalendarEvent ev) {
    final before = {
      for (final o in ev.attendees)
        if (!o.isOrganizer)
          (o.userId ?? o.contactId ?? o.email!.toLowerCase()): o.role,
    };
    final now = {for (final a in _attendees) a.key: a.role};
    return before.length != now.length ||
        now.entries.any((e) => before[e.key] != e.value);
  }

  bool _resourcesChanged(CalendarEvent ev) {
    final before = {
      for (final r in ev.resources ?? const <EventResource>[]) r.id,
    };
    return before.length != _booked.length ||
        !_booked.keys.every(before.contains);
  }

  /// Whether something changed that only a whole series (or its rest) can change.
  bool _seriesOnlyChanged(CalendarEvent ev) {
    final zone = _zone.text.trim();
    return _allDay != ev.allDay ||
        _attendeesChanged(ev) ||
        _resourcesChanged(ev) ||
        _visibility != ev.visibility ||
        (zone.isNotEmpty && zone != ev.timeZone) ||
        !_recUnchanged;
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final theme = Theme.of(context);
    final locale = Localizations.localeOf(context).toString();
    final dateFmt = DateFormat.yMMMEd(locale);
    final narrow = MediaQuery.sizeOf(context).width < 600;
    return Dialog(
      insetPadding: EdgeInsets.all(narrow ? 8 : 24),
      child: ConstrainedBox(
        constraints: const BoxConstraints(maxWidth: 680, maxHeight: 820),
        child: Column(
          children: [
            Padding(
              padding: const EdgeInsets.fromLTRB(
                Space.lg,
                Space.lg,
                Space.sm,
                0,
              ),
              child: Row(
                children: [
                  Expanded(
                    child: Text(
                      _ev == null ? l.calMeetingNew : l.calMeetingEdit,
                      style: theme.textTheme.titleLarge,
                    ),
                  ),
                  IconButton(
                    tooltip: l.calClose,
                    icon: const Icon(AppIcons.close),
                    onPressed: _saving ? null : () => Navigator.pop(context),
                  ),
                ],
              ),
            ),
            Expanded(
              child: SingleChildScrollView(
                padding: const EdgeInsets.all(Space.lg),
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.stretch,
                  children: [
                    TextField(
                      key: const ValueKey('meeting-title'),
                      controller: _title,
                      autofocus: _ev == null,
                      textInputAction: TextInputAction.next,
                      decoration: InputDecoration(labelText: l.calFieldTitle),
                      onChanged: (_) => setState(() => _error = null),
                    ),
                    const SizedBox(height: Space.sm),
                    SwitchListTile(
                      key: const ValueKey('meeting-allday'),
                      contentPadding: EdgeInsets.zero,
                      title: Text(l.calAllDay),
                      value: _allDay,
                      onChanged: (v) {
                        setState(() => _allDay = v);
                        _changed();
                      },
                    ),
                    _whenRow(
                      label: _allDay ? l.calStartDate : l.calFrom,
                      day: dateFmt.format(_startDay),
                      time: _allDay ? null : _startTime.format(context),
                      keyPrefix: 'meeting-start',
                      onDay: () => _pickDate(start: true),
                      onTime: () => _pickTime(start: true),
                    ),
                    _whenRow(
                      label: _allDay ? l.calEndDate : l.calUntilTime,
                      day: dateFmt.format(_endDay),
                      time: _allDay ? null : _endTime.format(context),
                      keyPrefix: 'meeting-end',
                      onDay: () => _pickDate(start: false),
                      onTime: () => _pickTime(start: false),
                    ),
                    const SizedBox(height: Space.sm),
                    ZoneField(
                      key: const ValueKey('meeting-zone'),
                      controller: _zone,
                      label: l.calTimeZone,
                      onChanged: () {
                        setState(() {});
                        _changed();
                      },
                    ),
                    const SizedBox(height: Space.md),
                    _recurrenceSection(context),
                    const SizedBox(height: Space.md),
                    TextField(
                      key: const ValueKey('meeting-location'),
                      controller: _location,
                      decoration: InputDecoration(
                        labelText: l.calLocation,
                        prefixIcon: const Icon(AppIcons.place),
                      ),
                    ),
                    const SizedBox(height: Space.sm),
                    TextField(
                      key: const ValueKey('meeting-url'),
                      controller: _url,
                      keyboardType: TextInputType.url,
                      decoration: InputDecoration(
                        labelText: l.calOnlineUrl,
                        prefixIcon: const Icon(AppIcons.link),
                      ),
                      onChanged: (_) => setState(() => _error = null),
                    ),
                    const SizedBox(height: Space.sm),
                    TextField(
                      key: const ValueKey('meeting-description'),
                      controller: _description,
                      minLines: 2,
                      maxLines: 6,
                      decoration: InputDecoration(labelText: l.calDescription),
                    ),
                    const SizedBox(height: Space.md),
                    DropdownButtonFormField<MeetingVisibility>(
                      key: const ValueKey('meeting-visibility'),
                      initialValue: _visibility,
                      isExpanded: true,
                      decoration: InputDecoration(labelText: l.calVisibility),
                      items: [
                        DropdownMenuItem(
                          value: MeetingVisibility.public,
                          child: Text(
                            l.calPublic,
                            overflow: TextOverflow.ellipsis,
                          ),
                        ),
                        DropdownMenuItem(
                          value: MeetingVisibility.private,
                          child: Text(
                            l.calPrivate,
                            overflow: TextOverflow.ellipsis,
                          ),
                        ),
                      ],
                      onChanged: (v) => setState(
                        () => _visibility = v ?? MeetingVisibility.public,
                      ),
                    ),
                    if (_link != null) ...[
                      const SizedBox(height: Space.md),
                      Row(
                        children: [
                          Text(
                            '${l.calAbout}: ',
                            style: theme.textTheme.labelLarge,
                          ),
                          Flexible(
                            child: InputChip(
                              key: const ValueKey('meeting-link'),
                              avatar: const Icon(AppIcons.link, size: 16),
                              label: Text(
                                _link!.label.isEmpty ? _link!.id : _link!.label,
                              ),
                              onDeleted: _ev == null
                                  ? () => setState(() => _link = null)
                                  : null,
                            ),
                          ),
                        ],
                      ),
                    ],
                    const SizedBox(height: Space.lg),
                    _attendeesSection(context),
                    if (_resources.isNotEmpty || _bookedBefore.isNotEmpty) ...[
                      const SizedBox(height: Space.sm),
                      _resourcesSection(context),
                    ],
                    const SizedBox(height: Space.sm),
                    if (_conflict != null)
                      Container(
                        key: const ValueKey('meeting-conflict'),
                        padding: const EdgeInsets.all(Space.sm),
                        decoration: BoxDecoration(
                          color: theme.colorScheme.errorContainer,
                          borderRadius: BorderRadius.circular(6),
                        ),
                        child: Row(
                          children: [
                            Icon(
                              AppIcons.priorityHigh,
                              size: 18,
                              color: theme.colorScheme.onErrorContainer,
                            ),
                            const SizedBox(width: Space.sm),
                            Expanded(
                              child: Text(
                                l.calConflict(_conflict!),
                                style: TextStyle(
                                  color: theme.colorScheme.onErrorContainer,
                                ),
                              ),
                            ),
                          ],
                        ),
                      )
                    else if (_conflictClear &&
                        _attendees.any((a) => a.userId != null))
                      Text(
                        l.calNoConflict,
                        key: const ValueKey('meeting-free'),
                        style: theme.textTheme.bodySmall,
                      ),
                    if (_outside != null)
                      Padding(
                        padding: const EdgeInsets.only(top: Space.xs),
                        child: Text(
                          l.calOutsideHours(_outside!),
                          key: const ValueKey('meeting-outside'),
                          style: theme.textTheme.bodySmall?.copyWith(
                            color: theme.colorScheme.tertiary,
                          ),
                        ),
                      ),
                    if (!_allDay) ...[
                      Align(
                        alignment: AlignmentDirectional.centerStart,
                        child: TextButton.icon(
                          key: const ValueKey('meeting-find'),
                          onPressed: _finding ? null : _findTime,
                          icon: const Icon(AppIcons.search, size: 18),
                          label: Text(l.calFindTime),
                        ),
                      ),
                      if (_found case final found?)
                        if (found.isEmpty)
                          Text(
                            l.calNoFreeTime,
                            key: const ValueKey('meeting-found-none'),
                            style: theme.textTheme.bodySmall,
                          )
                        else
                          Wrap(
                            key: const ValueKey('meeting-found'),
                            spacing: Space.sm,
                            runSpacing: Space.xs,
                            children: [
                              for (final (s, e) in found)
                                ActionChip(
                                  label: Text(
                                    '${DateFormat.MMMEd(locale).add_Hm().format(widget.zone.wall(s))}'
                                    '–${DateFormat.Hm(locale).format(widget.zone.wall(e))}',
                                  ),
                                  onPressed: () => _takeTime(s, e),
                                ),
                            ],
                          ),
                    ],
                    if (_error != null)
                      Padding(
                        padding: const EdgeInsets.only(top: Space.sm),
                        child: Text(
                          _error!,
                          key: const ValueKey('meeting-error'),
                          style: TextStyle(color: theme.colorScheme.error),
                        ),
                      ),
                  ],
                ),
              ),
            ),
            Padding(
              padding: const EdgeInsets.all(Space.md),
              child: Row(
                mainAxisAlignment: MainAxisAlignment.end,
                children: [
                  TextButton(
                    onPressed: _saving ? null : () => Navigator.pop(context),
                    child: Text(l.cancel),
                  ),
                  const SizedBox(width: Space.sm),
                  TutorialTarget(
                    id: 'meeting-save',
                    child: FilledButton(
                      key: const ValueKey('meeting-save'),
                      onPressed: _saving ? null : _save,
                      child: Text(l.calSave),
                    ),
                  ),
                ],
              ),
            ),
          ],
        ),
      ),
    );
  }

  Widget _whenRow({
    required String label,
    required String day,
    required String? time,
    required String keyPrefix,
    required VoidCallback onDay,
    required VoidCallback onTime,
  }) {
    return Padding(
      padding: const EdgeInsets.symmetric(vertical: Space.xs),
      child: Row(
        children: [
          SizedBox(width: 72, child: Text(label)),
          Expanded(
            child: OutlinedButton(
              key: ValueKey('$keyPrefix-date'),
              onPressed: onDay,
              child: Text(day, overflow: TextOverflow.ellipsis),
            ),
          ),
          if (time != null) ...[
            const SizedBox(width: Space.sm),
            OutlinedButton(
              key: ValueKey('$keyPrefix-time'),
              onPressed: onTime,
              child: Text(time),
            ),
          ],
        ],
      ),
    );
  }

  Widget _recurrenceSection(BuildContext context) {
    final l = context.l10n;
    final locale = Localizations.localeOf(context).toString();
    final rec = _rec;
    final custom = rec.custom != null;
    final freq = custom ? null : rec.freq;
    final weekdayNames = DateFormat.E(locale);
    final monday = DateTime(2024, 1, 1); // a Monday
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        DropdownButtonFormField<RepeatFreq?>(
          key: const ValueKey('meeting-repeat'),
          initialValue: freq,
          isExpanded: true,
          decoration: InputDecoration(
            labelText: l.calRepeat,
            prefixIcon: const Icon(AppIcons.eventRepeat),
          ),
          items: [
            if (custom)
              DropdownMenuItem(value: null, child: Text(l.calRepeatCustom)),
            DropdownMenuItem(
              value: RepeatFreq.none,
              child: Text(l.calRepeatNone),
            ),
            DropdownMenuItem(
              value: RepeatFreq.daily,
              child: Text(l.calRepeatDaily),
            ),
            DropdownMenuItem(
              value: RepeatFreq.weekly,
              child: Text(l.calRepeatWeekly),
            ),
            DropdownMenuItem(
              value: RepeatFreq.monthly,
              child: Text(l.calRepeatMonthly),
            ),
          ],
          onChanged: (v) {
            if (v != null) _setFreq(v);
          },
        ),
        if (!custom && rec.freq != RepeatFreq.none) ...[
          const SizedBox(height: Space.sm),
          Row(
            children: [
              Text(l.calRepeatEvery),
              const SizedBox(width: Space.sm),
              SizedBox(
                width: 64,
                child: TextField(
                  key: const ValueKey('meeting-interval'),
                  controller: _interval,
                  keyboardType: TextInputType.number,
                  textAlign: TextAlign.center,
                ),
              ),
              const SizedBox(width: Space.sm),
              Text(switch (rec.freq) {
                RepeatFreq.daily => l.calUnitDays,
                RepeatFreq.weekly => l.calUnitWeeks,
                _ => l.calUnitMonths,
              }),
            ],
          ),
          if (rec.freq == RepeatFreq.weekly) ...[
            const SizedBox(height: Space.sm),
            Text(
              _zone.text.trim().isEmpty
                  ? l.calRepeatOn
                  : l.calRepeatOnZone(_zone.text.trim()),
              key: const ValueKey('meeting-days-zone'),
            ),
            Wrap(
              spacing: Space.xs,
              children: [
                for (var d = 1; d <= 7; d++)
                  FilterChip(
                    key: ValueKey('meeting-day-$d'),
                    label: Text(
                      weekdayNames.format(monday.add(Duration(days: d - 1))),
                    ),
                    selected: rec.weekdays.contains(d),
                    onSelected: (on) => setState(() {
                      final next = {...rec.weekdays};
                      on ? next.add(d) : next.remove(d);
                      _rec = rec.copyWith(weekdays: next);
                    }),
                  ),
              ],
            ),
          ],
          const SizedBox(height: Space.sm),
          DropdownButtonFormField<RepeatEnd>(
            key: const ValueKey('meeting-ends'),
            initialValue: rec.end,
            isExpanded: true,
            decoration: InputDecoration(labelText: l.calRepeatEnds),
            items: [
              DropdownMenuItem(
                value: RepeatEnd.never,
                child: Text(l.calEndsNever),
              ),
              DropdownMenuItem(
                value: RepeatEnd.onDate,
                child: Text(l.calEndsOnDate),
              ),
              DropdownMenuItem(
                value: RepeatEnd.afterCount,
                child: Text(l.calEndsAfter),
              ),
            ],
            onChanged: (v) => setState(() {
              final end = v ?? RepeatEnd.never;
              _rec = rec.copyWith(
                end: end,
                until: end == RepeatEnd.onDate
                    ? (rec.until ??
                          DateTime(
                            _startDay.year,
                            _startDay.month + 3,
                            _startDay.day,
                          ))
                    : null,
              );
            }),
          ),
          if (rec.end == RepeatEnd.onDate)
            Padding(
              padding: const EdgeInsets.only(top: Space.sm),
              child: OutlinedButton(
                key: const ValueKey('meeting-until'),
                onPressed: () async {
                  final base = rec.until ?? _startDay;
                  final d = await showDatePicker(
                    context: context,
                    initialDate: base,
                    firstDate: _startDay,
                    lastDate: _startDay.add(const Duration(days: 365 * 10)),
                  );
                  if (d != null) setState(() => _rec = _rec.copyWith(until: d));
                },
                child: Text(
                  '${l.calEndDate}: ${DateFormat.yMMMEd(locale).format(rec.until ?? _startDay)}',
                ),
              ),
            ),
          if (rec.end == RepeatEnd.afterCount)
            Padding(
              padding: const EdgeInsets.only(top: Space.sm),
              child: SizedBox(
                width: 140,
                child: TextField(
                  key: const ValueKey('meeting-count'),
                  controller: _count,
                  keyboardType: TextInputType.number,
                  decoration: InputDecoration(labelText: l.calCount),
                ),
              ),
            ),
        ],
      ],
    );
  }

  /// The rooms and other resources to book with the meeting: those that can be booked, and
  /// those it booked when the dialog opened.
  Widget _resourcesSection(BuildContext context) {
    final l = context.l10n;
    final theme = Theme.of(context);
    final shown = <String, (String, ResourceKind?)>{
      for (final r in _resources) r.id: (r.name, r.kind),
      for (final r in _bookedBefore)
        if (!_resources.any((x) => x.id == r.id)) r.id: (r.name, r.kind),
    };
    return Column(
      key: const ValueKey('meeting-resources'),
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Text(l.calResources, style: theme.textTheme.titleSmall),
        const SizedBox(height: Space.xs),
        Wrap(
          spacing: Space.sm,
          runSpacing: Space.xs,
          children: [
            for (final MapEntry(key: id, value: (name, kind)) in shown.entries)
              FilterChip(
                key: ValueKey('meeting-resource-$id'),
                avatar: Icon(switch (kind) {
                  ResourceKind.vehicle => AppIcons.localShipping,
                  ResourceKind.equipment => AppIcons.build,
                  _ => AppIcons.meetingRoom,
                }, size: 18),
                label: Text(name),
                selected: _booked.containsKey(id),
                onSelected: (on) {
                  setState(() {
                    if (on) {
                      _booked[id] = name;
                    } else {
                      _booked.remove(id);
                    }
                  });
                  _changed();
                },
              ),
          ],
        ),
      ],
    );
  }

  Widget _attendeesSection(BuildContext context) {
    final l = context.l10n;
    final theme = Theme.of(context);
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Text(l.calAttendees, style: theme.textTheme.titleSmall),
        for (final a in _attendees)
          ListTile(
            key: ValueKey('meeting-att-${a.key}'),
            dense: true,
            contentPadding: EdgeInsets.zero,
            leading: Icon(
              a.userId != null
                  ? AppIcons.person
                  : a.contactId != null
                  ? AppIcons.people
                  : AppIcons.mail,
            ),
            title: Text(a.name, overflow: TextOverflow.ellipsis),
            subtitle: a.contactId != null && a.email == null
                ? null
                : (a.email != null ? Text(a.email!) : null),
            trailing: Row(
              mainAxisSize: MainAxisSize.min,
              children: [
                TextButton(
                  key: ValueKey('meeting-role-${a.key}'),
                  onPressed: () => setState(
                    () => a.role = a.role == AttendeeRole.valueRequired
                        ? AttendeeRole.optional
                        : AttendeeRole.valueRequired,
                  ),
                  child: Text(
                    a.role == AttendeeRole.valueRequired
                        ? l.calRequired
                        : l.calOptional,
                  ),
                ),
                IconButton(
                  tooltip: l.calRemove,
                  icon: const Icon(AppIcons.close),
                  onPressed: () {
                    setState(() => _attendees.remove(a));
                    _changed();
                  },
                ),
              ],
            ),
          ),
        Wrap(
          spacing: Space.sm,
          children: [
            ActionChip(
              key: const ValueKey('meeting-add-colleague'),
              avatar: const Icon(AppIcons.personAddAlt, size: 18),
              label: Text(l.calAddColleague),
              onPressed: _directory == null ? null : _pickPeople,
            ),
            ActionChip(
              key: const ValueKey('meeting-add-team'),
              avatar: const Icon(AppIcons.people, size: 18),
              label: Text(l.calAddTeam),
              onPressed: (_directory?.teams.isEmpty ?? true)
                  ? null
                  : _pickTeams,
            ),
            if (_contacts.isNotEmpty)
              ActionChip(
                key: const ValueKey('meeting-add-contact'),
                avatar: const Icon(AppIcons.person, size: 18),
                label: Text(l.calAddContact),
                onPressed: _pickContacts,
              ),
            ActionChip(
              key: const ValueKey('meeting-add-email'),
              avatar: const Icon(AppIcons.mail, size: 18),
              label: Text(l.calAddEmail),
              onPressed: _addEmail,
            ),
          ],
        ),
      ],
    );
  }
}

/// A searchable multi-choice list; returns the chosen ids, or null when cancelled.
Future<Set<String>?> _pickMany(
  BuildContext context, {
  required String title,
  required List<(String, String)> options,
  required Set<String> selected,
}) {
  return showDialog<Set<String>>(
    context: context,
    builder: (_) =>
        _PickMany(title: title, options: options, selected: selected),
  );
}

class _PickMany extends StatefulWidget {
  const _PickMany({
    required this.title,
    required this.options,
    required this.selected,
  });
  final String title;
  final List<(String, String)> options;
  final Set<String> selected;

  @override
  State<_PickMany> createState() => _PickManyState();
}

class _PickManyState extends State<_PickMany> {
  late final Set<String> _sel = {...widget.selected};
  String _q = '';

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final shown = [
      for (final o in widget.options)
        if (o.$2.toLowerCase().contains(_q.toLowerCase())) o,
    ];
    return AlertDialog(
      title: Text(widget.title),
      content: SizedBox(
        width: 360,
        height: 420,
        child: Column(
          children: [
            TextField(
              key: const ValueKey('pick-search'),
              decoration: const InputDecoration(
                prefixIcon: Icon(AppIcons.search),
              ),
              onChanged: (v) => setState(() => _q = v),
            ),
            Expanded(
              child: ListView(
                children: [
                  for (final o in shown)
                    CheckboxListTile(
                      key: ValueKey('pick-${o.$1}'),
                      dense: true,
                      title: Text(o.$2),
                      value: _sel.contains(o.$1),
                      onChanged: (v) => setState(
                        () => v == true ? _sel.add(o.$1) : _sel.remove(o.$1),
                      ),
                    ),
                ],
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
          key: const ValueKey('pick-done'),
          onPressed: () => Navigator.pop(context, _sel),
          child: Text(l.calSave),
        ),
      ],
    );
  }
}
