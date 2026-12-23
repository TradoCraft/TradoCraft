# 0138 — Changes made in Outlook and Google read back

**Status:** Accepted (implemented).
Builds on [ADR 0128](0128-calendar-sync-with-microsoft-365.md) (meetings in the organizer's
Microsoft 365 calendar) and [ADR 0130](0130-calendar-sync-with-google.md) (the same for Google),
which wrote meetings one way: a change made in Outlook or Google was written over by the next
change in TradoCraft, and a meeting deleted there was made again.

**Context.** An organizer whose meetings are in their own calendar moves, renames or cancels them
there as often as in TradoCraft. The two then disagree until the next change in TradoCraft, which
quietly undoes what the organizer did, and a meeting deleted in Outlook comes back with a second
invitation.

**Decision.**

1. **Read with the answers.** The worker already reads every synced meeting every ten minutes
   while it is not over, once its latest version is written (ADR 0128, point 7; ADR 0130,
   point 6). The same read now also brings the title, the text, the place, the times and whether
   the meeting is still there. No change notifications or delta queries: they need an address
   the provider can call, and the read is already made. A change made there is taken within ten
   minutes or so.
2. **What was last seen there.** Each synced meeting keeps what the calendar showed of it
   (`microsoft_events.seen`, `google_events.seen`): what the worker wrote when it last wrote the
   meeting itself, then what it read. A change made there is a field that differs from it, and
   only that field is taken, so a field changed in TradoCraft since is not overwritten with an
   old value, and a calendar that shows a text a little differently from how it was written
   (other line ends, blanks at the end of lines) changes nothing. A meeting written before this
   was kept is first read only to note what the calendar shows. Graph is asked for times in UTC
   and the text as plain text; a text in HTML is not compared.
3. **TradoCraft wins.** The read happens only once TradoCraft's latest version is written, and
   what it found is taken only if the meeting did not change meanwhile (its row is locked and its
   version compared, as for the answers). A change made in both is written from TradoCraft over
   the one made there.
4. **What is taken.** The title (not an empty one), the text (the online link written at its end
   stays the meeting's own link), the place (the link written as the place when there was none
   leaves it empty), and the start and end of a meeting on its own that is not all-day. Not taken:
   the times or the repetition of a series, an occurrence changed or deleted on its own, the
   attendees, the days of an all-day meeting, the meeting's privacy. Those are written over by the
   next change in TradoCraft, as before.
5. **As a change made in TradoCraft.** A change taken is saved like the organizer's own: the
   SEQUENCE is raised for a new time or place, a new time starts the answers over (Exchange and
   Google do the same), colleagues get the plain notice of ADR 0124 for a new time, title or place,
   the linked record gets the line for a new time, and the audit entry says `by: microsoft` or
   `by: google` and which fields. The answers read with it are recorded after it, so they count
   for the new time. Nothing is written back: TradoCraft holds what the calendar holds, and the
   next change in TradoCraft writes the meeting whole.
   A new time that would put a room or resource booked with the meeting
   ([ADR 0137](0137-calendar-rooms-and-resources.md)) where another meeting has it booked is not
   taken (the rest is): the audit entry
   `change_refused` says why, and the meeting is written whole again, so the calendar gets
   TradoCraft's time back and Exchange or Google tells the attendees. The answers read with it
   are about the refused time and are not recorded. A time whose rooms cannot be checked
   completely (too much booked on them) is neither taken nor refused: it is read again later.
6. **Deleted there means cancelled.** A meeting Graph does not find (`ErrorItemNotFound`; another
   404, such as a mailbox that is not there, cancels nothing), one it still returns with `isCancelled`, or one that Google has as cancelled
   or gone (410; a 404 can also mean that the calendar cannot be reached, and cancels nothing) is
   cancelled in TradoCraft, with the audit entry, the notices and the line on the record. Nothing
   is sent: the provider told the attendees. A meeting
   deleted there after a change in TradoCraft that was not yet read is made again by that change,
   as before (point 3).
7. **Only what the organizer may do here.** A change or a deletion there is taken only while the
   organizer may still change the meeting in TradoCraft (an active member with
   `calendar.write`); otherwise only the answers are read, and the change made there is taken
   once they may again. A meeting marked private (or confidential) there that is public here
   does not take a new title, text or place, which could be meant for fewer people than see it
   here; its times are taken, and the rest once it is no longer private there or is made
   private here.
8. **Reported.** A pass counts the changes taken (`taken`), which the worker logs with the
   meetings written and the answers recorded.

**Consequences.** The organizer can work in the calendar they live in; TradoCraft follows within
ten minutes, and colleagues and linked records hear of it as of a change made in TradoCraft. A
change made in both places within the same ten minutes keeps TradoCraft's. A series keeps its
times and rule as TradoCraft has them. The read asks Graph for the event's body, which it did not
before; the application's permission (`Calendars.ReadWrite`) covers it.

**Delivered.** Migration `20270419000001_calendar_read_back.sql`; `crates/calendar/src/readback.rs`
(what was seen, the fields that changed, saving them and the cancellation, with unit tests); the
reads in `microsoft/graph.rs` and `google/api.rs` and the passes in both `sync.rs`; integration
tests in `apps/api/tests/calendar_microsoft.rs` and `calendar_google.rs` against the stand-ins.

**Not yet.**
- The times and repetition of a series, and its occurrences changed or deleted on their own.
- Attendees added or removed in the calendar.
- Change notifications (Graph subscriptions, Google push channels) for a change taken at once.
