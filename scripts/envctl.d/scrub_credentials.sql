-- Applied by `envctl clone` to every clone, always (ADR 0048). Runs inside one transaction, after
-- the clone was migrated to the schema of the current binary.
-- Clears everything that could let the clone act as, or log in as, someone in the live system, and
-- cancels mail that was still waiting to be sent. Mailbox (IMAP) and SMTP credentials are not in
-- the database at all: they are environment variables of the worker, which the outbound policy
-- overrides outside live.
BEGIN;

-- Customer portal: login links and sessions copied from live must not work in the clone.
DELETE FROM portal.login_links;
DELETE FROM portal.sessions;
-- Open satisfaction-survey links of live customers.
DELETE FROM helpdesk.csat_surveys;

-- Identity-provider bindings: the first OIDC sign-in binds again by e-mail address.
UPDATE core.users SET oidc_subject = NULL;

-- Access keys of service accounts (ADR 0115) are live credentials: a tool that holds one must not
-- be able to sign in to the clone with it. Revoked rather than deleted, so the clone still shows
-- which keys existed; an administrator issues new keys for the test environment.
UPDATE core.access_keys SET revoked_at = now() WHERE revoked_at IS NULL;
-- Calendar feed links (ADR 0126) live in people's calendar programs: they must not read the
-- clone. Revoked like the access keys; a person creates a new link in the test environment.
UPDATE calendar.feed_tokens SET revoked_at = now() WHERE revoked_at IS NULL;
-- The Microsoft 365 calendar sync (ADR 0128) writes to real people's calendars: switched off in
-- the clone, whatever its worker's variables say, with the live status cleared.
UPDATE calendar.microsoft_connections SET active = false, last_ok_at = NULL, last_error = NULL;
-- The same for the Google calendar sync (ADR 0130).
UPDATE calendar.google_connections SET active = false, last_ok_at = NULL, last_error = NULL;

-- The Peppol access point (ADR 0133): the clone forgets the account, and what was still under way in
-- live is closed, so that no real invoice can go out from here.
DELETE FROM finance.einvoice_connections;
WITH closed AS (
    UPDATE finance.einvoice_transmissions
       SET status = 'failed', next_try_at = NULL, busy_until = NULL, error_code = 'withdrawn',
           last_error = 'cancelled: environment clone', notified_at = coalesce(notified_at, now())
     WHERE status IN ('queued', 'sending', 'accepted', 'unknown')
    RETURNING id, company_id)
INSERT INTO finance.einvoice_events (id, company_id, transmission_id, status, message)
SELECT gen_random_uuid(), company_id, id, 'failed', 'cancelled: environment clone' FROM closed;

-- Mail that was still waiting to be sent in live must never be sent from the clone.
UPDATE core.mail_outbox
   SET delivery = 'failed', delivery_error = 'cancelled: environment clone'
 WHERE delivery = 'queued';
UPDATE helpdesk.articles
   SET delivery = 'failed', delivery_error = 'cancelled: environment clone'
 WHERE delivery = 'queued';

-- Login tokens in stored mail bodies (portal login links, survey links), whatever the delivery
-- state: the stored text must not contain a usable token.
UPDATE core.mail_outbox
   SET body = regexp_replace(body, 'token=[^[:space:]&"<>)]+', 'token=REDACTED', 'g')
 WHERE body ~ 'token=';
UPDATE helpdesk.articles
   SET body = regexp_replace(body, 'token=[^[:space:]&"<>)]+', 'token=REDACTED', 'g')
 WHERE body ~ 'token=';

-- Helpdesk mailboxes (ADR 0054) hold no secret, but they name the real mailboxes. Switched off,
-- a clone never fetches from or sends through them, whatever its worker's variables say; the
-- status of the live worker says nothing about the clone.
UPDATE helpdesk.mailboxes
   SET active = false, is_default = false, last_poll_at = NULL, last_ok_at = NULL, last_error = NULL;

-- The live worker's heartbeat says nothing about the clone; kept, the clone's first worker would
-- report the time since the dump as an outage (ADR 0052).
DELETE FROM core.worker_heartbeat;
DELETE FROM core.worker_outages;

-- Each clone is a distinct database instance for client-side state (e.g. tutorial progress).
UPDATE core.instance_meta SET id = gen_random_uuid();

COMMIT;
