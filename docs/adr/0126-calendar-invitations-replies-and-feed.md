# 0126 — Calendar invitations, replies by e-mail and the calendar feed

**Status:** Accepted (implemented).
Builds on [ADR 0124](0124-shared-calendar-and-meetings.md) (meetings, UID and SEQUENCE),
[ADR 0048](0048-environment-clones-and-outbound-safety.md) (the outbox and what may leave the building) and the
helpdesk's mail import.

**Context.** ADR 0124 lets colleagues plan meetings and mails them a plain-text notice. A customer
contact or an outside address invited to a meeting got nothing, an answer could only be given in
the app, and the meetings could not be seen in the calendar program people already use. Every
calendar program understands RFC 5545 (iCalendar) and the iTIP/iMIP mail conventions (RFC 5546,
6047): a mail with a `text/calendar; method=REQUEST` part is shown as an invitation with
accept/decline buttons, the program mails a `METHOD:REPLY` back to the organizer's address, and
`METHOD:CANCEL` removes the meeting. The same format, served over HTTPS, is a subscribable feed.
The sync with Microsoft 365 and Google calendars comes later and must be able to take over sending
without this design changing.

**Decision.**

1. **The file.** `crates/calendar/src/ical.rs` writes VCALENDAR text with the `icalendar` crate:
   `METHOD:REQUEST` or `CANCEL` (none for the feed), one VEVENT per meeting with `UID`,
   `SEQUENCE`, `DTSTAMP`, `DTSTART`/`DTEND` in the meeting's zone with a `VTIMEZONE` built from
   the tz database (standard and daylight rules with yearly `RRULE`s, one set per period in which
   the zone's rules stay the same, a replaced set ending with an `UNTIL`; for a series the years up
   to ten past now; UTC for UTC). A local time that happens twice means its first instant, so an
   instant in the repeated hour is written in UTC (not the start and end of a series, which must
   repeat in their zone). `VALUE=DATE`
   for all-day meetings (end exclusive), `SUMMARY`, `DESCRIPTION` (with the online link), `LOCATION`,
   `URL`, `CLASS`, `STATUS`, `ORGANIZER` and one `ATTENDEE` per invitee with `ROLE`, `PARTSTAT` and
   `RSVP=TRUE` (requests only). A series carries its `RRULE` (an `UNTIL` as a date for all-day
   meetings, a UTC instant otherwise), its cancelled occurrences as `EXDATE`, and each moved or
   edited occurrence as an extra VEVENT with the same UID and a `RECURRENCE-ID`.
2. **The organizer's address.** The address in `ORGANIZER` is the company's sending address: its
   default active helpdesk mailbox, else the company's e-mail address (`core::mail::system_sender`),
   with the organizer's name as `CN`. Calendar programs send answers to that address; a mailbox the
   helpdesk reads brings them back into the system (point 5): the default mailbox must fetch
   incoming mail, and without one, the worker's own IMAP account must receive the company
   address, or the answers arrive unread. The file falls back to the organizer's own address only
   when the company has neither; such a company has no address to send from, so the mail is not
   sent at all (as with every other system mail).
3. **The mail.** `core.mail_outbox` gains `calendar_part` and `calendar_method` (`REQUEST` |
   `CANCEL`, both or neither). `core::mail::enqueue_invite` queues one; the helpdesk mailer builds
   `multipart/mixed` → (`multipart/alternative` → text/plain + inline
   `text/calendar; method=…; charset=UTF-8`) + an `invite.ics` attachment. It goes through the
   outbox like every other mail, so the outbox policy and `MAIL_TRANSPORT=files` apply unchanged.
4. **Who gets an invitation, and when.** Contacts (their primary address) and free e-mail
   addresses always; colleagues only if they switched **Invite e-mails** on in their calendar
   settings (`calendar.user_settings.invite_mails`, default off; it also needs their mail switch on
   and `calendar.read`). Colleagues who did not keep the plain notice of ADR 0124; nobody gets
   both: both mails read the setting under a shared lock of the person's row, which a change of
   settings takes first. The text is in the person's language (a contact's own, else the customer's, else the
   company's default; nl, fr, de, es, en) with the time in the meeting's zone (a colleague's own
   zone). Sent: a `REQUEST` when a meeting is created; a `REQUEST` with the raised `SEQUENCE` when
   the time, place, title, link or rule changes (scope `all`, `this` and `following`; a split
   series sends the old series ended and the new one, as an invitation to people added with the
   split); a `REQUEST` to people added; a `CANCEL` to
   people removed; a `CANCEL` when the meeting is cancelled, and for one occurrence a `CANCEL` with
   its `RECURRENCE-ID`. A change of a single occurrence sends the series again with its override.
   The record a meeting is about is named only to colleagues who may read it.
5. **Answers by mail.** The helpdesk's mail import (`ingest`) looks for a `text/calendar` part
   with `METHOD:REPLY` before it makes a ticket (`InboundEmail::calendar_reply`; inbound attachments
   keep their MIME type). A reply goes to the calendar module through a handler the module
   registers at start-up (`helpdesk::set_calendar_reply_handler`, installed by the API and the
   worker), so the helpdesk does not depend on the calendar. The meeting is found by `UID` in the
   mailbox's company. The answer counts only when the `ATTENDEE` address is an invitee of that
   meeting (a colleague, a contact's address or a free address; not the organizer) and the mail's
   sender is that same invitee; it is ignored when the receiving mail server's topmost
   `Authentication-Results` says that sender failed (DMARC failed, or SPF failed without a passing
   DKIM signature; without that header nothing more can be checked), when its `SEQUENCE` is older
   than the meeting's (none counts as 0), when it answers a single occurrence, when the meeting is
   cancelled, when it is not accept, decline or tentative, or when it was written (`DTSTAMP`) no
   later than the answer on record, so answers arriving out of order or the same mail imported
   twice change nothing. The meeting is locked while the answer is applied, after or before an
   edit by the organizer, never in between. A counted answer sets `response` and `responded_at`
   (its `DTSTAMP`, at most now), writes the audit event
   `calendar_event responded` (`by: email`) and, for a meeting about a record with a chatter, a
   system message `meeting_answered`. No reply ever makes a ticket; a reply to an unknown UID is
   logged and dropped. `POST /helpdesk/inbound` answers `calendar_reply: true` and no ticket for
   it.
6. **The feed.** `GET /api/v1/calendar/feed/{token}.ics` serves, without a sign-in, the meetings
   of the token's owner from 30 days back to a year ahead: the ones they organize or are invited to
   and did not decline, confirmed only, with series, exceptions and full details, including their
   own private ones; other people's meetings never appear. A series whose moved occurrence falls
   in that window is included, and the limit of 2000 meetings counts only meetings with an
   occurrence in it (read in pages). It is a public route of the API and
   counts towards its per-address rate limit, is logged by route template (not by token), and
   checks the owner's account and `calendar.read` on every request, so a disabled user's feed
   stops. Tokens are `tcf_` plus 64 hex characters, stored only as their SHA-256 in
   `calendar.feed_tokens(user_id, company_id, token_hash, created_at, revoked_at, used_at)`, one
   active per user and company. `GET/POST/DELETE /calendar/feed-token` (with `calendar.read`)
   shows whether one exists and when it was made and last used, makes a new one (revoking the old;
   the link is returned once), and revokes it; each writes an audit event. Scrubbing credentials
   for a copied environment revokes all feed tokens.
7. **Screens.** The calendar settings (Flutter and web) have the Invite e-mails switch and a
   "Subscribe in your calendar app" section: make, renew or revoke the link, shown once with a copy
   button; a new link that arrives after the section closed is shown when it opens again, and a
   tap outside does not close the dialog while it is being made. The chatter shows
   `meeting_answered`.
8. **The sync seam.** `invites::send` asks `provider_sends_invitations(company, meeting)` before
   it sends anything. When the meeting is in the organizer's Microsoft 365 calendar, Exchange sends
   the invitations from the organizer's own mailbox and collects the answers, and this module stays
   quiet for that meeting ([ADR 0128](0128-calendar-sync-with-microsoft-365.md)).

**Consequences.** Outside invitees can accept or decline from their own calendar program, and their
answer shows in the meeting without anyone typing it over. Answers only come back when the company
has a helpdesk mailbox that the system reads; the wiki says so. Because the organizer in the file
is the company address, a recipient sees the company as the sender and the organizer by name.
Answers to a single occurrence are not stored (ADR 0124 keeps one answer per attendee for the whole
series). The feed is read by calendar programs on their own schedule (often hours), so a change can
take that long to show there; the link is a bearer secret: whoever has it can read the owner's
meetings until it is revoked.

**Rollout.** The API and the worker are upgraded together. A worker of an earlier release that
still sends from the outbox would send an invitation without its calendar part, and one that still
fetches mail would file an answer as a ticket; the answer is then kept on that ticket, and the
attendee's next answer is recorded. An e-mail file uploaded by hand ("import e-mail") never
records an answer: anyone who may import can write such a file, so answers count only from mail
fetched from the mail server.

**Delivered.** Migration `20270404000002_calendar_invites.sql`; `ical.rs` with tests (escaping and
line folding, VTIMEZONE for several zones, a weekly series across a clock change checked against
the `rrule` crate, exceptions, all-day dates, `UNTIL` forms, cancellations, the feed, replies from
two common calendar programs); the outbox columns and MIME structure with tests; sending on create,
change, add, remove and cancel; reply import; the feed and token endpoints; settings; the Flutter
and web screens and texts in five languages; the hand-written API client; integration tests in
`apps/api/tests/calendar_invites.rs`; the anonymizer clears the calendar parts of queued mail.

**Not yet.**
- Sync with Google calendars (Microsoft 365: [ADR 0128](0128-calendar-sync-with-microsoft-365.md)).
- Answers per occurrence, `COUNTER` (proposing another time) and `REFRESH` from invitees.
- Invitations for meetings of other organizers forwarded by attendees (`DELEGATED-TO`).
- A feed of a team or of a colleague's free/busy.
