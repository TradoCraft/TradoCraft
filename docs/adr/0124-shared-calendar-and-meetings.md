# 0124 — Shared calendar and meetings

**Status:** Accepted (API, reminders). The screens (Flutter and web) follow in a later change.
Builds on [ADR 0086](0086-generic-chatter-and-activities.md) (activities and chatter),
[ADR 0061](0061-todo-items.md) (reminders by mail), [ADR 0015](0015-repairs-field-service-and-photos.md)
(field jobs) and the planning board ([ADR 0001](0001-modular-monolith.md): one crate per schema).

**Context.** Activities on records have a due date and no time, and a field job has a start and an
end but belongs to a technician's board. Nothing lets people agree on a time: there is no meeting
with invitees, no way to see a colleague's day, no free/busy, no reminder shortly before. A CRM that
sells and services needs one place where "when" lives: meetings with customers and colleagues, next
to the jobs and absences that already take people's time. Invitations by e-mail with an iCalendar
file, the sync with Microsoft 365 and Google, and a feed for other calendar programs are planned
(ADR 0126 onwards); this change stores what those need (UID, SEQUENCE, attendee answers, zone) so
they add to the schema and do not reshape it.

**Decision.**

1. **A module of its own.** `crates/calendar` owns the `calendar` schema: `events`, `attendees`,
   `exceptions`, `user_settings`, `sent_reminders`. It reads other modules only through their public
   functions: `tradocraft_fieldservice::agenda_jobs`, `tradocraft_planning::agenda_absences`,
   `tradocraft_chatter::{open_activities, claim_activities_to_remind, log}`,
   `tradocraft_helpdesk::teams::{team_member_ids, teams_with_members, ticket_label}` and
   `tradocraft_core::time_zone`. Module `calendar` (code `calendar`, switchable per company and per
   user) owns permissions `calendar.read` (look: own and colleagues' agendas, free/busy, settings)
   and `calendar.write` (create, change and cancel one's own meetings, answer invitations). Every
   role has `calendar.read` except the service accounts; every role but the read-only viewer has
   `calendar.write`.
2. **Time zones.** `core.companies.time_zone` (default `Europe/Brussels`) and an optional
   `core.users.time_zone`; the user's own zone, else the company's, else the default, is *effective*.
   A meeting has its own `time_zone`, the zone it is planned and repeats in (default: the creator's
   effective zone). Instants are stored as `timestamptz`.
3. **Meetings.** A meeting has a title, description, place, an `http(s)` link for an online meeting,
   `starts_at`/`ends_at`, `all_day`, an organizer (the creator; only the organizer changes or
   cancels), `visibility` `public` | `private`, `status` `confirmed` | `cancelled`, an optional link
   to a record and an iCalendar `uid` and `sequence`. An **all-day** meeting is given as first and
   last day and stored from local midnight to local midnight after the last day (end exclusive);
   the API returns both the instants and `start_date`/`end_date`. A timed meeting ends after it
   starts; no occurrence lasts more than 366 days. Cancelling keeps the row (status `cancelled`,
   `sequence` + 1) so that a cancellation can be sent later; it is idempotent. Creating is idempotent
   through `client_id`, per creator. Times given as instants are kept as given (only dates and
   changed local times are read in the meeting's zone). `sequence` goes up when the time, the rule,
   the place or the zone changes.
4. **Attendees.** Each is exactly one of a colleague (`user_id`: an active, non-service member of
   the company), a customer contact (`contact_id`) or a free e-mail address (`email`, lower case),
   with a `role` `required` | `optional` and a `response` `needs_action` | `accepted` | `declined` |
   `tentative`. The organizer is always an attendee and has accepted. A whole helpdesk team can be
   invited at once (`team_ids` becomes its members). A colleague answers for themselves with `POST
   /calendar/events/{id}/respond`; a change of time or rule starts the answers over. Colleagues who
   decline leave their agenda and no longer block free/busy.
5. **Recurrence.** `rrule` holds the RRULE value without DTSTART (`FREQ=WEEKLY;BYDAY=MO;COUNT=10`),
   checked on write with the `rrule` crate and **expanded on read** inside the requested window, in
   the meeting's zone, so "every Monday 09:00" stays 09:00 local time across a clock change. An
   occurrence is as long, in local wall-clock time, as the first one, so an all-day occurrence is
   still a local day long on the day the clocks change. One expansion returns at most 1000
   occurrences that overlap the window and says when it was cut (`truncated`). A weekly rule with
   `BYDAY` must include the weekday the meeting starts on in its zone (422 otherwise), so a client
   that picks the days in another zone cannot silently shift the series by a day. Editing one
   occurrence never brings back one that was cancelled. Differences of single occurrences are
   `calendar.exceptions` keyed on the occurrence's original start (`recurrence_id`): cancelled, or
   moved/edited (own times, title, description, place, link). Changes and cancellations take a
   `scope`: `this` (an exception), `following` (this and later ones: the old series is ended with
   `UNTIL` just before, a new meeting with a new UID starts at the occurrence and takes the
   exceptions from there on unless it moved; a `COUNT` is shared out) and `all` (default; with
   `occurrence`, the times given are those of that occurrence and the whole series shifts by the
   difference; a change of time or rule drops the series' exceptions). `occurrence` must be one of
   the rule's own starts.
6. **Private meetings.** A private meeting is visible in full only to its organizer and attendees.
   Everyone else gets 404 for it and sees, on the agenda of an attendee, a block of kind `busy`
   titled "Busy" without place, link, record or id; its `key` is made of the person and the times,
   so the same meeting cannot be recognised across agendas. Free/busy counts it. A private meeting
   writes no chatter message on its record (point 9).
7. **The agenda.** `GET /calendar/agenda?from&to&users&teams` (`users` and `teams` are
   comma-separated ids; default the caller; at most 50 people and 100 days) returns one list of
   read-only items on the agendas of those people: meetings (kind `meeting` or `busy`), and, only
   when the caller has the source module's read permission and the module is enabled for them:
   field jobs (`field.read`; a technician only their own jobs, as in the field module), open
   activities on their due date as all-day items (the read permission of the activity's record
   kind) and absences (`planning.read`). Each item names whose agenda it is on, its source and a
   link (`link_kind`, `link_id`, `link_location`), left out when the caller may not read it.
   Any user with `calendar.read` may look at any colleague's agenda.
8. **Free/busy.** `GET /calendar/free-busy?users&teams&from&to&exclude_event` returns, per person,
   merged blocks of time that are taken by meetings (not declined), field jobs and absences. It says
   only *that* someone is busy, never why, so it includes every job and absence regardless of the
   caller's rights. The planning board's conflict check (`planning::conflicts`) is about a job's
   technician, working hours, skills and travel buffer; it does not fit a meeting and is not reused.
   A client shows a conflict hint by asking for the proposed window and the people, with
   `exclude_event` while editing. When the window holds more than one answer can carry (the
   meeting expansion or a source was cut), it answers 422 rather than an incomplete list whose
   gaps would read as free time. The agenda instead sets `truncated`, also when a field-job,
   activity or absence source returned its maximum. Absences are the absent person's days in
   their own zone, in the agenda as in free/busy.
9. **Records.** A meeting can be about a customer, opportunity, quotation, order or ticket. The
   caller needs the read permission of that kind and the record must exist in the company (404
   otherwise). The link is returned to people who may read that kind; others see the meeting
   without it, in the API and in the mails. For kinds that have a chatter, creating, moving and
   cancelling write a system message (`meeting_scheduled`, `meeting_rescheduled`,
   `meeting_cancelled`, with the title as `to`/`from` and the time as body), also for one occurrence
   (`this`) and for the rest of a series (`following`); not for a private meeting, whose title the
   record's readers may not see. A ticket has no chatter, so nothing is logged for it.
10. **Mail.** Colleagues who are invited, whose meeting changes (time, rule, title, place or link),
    who are added or removed, or whose meeting is cancelled get a plain-text mail in their language
    (nl, fr, de, es, en) with the time in their own zone, unless they switched it off in their
    calendar settings (`email_notifications`); nobody is mailed about what they did themselves.
    Contacts and free addresses get an iCalendar invitation instead (ADR 0126). The worker's new step
    `calendar::send_due_reminders` (a) mails each person `reminder_minutes` (15 until they choose;
    empty switches it off; 0 to 10080; 0 means at the start, up to ten minutes late) before each
    occurrence, with its own title, place and link when that occurrence was changed, once per person and occurrence
    (`sent_reminders`, written in the transaction of the mail), not to someone who declined and not
    for all-day meetings; (b) sends the **activity reminder** ADR 0086 listed as not yet: one digest
    per person with the open activities assigned to them that are due today (in their zone) or
    overdue, each activity once (`chatter.activities.reminded_at`, cleared when its due date or
    assignee changes), unless `activity_reminders` is off. Only activities on records the person
    may still read are claimed and mailed; the others stay unmarked and never take a place in the
    batch. Only the outbox is written; the outbox
    policy of ADR 0048 decides whether anything leaves the building.
11. **Settings and directory.** `GET/PUT /calendar/settings` (own zone, reminder lead time, mail
    switches), `PUT /calendar/company-time-zone` (`users.admin`) and `GET /calendar/directory`
    (colleagues with their zone, and teams with their members, without e-mail addresses) feed the
    screens' attendee picker.
12. **Audit.** Creating, changing (with scope), splitting, cancelling and answering write
    `calendar_event` events; settings and the company zone write their own.

**Consequences.** A meeting is a first-class object that other views can show without copying: the
agenda is computed from its sources on every read, so a job moved on the planning board or an
absence added moves on the calendar at once. Recurrence costs an expansion per request and per
reminder pass, bounded by the window, the cap and one pass per worker interval. A repeating
meeting has one set of attendees and answers for the whole series, not per occurrence. The
`UNTIL` of a split series is a UTC instant one second before the split. Because the reminder pass
reads every recurring confirmed meeting, series that ended long ago stay in that scan until a
cleanup exists. Private meetings are a presentation rule, not a secret from the database or the
audit trail.

**Delivered.** Migration `20270402000001_calendar.sql`; the crate with its pure recurrence code and
tests; routes `/calendar/events` (list, create), `/calendar/events/{id}` (get, patch, cancel),
`/calendar/events/{id}/respond`, `/calendar/agenda`, `/calendar/free-busy`, `/calendar/settings`,
`/calendar/company-time-zone`, `/calendar/directory`; the worker step; integration tests; the
anonymizer rules for titles, descriptions, places, links and attendee addresses.

**Delivered (screens).** Flutter: `app/lib/framework/views/calendar/` (day, week and month views built
in-house), `app/lib/features/calendar/` (page, meeting form with the attendee picker and free/busy
hint, meeting detail with answers, scope prompt, settings, repository), the route and menu entry,
"Plan meeting" in the chatter panel and on tickets. Web: `crates/web-ui/src/pages/calendar/` (week
grid and list, meeting form, detail with answers, settings), the navigation entry and the
hand-written DTOs in `crates/api-client/src/calendar.rs`. Both show times in the zone of the
device.

**Delivered later.** Invitations and replies by e-mail with an iCalendar file to contacts and
outside addresses (and to colleagues who ask for them), and the feed of a user's calendar:
[ADR 0126](0126-calendar-invitations-replies-and-feed.md). The sync with Microsoft 365 calendars:
[ADR 0128](0128-calendar-sync-with-microsoft-365.md); with Google calendars:
[ADR 0130](0130-calendar-sync-with-google.md). The screens in the person's zone, a zone picker and
dragging a meeting to a new time: [ADR 0131](0131-calendar-screens-in-the-own-zone.md). Working
hours in the free/busy answer and suggesting a free time:
[ADR 0136](0136-calendar-working-hours-and-free-times.md). Rooms and resources booked with a meeting:
[ADR 0137](0137-calendar-rooms-and-resources.md).

**Not yet.**
- Answers per occurrence of a series, attachments on a meeting, reminders for all-day meetings, changing the
  organizer, and archiving ended series.
