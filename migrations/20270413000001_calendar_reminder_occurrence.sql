-- A meeting reminder is for one occurrence, known by its place in the series (its recurrence id)
-- as well as its start: two occurrences of one series at the same start each get their own, and
-- an occurrence moved to another start is reminded again there. Receipts already sent are for
-- the occurrence changed on its own to that start, if any, else for the series' own one.
ALTER TABLE calendar.sent_reminders ADD COLUMN recurrence_id timestamptz;
UPDATE calendar.sent_reminders r
SET recurrence_id = coalesce(
    (SELECT x.recurrence_id FROM calendar.exceptions x
     WHERE x.event_id = r.event_id AND NOT x.cancelled AND x.starts_at = r.occurrence_start
     ORDER BY x.recurrence_id LIMIT 1),
    r.occurrence_start);
ALTER TABLE calendar.sent_reminders ALTER COLUMN recurrence_id SET NOT NULL;
ALTER TABLE calendar.sent_reminders DROP CONSTRAINT sent_reminders_pkey;
ALTER TABLE calendar.sent_reminders
    ADD PRIMARY KEY (event_id, user_id, recurrence_id, occurrence_start);
