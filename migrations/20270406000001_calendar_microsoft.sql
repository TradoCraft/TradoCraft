-- Meetings in the organizer's Microsoft 365 calendar (ADR 0128). The worker writes a meeting to the
-- organizer's Exchange Online calendar through Microsoft Graph with an application of the company;
-- Exchange then sends the invitations and collects the answers, which the worker reads back.

-- The company's application. No secret is stored here: like a helpdesk mailbox (ADR 0054),
-- `secret_ref` names the worker variables MAILBOX_SECRET_<ref> and MAILBOX_BIND_<ref>, so one
-- application can serve both.
CREATE TABLE calendar.microsoft_connections (
    company_id  uuid PRIMARY KEY REFERENCES core.companies(id),
    tenant_id   text NOT NULL CHECK (tenant_id ~ '^[A-Za-z0-9][A-Za-z0-9.-]{0,99}$'),
    client_id   text NOT NULL CHECK (client_id ~ '^[0-9a-fA-F-]{36}$'),
    secret_ref  text NOT NULL CHECK (secret_ref ~ '^[A-Z][A-Z0-9_]{0,39}$'),
    active      boolean NOT NULL DEFAULT true,
    -- Replaced by every change of the application or of `active`: a worker pass works for one
    -- generation, holds it (FOR SHARE) while it writes a meeting, and reports only on it.
    generation  uuid NOT NULL DEFAULT gen_random_uuid(),
    -- Written by the worker after every pass that used the connection.
    last_ok_at  timestamptz,
    last_error  text,
    updated_at  timestamptz NOT NULL DEFAULT now()
);

-- A person who wants the meetings they organize in their Microsoft 365 calendar. The calendar is
-- the one of their sign-in address; nobody can point it at someone else's.
ALTER TABLE calendar.user_settings
    ADD COLUMN microsoft_sync boolean NOT NULL DEFAULT false;

-- Where a meeting lives besides TradoCraft. Decided when the meeting is made and kept for its
-- life, so a meeting whose invitations went out as iCalendar mail never gets a second invitation
-- from Exchange (with another UID) when its organizer switches the sync on later.
ALTER TABLE calendar.events
    ADD COLUMN synced_to text CHECK (synced_to IN ('microsoft'));

-- What the worker has written to Microsoft 365 for a meeting.
CREATE TABLE calendar.microsoft_events (
    event_id        uuid PRIMARY KEY REFERENCES calendar.events(id) ON DELETE CASCADE,
    company_id      uuid NOT NULL REFERENCES core.companies(id),
    -- The mailbox (the organizer's address when the meeting was first written).
    mailbox         text NOT NULL,
    graph_id        text,
    -- Set before the worker asks Exchange to create the meeting: from then on Exchange may have
    -- sent the invitations, even when the answer with `graph_id` was lost, so the meeting stays
    -- Exchange's (no iCalendar mail for it) and a cancellation creates it again first, with the
    -- same transaction id, to find it.
    submitted_at    timestamptz,
    -- How often the meeting was created: a meeting deleted in Outlook is created again by the
    -- next change, under a new transaction id.
    creates         integer NOT NULL DEFAULT 0,
    -- The meeting's updated_at that was last written; older than the meeting means work to do.
    pushed_version  timestamptz,
    -- Fingerprints of what was written: the whole meeting, and the part (times and repetition)
    -- whose change makes Exchange drop the changed occurrences.
    master_hash     text,
    shape_hash      text,
    -- Changed and cancelled occurrences written: original start (RFC 3339) -> fingerprint.
    applied         jsonb NOT NULL DEFAULT '{}'::jsonb,
    cancelled       boolean NOT NULL DEFAULT false,
    -- When the answers were last read, or tried: a mailbox that refuses comes last again.
    answers_read_at timestamptz,
    attempts        integer NOT NULL DEFAULT 0,
    next_try_at     timestamptz,
    last_error      text,
    updated_at      timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX calendar_microsoft_events_company_idx ON calendar.microsoft_events (company_id);
CREATE INDEX calendar_events_synced_idx ON calendar.events (company_id, updated_at)
    WHERE synced_to IS NOT NULL;
