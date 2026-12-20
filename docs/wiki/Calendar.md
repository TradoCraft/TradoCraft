# Calendar and meetings

**Purpose:** plan meetings with colleagues and customers, see what is on a colleague's day, answer
invitations, and get a reminder shortly before. Back to the [[User-Guide]]. In the app, the calendar
screens come with a later release; this page describes what the server does and what an
administrator can set. See [[Mail-and-Mailboxes]] for how mail leaves the system.

**Who can do it:**

| Task | Permission | Roles that have it |
|---|---|---|
| Look at calendars, free/busy, change one's own settings | `calendar.read` | every role except the service accounts, including the read-only viewer |
| Create, change and cancel one's own meetings, answer invitations | `calendar.write` | every role except the viewer and the service accounts |
| Set the company's time zone | `users.admin` | admin |

The module **Calendar** (`calendar`) can be switched off for the company or for a single user.

## Meetings

A meeting has a title, time, place, an optional link to an online meeting (`http://` or `https://`),
a description, and invited people. It can be **public** (every colleague with calendar access sees
it in full) or **private** (only the organizer and the people invited see it; everybody else sees a
"Busy" block on the invited people's agendas and nothing else).

Invited people are colleagues, contacts of a customer, or e-mail addresses of outside people. Each
is **required** or **optional** and answers **accepted**, **declined** or **tentative**. The
organizer has accepted. A whole helpdesk team can be invited at once; its members are added one by
one. Only the organizer changes or cancels a meeting. A cancelled meeting stays on record, marked
cancelled, and disappears from the agendas.

A meeting can be about a customer, opportunity, quotation, order or ticket. People who may read that
record see the link. For customers, opportunities, quotations and orders a message "meeting
scheduled" or "meeting cancelled" appears in the chatter of the record.

All-day meetings run over whole days. A meeting is planned in a time zone; the time shown to a person
is in their own zone.

## Repeating meetings

A meeting can repeat (daily, weekly, monthly, with an end date or a number of times). Times stay the
same on the clock when the clocks change: "every Monday at 09:00" stays at 09:00. When you change or
cancel a repeating meeting you choose what it is for:

- **This meeting only**: one occurrence changes or is cancelled; the rest are unchanged.
- **This and the following**: the series is cut at this occurrence and the later part becomes a new
  series with the change.
- **All meetings**: the whole series changes. A change of time or of the repeat rule starts the
  invitees' answers over and drops changes made to single occurrences.

## The agenda

The agenda shows, for the people you pick (yourself, colleagues, or a whole team), the meetings
together with what the other parts of the system already know:

| Item | Shown when |
|---|---|
| Meetings | always (private ones of others as "Busy") |
| Field jobs with a planned time | you can read field jobs (a technician sees their own jobs only) |
| Open activities, on their due date | you can read the record the activity is on |
| Absences | you can read the planning board |

These items cannot be changed from the calendar; each links to where it can. Anyone with calendar
access can look at a colleague's agenda.

**Free/busy** shows only when somebody is busy because of a meeting they accepted or have not
answered, a field job or an absence. It never says why.

## Mail and reminders

- Colleagues who are invited, whose meeting changes in time, place, title or link, or whose meeting is
  cancelled, receive a mail in their own language (Dutch, French, German, Spanish or English). This
  can be switched off per person in the calendar settings. Contacts and outside e-mail addresses
  receive an invitation in a later release.
- A **reminder** is mailed 15 minutes before a meeting starts (a person can choose 0 minutes to a
  week, or switch it off). It is sent once for each occurrence, not to someone who declined, and not
  for all-day meetings.
- A **reminder for activities**: one mail with the open activities assigned to you that are due today
  or overdue, once per activity. It can be switched off in the calendar settings.

Reminders are sent by the worker; make sure it runs ([[Audit-Trail-and-Worker-Health]]). Outside a
live environment mail is written to files and not sent ([[Environments-and-Testing]]).

## Time zones

Every company has a time zone (**Europe/Brussels** until an administrator changes it); every person may
set their own, which then applies to what they see and to "today" for their activity reminders. A
meeting is planned in the zone of the person who creates it unless another is chosen.

## For integrators

The calendar is served under `/api/v1/calendar/...` and described in `api/openapi.json`: events
(list, create, read, change with `scope=this|following|all` and `occurrence`, cancel, respond),
`agenda`, `free-busy`, `settings`, `company-time-zone` and `directory`. A repeat rule is the RRULE
value of RFC 5545 without DTSTART, for example `FREQ=WEEKLY;BYDAY=MO,WE;COUNT=10`. Each meeting has an
iCalendar `uid` and a `sequence` for the invitations and sync that follow. The design is in
[ADR 0123](../adr/0123-shared-calendar-and-meetings.md).
