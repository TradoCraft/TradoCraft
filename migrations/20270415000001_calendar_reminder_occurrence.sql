-- A meeting reminder is for one occurrence, known by its place in the series (its recurrence id)
-- as well as its start: two occurrences of one series at the same start each get their own, and
-- an occurrence moved to another start is reminded again there.
--
-- A receipt already sent names only a start. It stays with the series' own occurrence at that
-- start, and also covers every occurrence changed on its own to that start: one of them was
-- reminded and it cannot be told which, so none is reminded twice.
ALTER TABLE calendar.sent_reminders ADD COLUMN recurrence_id timestamptz;
UPDATE calendar.sent_reminders SET recurrence_id = occurrence_start;
ALTER TABLE calendar.sent_reminders ALTER COLUMN recurrence_id SET NOT NULL;
ALTER TABLE calendar.sent_reminders DROP CONSTRAINT sent_reminders_pkey;
ALTER TABLE calendar.sent_reminders
    ADD PRIMARY KEY (event_id, user_id, recurrence_id, occurrence_start);
INSERT INTO calendar.sent_reminders (event_id, user_id, recurrence_id, occurrence_start, sent_at)
SELECT r.event_id, r.user_id, x.recurrence_id, r.occurrence_start, r.sent_at
FROM calendar.sent_reminders r
JOIN calendar.exceptions x
  ON x.event_id = r.event_id AND NOT x.cancelled AND x.starts_at = r.occurrence_start
ON CONFLICT DO NOTHING;
