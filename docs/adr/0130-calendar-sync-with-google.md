# 0130 — Meetings in the organizer's Google calendar

**Status:** Accepted (implemented).
Builds on [ADR 0128](0128-calendar-sync-with-microsoft-365.md) (the same sync for Microsoft 365,
whose rules this one follows unless said otherwise), [ADR 0126](0126-calendar-invitations-replies-and-feed.md)
(the seam for a provider) and [ADR 0048](0048-environment-clones-and-outbound-safety.md) (what may
leave a test environment).

**Context.** Companies on Google Workspace want what ADR 0128 gives Exchange Online: the meeting in
the organizer's own Google calendar, invitations from the organizer, answers collected by Google.
Google's Calendar API differs from Graph in ways that make the sync simpler (the client chooses the
event id, RRULE is taken as it is, one occurrence is found by its original start) and in one way
that makes it harder (an answer carries no time).

**Decision.**

1. **One service account per company.** An administrator connects the company once (`PUT
   /calendar/google-connection`, `users.admin`): the service account's address and `secret_ref`.
   The worker reads the account's key (the JSON key file Google gives, or its PEM private key) from
   `MAILBOX_SECRET_<secret_ref>`, only for the company named in `MAILBOX_BIND_<secret_ref>`; the
   database holds no secret. The Google Calendar API is turned on in the account's Cloud project,
   and a Workspace administrator grants the account domain-wide delegation
   for the scope `https://www.googleapis.com/auth/calendar.events`; the worker then acts as each
   organizer (a JWT with `sub` = the organizer's address, signed RS256, exchanged at Google's token
   endpoint). Personal Gmail accounts are not covered: they cannot delegate, and per-person
   consent would put refresh tokens in the database.
2. **A person opts in** (`calendar.user_settings.google_sync`), only while the connection is in
   force, for the calendar of their e-mail address in TradoCraft (`core.users.email`). A person
   syncs with one provider: switching on Google while Microsoft 365 is on (or the other way round)
   is refused (422), and the database holds to it too (`user_settings_one_calendar_check`).
3. **Decided when the meeting is made.** `synced_to = 'google'`, as in ADR 0128, point 3. Google
   repeats every rule the calendar accepts, so no meeting is turned away for its repetition, and no
   occurrence move is refused. The connection is read under a share lock for the decision, held
   until the meeting is saved, so switching the connection off or removing it waits for the
   meeting and then gives it back to iCalendar mail.
4. **Google invites.** `provider_sends_invitations` answers yes for a meeting synced to Google, as
   for Exchange (ADR 0128, point 4): one handed to Google stays Google's, its changes wait while
   the connection is off, and one never handed over goes back to iCalendar mail. The connection
   cannot be removed while a meeting handed to Google is still to come; another service account
   or key can be used at any time (Google holds the meeting in the organizer's calendar, which any
   account the Workspace delegates to can reach; one it does not delegate to fails to sign in).
5. **The worker writes.** Live environments only, one worker per company, a share lock on the
   connection per meeting and status per generation, as in ADR 0128, point 6. Differences:
   - The event id is chosen by TradoCraft: the meeting's UUID in hex (Google allows the letters
     a to v and digits), with `v<n>` appended for the n-th create. A create tried again after a
     lost answer gets 409 and counts as done; a cancel needs no create first, since the id is
     known.
   - Every write passes `sendUpdates=all`, so Google mails the attendees.
   - The series carries `RRULE:` with `UNTIL` in UTC (a date for an all-day meeting), as the
     iCalendar file does; times are wall-clock times with their UTC offset (so the hour that comes
     twice when the clocks go back is told apart) and the IANA zone the series repeats in.
   - A changed or cancelled occurrence is found with `instances?originalStart=`, then patched or
     deleted; its id is remembered.
   - A meeting deleted in Google is kept by Google as cancelled: the next change writes
     `status: confirmed` with it and so brings it back. One gone for good (404 or 410) is created
     again under the next id.
   - A cancelled meeting is deleted (`DELETE`, which tells the attendees); one already gone counts
     as cancelled.
6. **Answers come back** every ten minutes per meeting, once its current version is written, as
   in ADR 0128, point 7. Google gives no time with an answer, so the worker keeps what Google said
   last for each attendee (`google_events.answers_seen`) and records only an answer that changed
   in Google since then, with the event's `updated` time (never later than now), and only if that
   is newer than the answer on record (`by: google`). A new time or rule resets the answers in
   TradoCraft and empties `answers_seen`, so the next read takes every answer Google gives as new.
   A read that fails keeps its error (`answers_error`) until one works.
7. **Status** and **one way** as in ADR 0128, points 8 and 9, except that a pass in which Google
   was not asked anything leaves the status as it was: the account signs in as each organizer, so
   only a meeting written or read shows that the delegation works.

**Consequences.** Companies on Google Workspace get the same behaviour as those on Exchange
Online. A service account with domain-wide delegation can write every calendar of the Workspace;
the wiki says so and how to keep the account's key out of reach. Google's handling of client
event ids, `originalStart` and the restoring of a deleted event by `status: confirmed` was checked
against the documentation, not against a real Workspace. A test environment never writes to real
calendars (live only, and a clone switches the connection off).

**Delivered.** Migration `20270409000001_calendar_google.sql`; `crates/calendar/src/google/`
(the connection endpoints and the decision, the Calendar API calls with the service-account
sign-in, the mapping with tests, the worker pass); the worker step; the settings switch and the
administrator's connection section in the Flutter app and the web UI in five languages; the
hand-written API client; integration tests in `apps/api/tests/calendar_google.rs` against a
stand-in for Google; the clone switches the connection off and the anonymizer replaces the
calendar addresses.

**Not yet.**
- Reading changes made in Google back: delivered in part in
  [ADR 0138](0138-calendar-changes-read-back.md), by the periodic read.
- Personal Gmail calendars (per-person OAuth consent).
- Google Meet links created with the event.
