# 0136 — Working hours in the free/busy answer, and suggested free times

**Status:** Accepted (implemented).
Builds on [ADR 0124](0124-shared-calendar-and-meetings.md) (the calendar, its free/busy answer and
the meeting form), whose "not yet" listed both.

**Context.** The meeting form asks the free/busy answer whether the invited colleagues are busy at
the chosen time. It did not know when people work, so a meeting at 07:00 or on a Sunday looked
free; and finding a time that suits everybody meant trying times one by one. The company already
keeps working hours for the planning of field jobs (`planning.working_hours`: a company default
and per-person rows, by weekday, in the planning's zone). A second set of hours only for the
calendar would have to be kept in step with it.

**Decision.**

1. **The planning's working hours are the calendar's.** A person's own rows count, else the
   company default; the hours are read in the zone of the planning settings. Nothing new is stored
   and no new screen is needed: the hours are kept where the planning keeps them.
2. **`GET /calendar/free-busy` tells the times outside them.** Each person gets
   `outside_hours` next to `busy`: the parts of the asked window outside their working hours,
   merged and clipped to the window. Without any working hours (none of their own and no company
   default) it is empty, as the planning's own conflict check then raises no "outside working
   hours" warning. Being outside working hours is not being busy: the two lists stay apart, and
   the form names both ("Busy at this time: …", "Outside working hours: …"). It stays a hint.
   An instant counts as within the hours when its clock time in the planning's zone is: when the
   clocks go back, the repeated hour is within them only where its clock time is, and when they
   go forward the skipped clock times count for nothing (the blocks are built per stretch of
   constant offset, not by converting their two ends). `outside_hours` is not required in the
   schema, so a client still reads the answer of a server from before it.
3. **`GET /calendar/suggestions` proposes free times.** For the people and teams asked (as in the
   free/busy answer, default the caller), a meeting length of 5 to 1440 minutes and a window of
   at most 100 days, it returns up to `limit` (1 to 20, default 5) times, earliest first, at which
   nobody is busy and, unless `any_time`, everybody is within working hours. Candidates start on a
   quarter of an hour and never before now; after a free one, the next starts when it ends, so
   the list spreads over the window instead of offering 09:00, 09:15 and 09:30. A meeting being
   moved is left out with `exclude_event`. For a person without working hours the suggestions
   assume Monday to Friday 08:00-17:00 in the planning's zone, as the planning does when it
   suggests a time for a technician without hours, so a company that never set hours is not
   offered a meeting at 03:00. Permission `calendar.read`; it says nothing about why someone is
   busy. Every colleague named in `users` must be an active colleague, also next to `teams` (a
   422 otherwise), so that times are never found for fewer people than were named; inactive
   members of a team are left out.
4. **The forms offer them.** The meeting form in the app and in the web interface has **Find a
   time** for a timed meeting: it asks for six free times for the invited colleagues and the user,
   for the meeting's length, from the start of the chosen day and for two weeks, and shows them as
   buttons; one click puts its start and end in the form, and the meeting keeps the instants of
   that time while the form shows it (a clock time that comes twice is not read again as the
   first). Any later change of times or people drops the list and any answer still on its way.

**Consequences.**
- Working hours are set once, in the planning settings, and count for field jobs and meetings.
- Time zones: the hours are read in the planning's zone, not in each person's calendar zone. A
  person working from another zone than the company sets their own hours accordingly.
- Hours stop at midnight: a night shift is two blocks on two weekdays, as in the planning.
- The search is done in memory over the merged busy blocks of everybody; with at most 50 people
  and 100 days the blocks stay few.

**Delivered.**
- `outside_hours` in `FreeBusyUser`; `GET /calendar/suggestions` with `Suggestions`.
- The hint and **Find a time** in the app's meeting dialog and the web meeting form; texts in
  English, Dutch, French, German and Spanish.

**Not yet.**
- Rooms and resources (a room, a car, a projector) that can be booked with a meeting and whose
  bookings count as busy, in the free/busy answer and in the suggestions: done in
  [ADR 0137](0137-calendar-rooms-and-resources.md).
- Preferring times that suit each person's own zone, and a "best" order (fewest people outside
  their hours) instead of the earliest first when nobody is free together.
