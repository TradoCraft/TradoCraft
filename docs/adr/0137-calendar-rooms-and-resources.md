# 0137 — Rooms and resources booked with a meeting

**Status:** Accepted (implemented).
Builds on [ADR 0124](0124-shared-calendar-and-meetings.md) (the calendar and its meetings) and
[ADR 0136](0136-calendar-working-hours-and-free-times.md) (free/busy and suggested free times),
whose "not yet" listed rooms and resources.

**Context.** A meeting often needs a meeting room, and a visit a company car or a projector.
Writing the room in the location field tells nobody that it is taken: two meetings end up in the
same room at the same time, and nothing helps to find a time when the room is free.

**Decision.**

1. **Resources are kept by the company.** `calendar.resources` holds rooms, vehicles and
   equipment (`kind`), with a name (unique among the active ones, whatever the case), an optional
   capacity (seats; informative only) and a description. Administrators (`users.admin`) add and
   change them (`POST /calendar/resources`, `PATCH /calendar/resources/{id}`); everybody with
   `calendar.read` lists them (`GET /calendar/resources`, inactive ones only on request). A
   resource is never deleted: switching it off (`active = false`) stops new bookings and keeps the
   meetings that have it, which may keep it when they are changed.
2. **A meeting books resources for all its occurrences.** `resource_ids` on create, and on a
   change of the whole series or of its rest (`calendar.event_resources`); one occurrence cannot
   book differently, as it cannot invite differently. A meeting split from an occurrence on keeps
   what the series booked unless the change names other resources. Each meeting shows its
   `resources` (id, name, kind); the field is not required in the schema, so a client also reads
   a meeting from an older server.
3. **A resource is booked by one meeting at a time.** After every create, and every change of
   resources or times (the series, its rest, or one occurrence moved), the meeting's occurrences
   are compared with the other confirmed meetings that book one of its resources: a one-off
   meeting over its own times, a series from its start (or yesterday, for one that started
   earlier) for a year. An overlap refuses the change with 409 `resource_booked`, naming the
   resource and when the overlap starts in the meeting's zone. Meetings that only touch (one ends
   when the other starts) do not overlap. Cancelled meetings and cancelled occurrences free their
   resources. The resources are locked (in id order, `FOR NO KEY UPDATE`, which does not wait on the
   key-share locks of the booking rows) when the booking is validated, so two meetings that
   book the same room at the same moment are checked one after the other and the second is
   refused, and a resource switched off meanwhile is not booked anew. A series is checked
   window by window, a window whose expansion was cut short being split in two, so a frequent one
   is checked over the whole year, moved occurrences included; a series that cannot be checked
   completely (still cut short over an hour, or too many bookings to read) is refused rather than
   let through.
4. **Bookings count as busy.** `GET /calendar/free-busy` takes `resources` (comma-separated ids)
   and returns `resources` next to `users`: each resource's name and its merged busy blocks
   (`exclude_event` leaves the meeting being edited out). `GET /calendar/suggestions` takes
   `resources` too: a suggested time is free for every person and every resource asked. Working
   hours concern people only. The free/busy `resources` list is not required in the schema either.
5. **In the forms.** The meeting dialog (app) and form (web) list the bookable resources as
   choices next to the invited people; a resource the meeting books but that is no longer
   bookable stays shown. The chosen resources join the busy check ("Busy at this time: Board
   room") and **Find a time**. The meeting's detail names its resources. The calendar settings
   have a **Rooms and resources** section for administrators: add one (name, kind, seats) and
   switch one off or on.

**Consequences.**
- Double bookings are refused by the server, whatever the client; a client shows the 409 message.
- The check of a series covers a year ahead: a booking further away that collides with a later
  occurrence is refused when that occurrence comes within the year of a later change, not before.
- Resources are not sent to Microsoft 365 or Google, and not written into invitation files: they
  are this calendar's own. Their names can still be put in the location field.

**Delivered.**
- Migration `calendar.resources`, `calendar.event_resources`; module `resources` in the calendar
  crate; `resource_ids` in `EventInput` and `EventPatch`, `resources` in `CalendarEvent` and
  `FreeBusy`, `resources` in the free/busy and suggestion queries.
- API tests: administration and validation, one meeting at a time (create, move, change of
  resources, cancel, inactive and unknown resources), a series with a cancelled and a moved
  occurrence and a split, free/busy and suggestions.
- The app's meeting dialog, meeting detail and settings section, and the web form, detail and
  settings section; texts in English, Dutch, French, German and Spanish.

**Not yet.**
- Booking a resource for one occurrence only, and a resource on a field job.
- Who may book a resource (all resources are open to everybody with `calendar.write`), and
  approval of bookings.
- A view of a resource's bookings on the calendar page.
