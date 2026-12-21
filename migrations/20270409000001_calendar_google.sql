-- Meetings in the organizer's Google calendar (ADR 0130). The worker writes a meeting to the
-- organizer's Google Workspace calendar through the Calendar API, acting as the organizer with the
-- company's service account (domain-wide delegation); Google then sends the invitations and
-- collects the answers, which the worker reads back.

-- The company's service account. No key is stored here: `secret_ref` names the worker variables
-- MAILBOX_SECRET_<ref> (the JSON key or its PEM private key) and MAILBOX_BIND_<ref>.
CREATE TABLE calendar.google_connections (
    company_id    uuid PRIMARY KEY REFERENCES core.companies(id),
    client_email  text NOT NULL CHECK (client_email ~ '^[a-z0-9][a-z0-9.-]{0,99}@[a-z0-9.-]{1,150}$'),
    secret_ref    text NOT NULL CHECK (secret_ref ~ '^[A-Z][A-Z0-9_]{0,39}$'),
    active        boolean NOT NULL DEFAULT true,
    -- Replaced by every change of the account, the key or `active` (as for Microsoft 365).
    generation    uuid NOT NULL DEFAULT gen_random_uuid(),
    last_ok_at    timestamptz,
    last_error    text,
    updated_at    timestamptz NOT NULL DEFAULT now()
);

-- A person who wants the meetings they organize in their Google calendar (that of their e-mail
-- address in TradoCraft). One provider per person, also for a server that does not know it.
ALTER TABLE calendar.user_settings
    ADD COLUMN google_sync boolean NOT NULL DEFAULT false,
    ADD CONSTRAINT user_settings_one_calendar_check CHECK (NOT (microsoft_sync AND google_sync));

ALTER TABLE calendar.events DROP CONSTRAINT events_synced_to_check;
ALTER TABLE calendar.events
    ADD CONSTRAINT events_synced_to_check CHECK (synced_to IN ('microsoft', 'google'));

-- What the worker has written to Google for a meeting.
CREATE TABLE calendar.google_events (
    event_id        uuid PRIMARY KEY REFERENCES calendar.events(id) ON DELETE CASCADE,
    company_id      uuid NOT NULL REFERENCES core.companies(id),
    -- The calendar (the organizer's address when the meeting was first written).
    mailbox         text NOT NULL,
    -- Set before the first create: from then on Google may have invited, so the meeting stays
    -- Google's. Its id is known in advance (the meeting's id, then `v<n>` for the n-th create).
    submitted_at    timestamptz,
    creates         integer NOT NULL DEFAULT 0,
    -- Whether the id of the latest create is known to exist in Google (created, or 409).
    created         boolean NOT NULL DEFAULT false,
    pushed_version  timestamptz,
    master_hash     text,
    shape_hash      text,
    -- Changed and cancelled occurrences written: original start (RFC 3339) -> fingerprint and id.
    applied         jsonb NOT NULL DEFAULT '{}'::jsonb,
    cancelled       boolean NOT NULL DEFAULT false,
    -- The answers Google gave at the last read (address -> responseStatus): Google gives no time
    -- with an answer, so only one that changed since is recorded.
    answers_seen    jsonb NOT NULL DEFAULT '{}'::jsonb,
    answers_read_at timestamptz,
    -- Why the last read of the answers failed; cleared by a read that works.
    answers_error   text,
    attempts        integer NOT NULL DEFAULT 0,
    next_try_at     timestamptz,
    last_error      text,
    updated_at      timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX calendar_google_events_company_idx ON calendar.google_events (company_id);
