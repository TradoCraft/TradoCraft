import 'dart:convert';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:intl/intl.dart';
import 'package:material_ui/material_ui.dart';

import '../../app/api.dart';
import '../../core/theme/tokens.dart';
import '../../l10n/l10n.dart';
import '../../shared/app_icons.dart';
import 'calendar_repository.dart';
import 'calendar_zone.dart';
import 'meeting_dialog.dart';
import 'scope_dialog.dart';
import '../tutorial/targets.dart';

/// Shows one meeting (an occurrence of a series when [occurrence] is set) with the answers of
/// the invited people, the buttons to answer it and, for the organizer, to change or cancel it.
/// Returns true when something changed, so the calendar reloads: also when the dialog was
/// dismissed (barrier, back) after an answer was saved.
Future<bool> showMeetingDetail(
  BuildContext context, {
  required String eventId,
  DateTime? occurrence,
  bool canWrite = true,
}) async {
  var mutated = false;
  final changed = await showDialog<bool>(
    context: context,
    builder: (_) => MeetingDetailDialog(
      eventId: eventId,
      occurrence: occurrence,
      canWrite: canWrite,
      onChanged: () => mutated = true,
    ),
  );
  return changed == true || mutated;
}

String responseLabel(AppLocalizations l, AttendeeResponse r) => switch (r) {
  AttendeeResponse.accepted => l.calRespAccepted,
  AttendeeResponse.declined => l.calRespDeclined,
  AttendeeResponse.tentative => l.calRespTentative,
  _ => l.calRespNeedsAction,
};

IconData responseIcon(AttendeeResponse r) => switch (r) {
  AttendeeResponse.accepted => AppIcons.checkCircle,
  AttendeeResponse.declined => AppIcons.close,
  AttendeeResponse.tentative => AppIcons.help,
  _ => AppIcons.schedule,
};

class MeetingDetailDialog extends ConsumerStatefulWidget {
  const MeetingDetailDialog({
    super.key,
    required this.eventId,
    this.occurrence,
    this.canWrite = true,
    this.onChanged,
  });
  final String eventId;
  final DateTime? occurrence;
  final bool canWrite;

  /// Called when a change was saved, whether or not the dialog is still open by then.
  final VoidCallback? onChanged;

  @override
  ConsumerState<MeetingDetailDialog> createState() => _MeetingDetailState();
}

class _MeetingDetailState extends ConsumerState<MeetingDetailDialog> {
  CalendarEvent? _event;
  Object? _error;
  bool _busy = false;
  bool _changed = false;

  CalendarRepository get _repo => ref.read(calendarRepositoryProvider);

  @override
  void initState() {
    super.initState();
    _load();
  }

  Future<void> _load() async {
    try {
      final e = await _repo.event(
        widget.eventId,
        occurrence: widget.occurrence,
      );
      if (mounted) setState(() => _event = e);
    } catch (e) {
      if (mounted) setState(() => _error = e);
    }
  }

  Future<void> _respond(AttendeeResponse r) async {
    final notify = widget.onChanged;
    final repo = _repo;
    setState(() => _busy = true);
    try {
      final master = await repo.respond(widget.eventId, r);
      _changed = true;
      notify?.call();
      // The answer comes back as the series; show the occurrence that was opened again, with
      // its own date and details and the new answers.
      CalendarEvent shown = master;
      if (widget.occurrence != null) {
        try {
          shown = await repo.event(
            widget.eventId,
            occurrence: widget.occurrence,
          );
        } catch (_) {
          // The answer is saved even if this reload fails: keep the occurrence shown, with
          // the answers of the series.
          final before = _event;
          shown = before == null ? master : withAnswersOf(before, master);
        }
      }
      if (!mounted) return;
      setState(() {
        _event = shown;
        _busy = false;
      });
      ScaffoldMessenger.maybeOf(context)
          ?.showSnackBar(SnackBar(content: Text(context.l10n.calAnswered)));
    } catch (e) {
      if (!mounted) return;
      setState(() => _busy = false);
      ScaffoldMessenger.maybeOf(context)
          ?.showSnackBar(SnackBar(content: Text(errorMessage(e))));
    }
  }

  Future<void> _edit() async {
    final ev = _event!;
    final saved = await showMeetingDialog(
      context,
      existing: ev,
      link: ev.recordKind == null || ev.recordId == null
          ? null
          : MeetingLink(
              kind: ev.recordKind!,
              id: ev.recordId!,
              label: ev.recordLabel ?? '',
            ),
    );
    if (saved != null && mounted) Navigator.pop(context, true);
  }

  Future<void> _cancel() async {
    final l = context.l10n;
    final ev = _event!;
    RecurrenceScope? scope;
    DateTime? occurrence;
    if (ev.rrule != null) {
      scope = await askRecurrenceScope(context, cancel: true);
      if (scope == null || !mounted) return;
      occurrence = ev.recurrenceId ?? ev.startsAt;
    } else {
      final ok = await showDialog<bool>(
        context: context,
        builder: (ctx) => AlertDialog(
          content: Text(l.calCancelConfirm(ev.title)),
          actions: [
            TextButton(
              onPressed: () => Navigator.pop(ctx, false),
              child: Text(l.calKeep),
            ),
            FilledButton(
              key: const ValueKey('meeting-cancel-confirm'),
              onPressed: () => Navigator.pop(ctx, true),
              child: Text(l.calCancelMeeting),
            ),
          ],
        ),
      );
      if (ok != true || !mounted) return;
    }
    setState(() => _busy = true);
    try {
      final notify = widget.onChanged;
      await _repo.cancel(ev.id, scope: scope, occurrence: occurrence);
      notify?.call();
      if (!mounted) return;
      ScaffoldMessenger.maybeOf(context)
          ?.showSnackBar(SnackBar(content: Text(l.calCancelled)));
      Navigator.pop(context, true);
    } catch (e) {
      if (!mounted) return;
      setState(() => _busy = false);
      ScaffoldMessenger.maybeOf(context)
          ?.showSnackBar(SnackBar(content: Text(errorMessage(e))));
    }
  }

  /// When the meeting is, in the zone of the calendar screens; a timed meeting planned in
  /// another zone also shows its times there.
  String _when(BuildContext context, CalendarEvent e) {
    final zone = ref.watch(calendarZoneProvider).value ?? CalendarZone.device;
    final shown = _span(context, e, zone);
    if (e.allDay || e.timeZone == zone.name) return shown;
    final own = CalendarZone.named(e.timeZone);
    // Also against the device's zone (no name): only when its clock reads differently.
    if (own.name == null ||
        (own.wall(e.startsAt) == zone.wall(e.startsAt) &&
            own.wall(e.endsAt) == zone.wall(e.endsAt))) {
      return shown;
    }
    final time = DateFormat.Hm(Localizations.localeOf(context).toString());
    return '$shown\n${e.timeZone}: ${time.format(own.wall(e.startsAt))} – '
        '${time.format(own.wall(e.endsAt))}';
  }

  String _span(BuildContext context, CalendarEvent e, CalendarZone zone) {
    final locale = Localizations.localeOf(context).toString();
    final day = DateFormat.yMMMEd(locale);
    final time = DateFormat.Hm(locale);
    if (e.allDay) {
      final s = e.startDate ?? zone.wall(e.startsAt);
      final en = e.endDate ?? s;
      final first = day.format(s);
      return s == en
          ? '$first · ${context.l10n.calAllDay}'
          : '$first – ${day.format(en)}';
    }
    final s = zone.wall(e.startsAt);
    final en = zone.wall(e.endsAt);
    final sameDay = s.year == en.year && s.month == en.month && s.day == en.day;
    return sameDay
        ? '${day.format(s)} · ${time.format(s)} – ${time.format(en)}'
        : '${day.format(s)} ${time.format(s)} – ${day.format(en)} ${time.format(en)}';
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final theme = Theme.of(context);
    final e = _event;
    // While an answer or a cancellation is being saved the dialog stays open, so its outcome
    // reaches the calendar.
    return PopScope(canPop: !_busy, child: _dialog(context, l, theme, e));
  }

  Widget _dialog(
    BuildContext context,
    AppLocalizations l,
    ThemeData theme,
    CalendarEvent? e,
  ) {
    return AlertDialog(
      title: Text(e?.title ?? ''),
      content: SizedBox(
        width: 480,
        child: e == null
            ? (_error != null
                  ? Text(errorMessage(_error!))
                  : const Center(
                      heightFactor: 2,
                      child: CircularProgressIndicator(),
                    ))
            : SingleChildScrollView(
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  mainAxisSize: MainAxisSize.min,
                  children: [
                    _row(
                      AppIcons.schedule,
                      _when(context, e),
                      key: 'detail-when',
                    ),
                    if (e.rrule != null)
                      _row(AppIcons.eventRepeat, l.calRepeating),
                    if (e.location.isNotEmpty) _row(AppIcons.place, e.location),
                    if (e.resources case final booked? when booked.isNotEmpty)
                      _row(
                        AppIcons.meetingRoom,
                        booked.map((r) => r.name).join(', '),
                        key: 'meeting-detail-resources',
                      ),
                    if (e.onlineUrl.isNotEmpty)
                      _row(AppIcons.link, '${l.calJoin}: ${e.onlineUrl}'),
                    if (e.visibility == MeetingVisibility.private)
                      _row(AppIcons.lock, l.calPrivate),
                    _row(AppIcons.person, l.calOrganizer(e.organizerName)),
                    if (e.description.isNotEmpty)
                      Padding(
                        padding: const EdgeInsets.only(top: Space.sm),
                        child: Text(e.description),
                      ),
                    if (e.recordLabel != null && e.recordLocation != null)
                      Padding(
                        padding: const EdgeInsets.only(top: Space.sm),
                        child: TextButton.icon(
                          key: const ValueKey('detail-open-record'),
                          icon: const Icon(AppIcons.link),
                          label: Text(l.calOpenRecord(e.recordLabel!)),
                          onPressed: () {
                            final loc = e.recordLocation!;
                            Navigator.pop(context, _changed);
                            context.push(loc);
                          },
                        ),
                      ),
                    const SizedBox(height: Space.md),
                    Text(l.calAttendees, style: theme.textTheme.titleSmall),
                    for (final a in e.attendees)
                      ListTile(
                        key: ValueKey('detail-att-${a.id}'),
                        dense: true,
                        contentPadding: EdgeInsets.zero,
                        leading: Icon(responseIcon(a.response)),
                        title: Text(
                          a.isOrganizer
                              ? '${a.displayName} (${l.calOrganizerShort})'
                              : a.displayName,
                        ),
                        subtitle: Text(
                          '${responseLabel(l, a.response)}'
                          '${a.role == AttendeeRole.optional ? ' · ${l.calOptional}' : ''}',
                        ),
                      ),
                    if (e.myResponse != null &&
                        widget.canWrite &&
                        !e.canEdit) ...[
                      const SizedBox(height: Space.sm),
                      Text(l.calYourAnswer, style: theme.textTheme.titleSmall),
                      Wrap(
                        spacing: Space.sm,
                        children: [
                          for (final r in const [
                            AttendeeResponse.accepted,
                            AttendeeResponse.tentative,
                            AttendeeResponse.declined,
                          ])
                            ChoiceChip(
                              key: ValueKey('respond-${r.json}'),
                              label: Text(switch (r) {
                                AttendeeResponse.accepted => l.calAccept,
                                AttendeeResponse.tentative => l.calTentative,
                                _ => l.calDecline,
                              }),
                              selected: e.myResponse == r,
                              onSelected: _busy ? null : (_) => _respond(r),
                            ),
                        ],
                      ),
                    ],
                  ],
                ),
              ),
      ),
      actions: [
        if (e != null &&
            e.canEdit &&
            widget.canWrite &&
            e.status != EventStatus.cancelled) ...[
          TextButton(
            key: const ValueKey('detail-cancel'),
            onPressed: _busy ? null : _cancel,
            child: Text(l.calCancelMeeting),
          ),
          TutorialTarget(
            id: 'meeting-edit',
            child: FilledButton(
              key: const ValueKey('detail-edit'),
              onPressed: _busy ? null : _edit,
              child: Text(l.calEdit),
            ),
          ),
        ],
        TextButton(
          key: const ValueKey('detail-close'),
          onPressed: _busy ? null : () => Navigator.pop(context, _changed),
          child: Text(l.calClose),
        ),
      ],
    );
  }

  Widget _row(IconData icon, String text, {String? key}) => Padding(
    padding: const EdgeInsets.symmetric(vertical: 3),
    child: Row(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Icon(icon, size: 18),
        const SizedBox(width: Space.sm),
        Expanded(child: Text(text, key: key == null ? null : ValueKey(key))),
      ],
    ),
  );
}

/// [occurrence] with the caller's answer and the attendees' answers of [master] (the series as
/// the server returns it after an answer): the occurrence keeps its own date and details.
@visibleForTesting
CalendarEvent withAnswersOf(CalendarEvent occurrence, CalendarEvent master) {
  Map<String, Object?> plain(CalendarEvent e) =>
      (jsonDecode(jsonEncode(e.toJson())) as Map).cast<String, Object?>();
  final from = plain(master);
  final json = plain(occurrence)
    ..remove('my_response')
    ..['attendees'] = from['attendees'];
  if (from['my_response'] != null) json['my_response'] = from['my_response'];
  return CalendarEvent.fromJson(json);
}
