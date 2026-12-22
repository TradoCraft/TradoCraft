-- Changes the organizer makes in Outlook or Google, read back (ADR 0138): what the calendar
-- showed of the meeting when the worker last wrote or read it, to tell a change made there.
ALTER TABLE calendar.microsoft_events ADD COLUMN seen jsonb;
ALTER TABLE calendar.google_events ADD COLUMN seen jsonb;
