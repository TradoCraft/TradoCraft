# 0128 — Meetings in the organizer's Microsoft 365 calendar

**Status:** Accepted (implemented).
Builds on [ADR 0124](0124-shared-calendar-and-meetings.md) (meetings),
[ADR 0126](0126-calendar-invitations-replies-and-feed.md) (iCalendar invitations and the seam for a
provider), [ADR 0054](0054-helpdesk-mailboxes.md) (Microsoft Graph with an application, secrets in
the worker's environment) and [ADR 0048](0048-environment-clones-and-outbound-safety.md) (what may
leave a test environment).

**Context.** With ADR 0126, a meeting reaches its invitees as an iCalendar mail from the company's
helpdesk address, and answers come back through that mailbox. Companies on Exchange Online want
their meetings in the organizer's own Outlook calendar: invitations from the organizer's mailbox,
answers collected by Exchange, and the meeting next to the rest of the person's week. ADR 0126
left a seam for this: `invites::send` asks whether a provider sends the invitations.

**Decision.**

1. **One application per company.** An administrator connects the company once (`PUT
   /calendar/microsoft-connection`, `users.admin`): the Entra tenant, the application (client) id,
   and `secret_ref`. As for a helpdesk mailbox, the database holds no secret: the worker reads
   `MAILBOX_SECRET_<secret_ref>` and only for the company named in `MAILBOX_BIND_<secret_ref>`, so
   one application can serve the helpdesk mailboxes and the calendars. The application needs the
   application permission `Calendars.ReadWrite`; an administrator can limit it to some mailboxes
   with an Exchange application access policy. The connection can be switched off or removed, and
   its secret can be replaced; its tenant cannot change to one that lacks a meeting Exchange
   invited for that is still to come, nor can the connection be removed while there is one (422),
   because another tenant could not change or cancel that meeting. When the tenant changes or the
   connection is removed, the meetings handed to it that are over leave the sync first (locked,
   so one moved into the future meanwhile stays and is counted), so a later change of one goes out
   as iCalendar mail. Each meeting keeps the tenant it was handed to
   (`calendar.microsoft_events.tenant_id`), and the worker does not write it through a connection
   to another tenant. Meetings handed over before the tenant was kept take the connection's
   tenant when the connection was not changed since, or when they are still to come; the others
   are over and leave the sync.
2. **A person opts in.** `calendar.user_settings.microsoft_sync`, off by default, and only while
   the connection is in force. The calendar is that of the person's e-mail address in TradoCraft (`core.users.email`); nobody can
   name another mailbox (the application could write to any).
3. **Decided when the meeting is made.** A meeting gets `calendar.events.synced_to = 'microsoft'`
   when it is created while its organizer syncs, the connection is in force and Exchange can repeat
   it exactly (point 5). The mark stays for the meeting's life, and the two parts of a series split
   "from this one on" keep it. A meeting made before the person switched on keeps its iCalendar
   mail, so nobody gets a second invitation for it from Exchange under another UID.
4. **Exchange invites.** `provider_sends_invitations` (ADR 0126, point 8) answers yes for a marked
   meeting: no iCalendar mail is queued for it. A marked meeting is handed to Exchange
   (`calendar.microsoft_events.submitted_at`) before its first create; from then on it stays
   Exchange's, since iCalendar mail under another UID could not update or cancel the invitation the
   attendees have. While the connection is switched off its changes wait, and they are written when
   it is on again. A marked meeting not yet handed over goes back to iCalendar mail when the
   connection is switched off or removed (its invitations go out then), or when it is changed while
   the connection is off. The plain notices
   to colleagues of ADR 0124 stay; a colleague who also gets the Outlook invitation can switch the
   notices off.
5. **Repetition Exchange can hold.** `microsoft/mapping.rs` turns the RRULE into Graph's
   `patternedRecurrence`: daily, weekly on weekdays, monthly on a day (1 to 28) or on the first to
   fourth or last weekday, yearly likewise, with an interval, a count, an end date or no end. Days
   29 to 31 are refused because Exchange moves them to the last day of a shorter month where RRULE
   skips the month; so are BYHOUR, several month days, a fifth weekday and the like. A meeting with
   such a rule is not marked; a change that would give a marked meeting such a rule is refused
   (422). A yearly rule on a day of the month needs its month. `UNTIL` becomes the date of the last start on or before it, in the meeting's zone.
   Times are written as wall-clock times in the meeting's IANA zone.
6. **The worker writes.** In a live environment only, `sync_microsoft` takes each company with a
   connection in force (one worker per company at a time, by an advisory lock), signs in with the
   client-credentials grant and, for each marked meeting whose `updated_at` is newer than what it
   last wrote (`calendar.microsoft_events.pushed_version`), creates the event (with the meeting's id
   as `transactionId`, so a create tried again after a lost answer finds the first), changes it, or
   cancels it (`/cancel`, which tells the attendees). A meeting deleted in Outlook (404 on a change)
   is made again, with the `transactionId` `<id>-<n>`; a cancel whose create answer was lost first
   finds the event by its `transactionId`. The worker holds a share lock on the connection row
   (with its `generation`, renewed when the tenant, application, secret or switch changes) around
   each meeting's write or read, so an administrator's change waits for the meeting in hand and the
   pass ends at the next one; the pass records its status only for the generation it started with.
   A series deleted in Outlook is also found missing when only an occurrence changed (its
   occurrences cannot be listed, or a remembered one is gone with it), and is made again then.
   Access tokens are kept per tenant, application and secret (by its hash). A changed or cancelled occurrence of a series
   is found among the series' instances by its original start, then changed or cancelled; what was
   written for each occurrence is remembered with the instance id, so it is written once. A change
   of the series' times or repetition makes Exchange rebuild the occurrences, so they are written
   again. Fingerprints of what was written avoid writing an unchanged meeting again. A failure is
   kept on the meeting and tried again after a wait that doubles up to six hours. No database
   transaction stays open while Graph answers.
7. **Answers come back.** Ten minutes after a meeting is first written, and every ten minutes while
   it is not over (a series as long as it exists), the worker reads the attendees' answers from the
   event and records each one that is newer than the answer on record (Graph's `status.time`), with
   the same audit entry and record chatter as an answer by mail (`by: microsoft`). Answers are read
   only once the meeting's latest version is written, and recorded only if it is still the latest,
   so an answer to the time before a change is not taken. The same answer given again later moves
   its time on. A read that fails is tried again after ten minutes, like the others.
8. **Status.** The connection shows the last pass without errors and the last error (a missing
   secret, a refused sign-in, a meeting Graph refused). While meetings wait to be tried again after
   a failure, a pass that does not try them still shows that they wait, with the last error.
9. **One way.** A meeting changed or deleted in Outlook is not read back; the next change in
   TradoCraft writes over it (and makes it again if it was deleted). An occurrence of a synced
   series cannot be moved onto or past the day of the occurrence before or after it, which Exchange
   refuses (422). Since [ADR 0138](0138-calendar-changes-read-back.md), the title, text, place and
   times of a meeting on its own are read back, and a meeting deleted in Outlook is cancelled.

**Consequences.** Invitations come from the organizer's own mailbox and land in their Outlook
calendar; answers no longer depend on the helpdesk mailbox. A test environment never writes to real
calendars (the worker skips the sync outside live, and a clone switches the connections off). An
application with `Calendars.ReadWrite` can write every calendar of the tenant unless an access
policy limits it; the ADR and the wiki say so. Exchange's own handling of the IANA zone names in
`dateTimeTimeZone` was checked against the documentation, not against a real tenant.

**Delivered.** Migration `20270406000001_calendar_microsoft.sql`; `crates/calendar/src/microsoft/`
(the connection endpoints and the decision, the Graph calls, the mapping with tests, the worker
pass); the worker step; the settings switch and the administrator's connection section in the
Flutter app and the web UI with texts in five languages; the hand-written API client; integration
tests in `apps/api/tests/calendar_microsoft.rs` against a stand-in for Graph; the clone switches
the connections off and the anonymizer replaces the mailbox addresses.

**Not yet.**
- Reading changes made in Outlook back: delivered in part in
  [ADR 0138](0138-calendar-changes-read-back.md), by the periodic read.
- Google calendars: delivered in [ADR 0130](0130-calendar-sync-with-google.md).
- A self-check of the connection from the screen (the helpdesk's `check-mailbox` has one).
- Teams meetings created with the event.
