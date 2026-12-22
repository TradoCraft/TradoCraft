# 0131 — Calendar screens in the person's zone, a zone picker, and moving a meeting by dragging

**Status:** Accepted (implemented).
Builds on [ADR 0124](0124-shared-calendar-and-meetings.md) (the calendar and its screens), whose
"not yet" listed these three.

**Context.** The calendar keeps a time zone for every person (or the company's for those without
one), plans meetings in a zone and writes reminder mails in the person's zone, but the screens
showed every time in the zone of the device. Someone whose laptop is set to another zone, or who
travels, saw other times on screen than in their mails; and a meeting planned at 09:00 in the
person's own zone could be typed as another time. The zones themselves were free text, so a typing
error was only caught by the server. And a meeting could only be moved through its form.

**Decision.**

1. **The screens show the zone of the calendar settings.** The app and the web interface read the
   settings (`effective_time_zone`: the person's own zone, else the company's) before they load the
   agenda, and show every time in it: the day and week grids, the month, the phone list, the
   meeting detail and the meeting form, the free/busy hint and the last day of a series. The week
   is that zone's week, "today" is that zone's today, and the agenda is asked for from midnight to
   midnight there. The toolbar names the zone ("Times in Europe/Brussels") and opens the settings.
   After the settings are saved, the screens follow the new zone. Only when the settings cannot be
   read, or name a zone the screen does not know, does the device's zone stand in.
2. **Clock times, not instants.** The screens work with the clock of that zone: in the app a
   `DateTime.utc` that holds the clock in its fields (a *wall time*), in the web interface a
   `NaiveDateTime`. They are converted to and from instants at the edges, with the IANA database
   of the `timezone` package (app) and `chrono-tz` (web). A clock time that comes twice when the
   clocks go back is the first of the two, and one that is skipped when they go forward is read
   with the offset from before the change, the same rule the server follows, so a time means the
   same on screen and on the server. The device's own clock changes no longer play a part.
3. **A meeting planned in another zone** shows its times in that zone too, under the times of the
   person ("Europe/Brussels: 16:00 – 17:00"), in the meeting detail.
4. **A zone is picked from a list.** The person's zone, the company's zone and a meeting's zone
   are chosen from the zones of the world (the `Area/City` names and `UTC`, not the old aliases),
   searchable by any part of the name, with the current offset from UTC. The person's own zone
   can be left to the company's. In the web interface the field suggests the zones as one types,
   and a name that is not in the list is refused before saving. A new meeting starts in the zone
   the screens show.
5. **Dragging a meeting moves it.** In the day and week grid the organizer picks up one of their
   own timed meetings (a long press in the app, a drag in the web interface) and drops it on another
   time or day of the shown week; it snaps to a quarter of an hour and keeps its length. For a
   series the usual question follows (this meeting, this and the following, all), and the change
   is the same `PATCH` the meeting form sends. A weekly series moved to other days takes its
   weekdays along: when a `PATCH` that only moves the times (as a drag sends it) moves the start
   of a series (or of its following part) by some days, the server shifts the rule's `BYDAY` by as
   many days, counted in the series' own zone, so every Monday dragged a day later becomes every
   Tuesday instead of a rule the new start breaks. A series that skips weeks (`INTERVAL` above 1)
   also shifts `WKST`, Monday when unnamed, so its meetings stay grouped in the same weeks, and
   an end given as `UNTIL` moves by the same span of wall-clock time, so the last meeting stays
   in the series (never before the moved last meeting, which matters for an end in the hour
   that repeats when the clocks go back). The meetings that were cancelled or changed on their
   own go along: each exception moves to the meeting with the same place in the moved series
   (the n-th meeting stays the n-th), so a cancelled meeting stays cancelled and a renamed one
   keeps its name, and one moved on its own keeps the time it was given. Dropping them, as a
   change of the series' times in the form does, would lose them without the question saying
   so. A meeting kept at its time keeps the reminders already sent for it: the receipts in
   `sent_reminders` name the occurrence by its recurrence id as well as its start, so they follow
   it to its new place in the series (and to the new series when the drag splits it), moved
   rather than copied, since the old place can now be another meeting's, and two meetings of
   one series at the same start are reminded each. A change of a series and a reminder pass do
   not overlap: the change holds a shared lock and the pass an exclusive one, so the pass cannot
   send for a meeting whose receipt has just moved, changes do not wait for each other, and a
   pass waits for a change under way instead of being skipped. A change that waited is still
   stamped later than one made meanwhile (`updated_at` is taken when the row is written, and
   always moves forward), so a calendar sync that wrote the other does not take it as done.
   Receipts from before name only a start: they cover every meeting at that start, since which
   one was reminded cannot be told. The drag is refused rather than
   lose a meeting: when the meetings up to the last exception, or up to an `UNTIL` end, are too
   many to count, and, for a series in a Microsoft 365 calendar, when a meeting moved on its
   own would end up on or past the day of a neighbour, which Exchange does not accept (the
   neighbours are found by their place in the series, however far away they are). The
   Microsoft 365 sync writes the cancelled meetings of a series before the moved ones, so a
   neighbour that is gone is gone in Exchange before a move that needs it, and sends a move that
   Exchange refuses for its neighbour again after the other moves, as long as that gets any
   further; both syncs leave a
   meeting changed between reading the series and reading its meetings to their next pass. A `PATCH` from the meeting form carries its other fields too and keeps the rule's weekdays: the
   form shows them, and the person may have kept them on purpose. Invitations,
   the chatter, reminders and the provider sync follow as for any other change. The agenda tells the screens which meetings the
   caller may move: `can_edit` on an agenda item is true for the organizer with `calendar.write`
   and never for a busy block. All-day meetings, other people's meetings, jobs, activities and
   absences cannot be dragged.

**Consequences.**

- Times on screen, in mails and in the agenda's days agree for everyone, whatever their device.
- The app carries the time-zone database (about 440 kB of data) and the web interface `chrono-tz`;
  both are updated with their packages.
- A drag that the server refuses shows the server's message, and the week is loaded again.
- `can_edit` is a new field of `AgendaItem`; older clients ignore it.

**Delivered.** `effective_time_zone` drives the screens in the app (`calendar_zone.dart`, the
calendar page, meeting form, detail and repeat rule) and the web interface (`pages/calendar/zone.rs`
and its callers); the zone pickers (`zone_picker.dart`, `ZoneInput`); dragging in the app's time grid
(`CalendarTimeGrid.onEntryMove`) and the web week grid, with the scope question for a series;
`AgendaItem.can_edit`; texts in five languages; widget, unit and API tests, and a browser test of the
web interface (`e2e/tests-leptos/calendar.spec.ts`).

**Not yet.**

- Dragging the end of a meeting to change its length, and dragging all-day meetings between days.
- Moving a meeting with the keyboard (the form stays the way to do it without a pointer).
- Dragging in the month view and on a phone's list.
