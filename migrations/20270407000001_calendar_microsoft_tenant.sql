-- The tenant a meeting was handed to (ADR 0128): only that tenant can change or cancel it, so
-- the worker refuses to write it through a connection to another one.
ALTER TABLE calendar.microsoft_events ADD COLUMN tenant_id text;

COMMENT ON COLUMN calendar.microsoft_events.tenant_id IS
    'Entra tenant the meeting was handed to (set with submitted_at); only that tenant can reach it.';

-- Which tenant got a meeting was not kept before. It is the connection's current one when the
-- connection was not changed since the meeting was handed over, and for a meeting still to come
-- (the tenant could not change while one was). Otherwise it is not known: such a meeting is
-- over, and it leaves the sync, so that a later change goes out as iCalendar mail instead of
-- being written through a tenant that may not have it.
UPDATE calendar.microsoft_events m
SET tenant_id = c.tenant_id
FROM calendar.microsoft_connections c, calendar.events e
WHERE c.company_id = m.company_id AND m.submitted_at IS NOT NULL
  AND e.id = m.event_id AND e.company_id = m.company_id
  AND (c.updated_at <= m.submitted_at
       OR (NOT m.cancelled
           AND (e.status <> 'confirmed' OR e.rrule IS NOT NULL OR e.ends_at > now())));

WITH unknown AS (
    DELETE FROM calendar.microsoft_events m
    WHERE m.submitted_at IS NOT NULL AND m.tenant_id IS NULL
    RETURNING m.event_id, m.company_id
)
UPDATE calendar.events e
SET synced_to = NULL
FROM unknown u
WHERE e.id = u.event_id AND e.company_id = u.company_id AND e.synced_to = 'microsoft';
