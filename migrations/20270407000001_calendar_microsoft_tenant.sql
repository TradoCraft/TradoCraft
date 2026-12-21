-- The tenant a meeting was handed to (ADR 0128): only that tenant can change or cancel it, so
-- the worker refuses to write it through a connection to another one.
ALTER TABLE calendar.microsoft_events ADD COLUMN tenant_id text;

COMMENT ON COLUMN calendar.microsoft_events.tenant_id IS
    'Entra tenant the meeting was handed to (set with submitted_at); only that tenant can reach it.';

UPDATE calendar.microsoft_events m
SET tenant_id = c.tenant_id
FROM calendar.microsoft_connections c
WHERE c.company_id = m.company_id AND m.submitted_at IS NOT NULL;
