# Calendar and meetings

**Purpose:** plan meetings with colleagues and customers, see what is on a colleague's day, answer
invitations, and get a reminder shortly before. Back to the [[User-Guide]]. The calendar is in the app
under **Insight > Calendar** and in the web interface under **Calendar**; this page describes how to use it and what an
administrator can set. See [[Mail-and-Mailboxes]] for how mail leaves the system.

**Who can do it:**

| Task | Permission | Roles that have it |
|---|---|---|
| Look at calendars, free/busy, change one's own settings | `calendar.read` | every role except the service accounts, including the read-only viewer |
| Create, change and cancel one's own meetings, answer invitations | `calendar.write` | every role except the viewer and the service accounts |
| Set the company's time zone, the rooms and resources, and the connections to Microsoft 365 and Google | `users.admin` | admin |

The module **Calendar** (`calendar`) can be switched off for the company or for a single user.

## Using the calendar

**Views.** The app shows a **day**, a **week** or a **month**; the web interface shows the week. Use
**Today** and the arrows to move around. In the day and week view the hours run down the page, an
all-day meeting stands in a row on top, a red line marks the current time, and meetings that overlap
stand side by side. In the month view each day lists its first three items and "+n" for the rest;
choose a day to open it. On a phone the day and the week are a list per day and a new meeting is
the round button. Next to the date, the calendar names the time zone it shows times in (**Times in
Europe/Brussels**); choose it to open your settings.

**Whose calendar.** By default you see yourself. Choose the button that says **Only me** (next to the
date) to add colleagues or whole teams; the calendar then shows everyone, and a meeting
that several of them share appears once. If there is too much to show, a notice asks you to pick
fewer people or a shorter period.

**Colours.** Meetings, field jobs, activities (on their due date), absences and "busy" blocks of
private meetings each have their own colour; the legend is below the calendar. A meeting you
declined is dimmed. Choose a meeting to open it. Choose a job, activity or absence to go to the
record it belongs to; those cannot be changed here.

**Plan a meeting.** Choose **New meeting**, or an empty spot in the week view (app). Fill in:

- a **title**, and **all day** or a start and an end (an all-day meeting has a first and a last day);
- the **time zone** (it starts as yours);
- **Repeat**: does not repeat, daily, weekly (on the days you tick), or monthly, every 1 or more
  days, weeks or months, ending never, on a date, or after a number of times. A rule that was set
  some other way is shown as "Custom rule (kept as it is)" until you pick another;
- a **place**, a **link to an online meeting** (it must start with `http://` or `https://`) and a
  **description**;
- **visibility**: public, or private so that others see only "busy";
- the people to **invite**: colleagues, a whole team (its members are added one by one), contacts of
  the linked customer, and e-mail addresses of outside people. Each is **required** or
  **optional**.

While you choose people and times, a note says whether anyone invited is busy at that time, and
whom the time falls outside working hours for (in the web interface press **Check who is free**).
It is a hint: you can still plan the meeting.

**Find a time.** For a meeting with times (not all day), **Find a time** looks for up to six
moments in the two weeks from the chosen day when you and every invited colleague are
free for the meeting's length and within working hours. Click one to take its start and end. The
working hours are those of the planning: each person's own, else the company's (**Planning
settings > Working hours**). Without any, Monday to Friday 08:00-17:00 is assumed for finding a
time. "No times found within working hours in the two weeks from the chosen day." means
none of the times tried (starting on a quarter of an hour) suits everybody: try a shorter meeting,
another week, or fewer people.

**Rooms and resources.** Under **Rooms and resources** in the meeting form, tick the meeting room,
car or projector the meeting needs. Each is booked by one meeting at a time: a meeting that would
overlap another booking of the same resource is not saved, and the message names the resource and
when. A repeating meeting books it every time (checked a year ahead); a cancelled meeting or
occurrence frees it. Ticked resources count in the note on who is busy ("Busy at this time: Board
room") and in **Find a time**. Administrators keep the list in the calendar settings: add a
resource with its name, kind (room, vehicle or equipment) and number of seats, and switch one off
to stop new bookings; the meetings that have it keep it. Resources are not sent to Microsoft 365
or Google calendars.

**Plan a meeting about a record.** On a customer, opportunity, quotation or order, **Plan meeting**
in the chatter panel opens the form with that record linked; on a ticket it is the calendar button
at the top. The chatter of the record then shows "scheduled", "time changed" and "cancelled"
messages, also when one occurrence or the rest of a series changes. A private meeting leaves no
message there: whoever may read the record would read it.

**Answer an invitation.** Open the meeting and choose **Accept**, **Maybe** or **Decline**. The list
of invited people shows everyone's answer.

**Move a meeting by dragging.** In the day and week view the organizer can drag one of their own
meetings to another time or day of the week shown: in the app, press and hold the meeting, then
move it; in the web interface, drag it. It lands on the nearest quarter of an hour and keeps its
length. A repeating meeting first asks which meetings move; a weekly series dragged to another day
repeats on the new weekdays (every Monday, moved a day later, becomes every Tuesday). A series that
repeats every few weeks stays in step with its own weeks. Meetings of the series that were
cancelled or changed on their own go along: a cancelled one stays cancelled, a renamed one keeps
its name, and one moved on its own stays where it was put. A new date picked in the meeting form keeps
the weekdays the form shows. Everyone invited hears of the change as
with any other change. All-day meetings and meetings of others cannot be dragged; open them instead.

**Change or cancel.** Only the organizer can. For a repeating meeting you first choose what it is
for: this meeting only, this and the following, or all meetings (see above). One occurrence can
change its time, title, description, place and link; the people, visibility and repeat rule belong
to the series. A cancelled meeting tells the people invited.

**Your settings.** The settings button opens your time zone (or the company's, if you choose none),
the reminder (from 0 minutes to a week before, or none), and whether you receive mail about
invitations and changes and about your due activities. An administrator can also set the company's
time zone here. A time zone is chosen from a list: type part of a city or region (for example
"brussels" or "angeles") to find it; the list shows how far each zone is from UTC.

Times in the app and in the web interface are shown in your time zone (the company's if you have
none), whatever the zone of your device, and the times you type are in that zone too. A meeting is
planned and repeats in its own time zone; when that is another zone, the meeting also shows its
times there ("Europe/Brussels: 16:00 – 17:00").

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
record see the link, in the calendar and in the mails about the meeting. For customers, opportunities,
quotations and orders a message "meeting scheduled", "time changed" or "meeting cancelled" appears in
the chatter of the record, except for private meetings.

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
  invitees' answers over. A change of time made in the form drops changes made to single
  occurrences; a series dragged to another time keeps them.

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
  can be switched off per person in the calendar settings.
- **Contacts and outside e-mail addresses** receive a real invitation: a mail with a calendar file
  (`invite.ics`) that Outlook, Gmail, Apple Calendar and other calendar programs show with Accept and
  Decline buttons. A change of time, place, title or link sends an update, cancelling sends a
  cancellation, and someone removed from the meeting gets a cancellation too. The text is in the
  contact's language (else the customer's, else the company's).
- A colleague can ask for the same invitations instead of the plain mail: **Invitations as calendar
  files** in the calendar settings (off until switched on). Their calendar program then adds and moves the meeting
  itself.
- A **reminder** is mailed 15 minutes before a meeting starts (a person can choose 0 minutes to a
  week, or switch it off). It is sent once for each occurrence, not to someone who declined, and not
  for all-day meetings. Two meetings of a series at the same time are each reminded; a meeting
  moved to another time is reminded again there, but not when only the rest of its series changed.
- A **reminder for activities**: one mail with the open activities assigned to you that are due today
  or overdue, once per activity. It can be switched off in the calendar settings.

Reminders are sent by the worker; make sure it runs ([[Audit-Trail-and-Worker-Health]]). Outside a
live environment mail is written to files and not sent ([[Environments-and-Testing]]).

### Answers by mail

When someone accepts, declines or answers "maybe" in their calendar program, the program mails the
answer to the address in the invitation: the company's **default helpdesk mailbox** (or, without one,
the company's e-mail address). If the worker fetches the mail of that address ([[Mail-and-Mailboxes]]), the
answer is recorded on the meeting, and on the customer, opportunity, quotation or order it is about,
the history says who answered what. Such mails never become tickets. An answer only counts when it
comes from the invited address itself and is about the current version of the meeting; answers to a
single occurrence of a repeating meeting are not recorded.

## Subscribe in your calendar app

In the calendar settings, under **Subscribe in your calendar app**, choose **Create link**. Copy the
link at once (it is shown only once) and add it in your calendar program as a subscription ("From
internet", "From URL" or "Subscribe to calendar"). The program then shows your meetings from 30 days
ago to a year ahead, including your own private ones, and refreshes on its own schedule (often every
few hours). Other people's private meetings never appear.

Anyone who has the link can read your meetings. **New link** makes a fresh one and stops the old;
**Revoke link** stops it. A link stops working when your account is switched off.

## Microsoft 365 calendars

A company on Exchange Online can put meetings in the organizer's own Outlook calendar. Outlook then
sends the invitations from the organizer's mailbox and collects the answers, and TradoCraft shows the
answers.

1. **The application.** In Entra, give an application the application permission
   **Calendars.ReadWrite** (with an Exchange application access policy to limit it to some
   mailboxes, if wanted). The application of the helpdesk mailboxes can be used.
2. **The secret.** Give the worker `MAILBOX_SECRET_<name>` (the client secret) and
   `MAILBOX_BIND_<name>=<company id>`, as for a helpdesk mailbox.
3. **The connection.** An administrator opens **Calendar → Settings → Microsoft 365 calendars**
   and fills in the tenant, the application (client) id and the secret name. The status line shows
   the last sync, or what went wrong.
4. **Each person.** In their calendar settings, a person switches on **Put my meetings in my
   Microsoft 365 calendar**. The calendar is the one of their e-mail address in TradoCraft (not the address they sign in with, if that differs).

Meetings the person organizes from then on are written to their calendar by the worker, within a
pass or two, with the changed and cancelled occurrences of a series. A meeting made before the switch
keeps its invitations by e-mail. Exchange cannot repeat every rule the same way (for example the 31st
of every month): such a meeting stays with invitations by e-mail, and a synced meeting cannot be
changed to such a rule, nor can one of its occurrences be moved onto or past the day of the one
before or after it. What the organizer changes in Outlook comes back within about ten minutes: the
title, the text, the place and, for a meeting on its own that is not all-day, its times (the days of an
all-day meeting are not read back); a meeting deleted in Outlook is
cancelled in TradoCraft. A change made in TradoCraft meanwhile wins, and a new time that would double-book
a room booked with the meeting is not taken: TradoCraft's time is written back. Changes are read back only while
the organizer may still change meetings in TradoCraft, and a meeting made private in Outlook that is public in
TradoCraft keeps its title, text and place here. The times and repetition of a
series, and occurrences changed in Outlook on their own, are not read back: the next change in
TradoCraft writes over them. A test environment never writes to Microsoft 365.

A meeting Outlook has invited for stays with Outlook. When the connection is switched off, changes
to such meetings wait and are written once it is on again; meetings not yet written go back to
invitations by e-mail. The secret can be replaced at any time, but the tenant cannot be changed to
another one, nor the connection removed, while such a meeting is still to come: switch the
connection off instead.
Meetings that are over leave the sync when the tenant changes or the connection is removed; if one
is moved again later, its change goes out by e-mail.

## Google calendars

A company on Google Workspace can put meetings in the organizer's own Google calendar. Google then
sends the invitations from the organizer's address and collects the answers, and TradoCraft shows
the answers.

1. **The service account.** In Google Cloud, turn on the **Google Calendar API** in the project
   of the service account (APIs & Services → Library), and make a service account and a JSON key
   for it. In the Workspace admin console, give it domain-wide delegation for the scope
   `https://www.googleapis.com/auth/calendar.events`. Such an account can write every calendar of
   the Workspace: keep its key where only the worker can read it.
2. **The secret.** Give the worker `MAILBOX_SECRET_<name>` (the JSON key file, or its private key
   in PEM) and `MAILBOX_BIND_<name>=<company id>`, as for a helpdesk mailbox.
3. **The connection.** An administrator opens **Calendar → Settings → Google calendars** and fills
   in the service account's address and the secret name. The status line shows the last sync, or
   what went wrong; it shows a sync only once a meeting was written or read, since the account
   signs in as each organizer.
4. **Each person.** In their calendar settings, a person switches on **Put my meetings in my Google
   calendar**. The calendar is the one of their e-mail address in TradoCraft (not the address they sign in with, if that differs). Meetings go to one calendar:
   switching Google on switches Microsoft 365 off, and the other way round.

Meetings the person organizes from then on are written to their calendar by the worker, within a
pass or two, with the changed and cancelled occurrences of a series. Google repeats every rule
TradoCraft offers. A meeting made before the switch keeps its invitations by e-mail. Changes made in
Google come back as for Outlook: the title, the text, the place and the times of a meeting on its own
that is not all-day (not the days of an all-day meeting), and a meeting deleted in Google is cancelled. A test environment never writes to Google. Personal Gmail accounts are not
covered.

As with Microsoft 365, a meeting Google has invited for stays with Google: while the connection is
switched off its changes wait, meetings not yet written go back to invitations by e-mail, and the
connection cannot be removed while such a meeting is still to come. The service account and its key
can be replaced at any time.

## Time zones

Every company has a time zone (**Europe/Brussels** until an administrator changes it); every person may
set their own. That zone is the default zone of the meetings they plan, the zone the times in their
mails are written in, the zone the screens show times in, and decides what "today" is for their
activity reminders. A meeting repeats in its own zone, so a weekly meeting must repeat on the
weekday it starts on in that zone. On the night the clocks go back, a time that comes twice means
the first of the two; on the night they go forward, a time that is skipped moves forward by the size
of the jump (an hour in most zones, so 02:30 becomes 03:30).

## For integrators

The calendar is served under `/api/v1/calendar/...` and described in `api/openapi.json`: events
(list, create, read, change with `scope=this|following|all` and `occurrence`, cancel, respond),
`agenda`, `free-busy` (with each person's `outside_hours`), `suggestions` (free times for a
length), `settings`, `company-time-zone`, `directory`, `feed-token` and
`microsoft-connection`. A repeat rule is
the RRULE value of RFC 5545 without DTSTART, for example `FREQ=WEEKLY;BYDAY=MO,WE;COUNT=10`. Each
meeting has an iCalendar `uid` and a `sequence`; invitations are iTIP/iMIP mails (RFC 5546, 6047). The
feed is `GET /api/v1/calendar/feed/{token}.ics` without a sign-in, rate-limited per address. An
agenda item's `can_edit` says whether the caller may change the meeting; the screens let them drag it
when it is also a timed meeting. The
design is in [ADR 0124](https://github.com/TradoCraft/TradoCraft/blob/main/docs/adr/0124-shared-calendar-and-meetings.md),
[ADR 0126](https://github.com/TradoCraft/TradoCraft/blob/main/docs/adr/0126-calendar-invitations-replies-and-feed.md),
[ADR 0128](https://github.com/TradoCraft/TradoCraft/blob/main/docs/adr/0128-calendar-sync-with-microsoft-365.md),
[ADR 0130](https://github.com/TradoCraft/TradoCraft/blob/main/docs/adr/0130-calendar-sync-with-google.md) and
[ADR 0131](https://github.com/TradoCraft/TradoCraft/blob/main/docs/adr/0131-calendar-screens-in-the-own-zone.md).
