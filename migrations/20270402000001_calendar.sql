-- Shared calendar and meetings (ADR 0123).
--
-- A meeting is a timed event with an organizer, attendees (colleagues, customer contacts or a free
-- e-mail address) and an optional link to a record. It may repeat (RRULE text, expanded on read).
-- The calendar crate owns this schema; other modules' items (field jobs, activities, absences) are
-- merged into the agenda on read and are never copied here.

-- Where a person works: their own zone when set, else the company's.
ALTER TABLE core.users ADD COLUMN time_zone text CHECK (time_zone IS NULL OR btrim(time_zone) <> '');
ALTER TABLE core.companies ADD COLUMN time_zone text NOT NULL DEFAULT 'Europe/Brussels'
    CHECK (btrim(time_zone) <> '');

CREATE SCHEMA IF NOT EXISTS calendar;

CREATE TABLE calendar.events (
    id           uuid PRIMARY KEY,
    company_id   uuid NOT NULL REFERENCES core.companies(id),
    -- iCalendar UID and SEQUENCE: kept from the start so invites and sync can use them later
    uid          text NOT NULL CHECK (btrim(uid) <> ''),
    sequence     integer NOT NULL DEFAULT 0 CHECK (sequence >= 0),
    title        text NOT NULL CHECK (btrim(title) <> '' AND char_length(title) <= 200),
    description  text NOT NULL DEFAULT '' CHECK (char_length(description) <= 10000),
    location     text NOT NULL DEFAULT '' CHECK (char_length(location) <= 300),
    online_url   text NOT NULL DEFAULT '' CHECK (char_length(online_url) <= 500),
    -- an all-day event runs from local midnight to local midnight (end exclusive) in `time_zone`
    starts_at    timestamptz NOT NULL,
    ends_at      timestamptz NOT NULL,
    all_day      boolean NOT NULL DEFAULT false,
    time_zone    text NOT NULL CHECK (btrim(time_zone) <> ''),
    -- RRULE value without DTSTART, e.g. FREQ=WEEKLY;BYDAY=MO,WE; expanded in `time_zone`
    rrule        text CHECK (rrule IS NULL OR (btrim(rrule) <> '' AND char_length(rrule) <= 500)),
    organizer_id uuid NOT NULL REFERENCES core.users(id),
    -- private: everybody but the organizer and the attendees sees only a busy block
    visibility   text NOT NULL DEFAULT 'public' CHECK (visibility IN ('public', 'private')),
    status       text NOT NULL DEFAULT 'confirmed' CHECK (status IN ('confirmed', 'cancelled')),
    -- the record the meeting is about, without a foreign key (the record lives in another module)
    record_kind  text CHECK (record_kind IN ('customer', 'opportunity', 'quotation', 'order', 'ticket')),
    record_id    uuid,
    -- chosen by the client so that a retried create does not create twice
    client_id    uuid,
    created_by   uuid NOT NULL REFERENCES core.users(id),
    created_at   timestamptz NOT NULL DEFAULT now(),
    updated_at   timestamptz NOT NULL DEFAULT now(),
    CHECK (ends_at >= starts_at),
    CHECK ((record_kind IS NULL) = (record_id IS NULL)),
    UNIQUE (company_id, uid)
);
CREATE INDEX calendar_events_window_idx ON calendar.events (company_id, starts_at, ends_at);
CREATE INDEX calendar_events_organizer_idx ON calendar.events (company_id, organizer_id);
CREATE INDEX calendar_events_record_idx ON calendar.events (company_id, record_kind, record_id)
    WHERE record_id IS NOT NULL;
-- A client id is the creator's: two people who happen to send the same one get two meetings.
CREATE UNIQUE INDEX calendar_events_client_idx ON calendar.events (company_id, created_by, client_id)
    WHERE client_id IS NOT NULL;

-- Who is invited. Exactly one of user, contact or free e-mail address.
CREATE TABLE calendar.attendees (
    id           uuid PRIMARY KEY,
    event_id     uuid NOT NULL REFERENCES calendar.events(id) ON DELETE CASCADE,
    user_id      uuid REFERENCES core.users(id),
    contact_id   uuid REFERENCES crm.contacts(id),
    email        text CHECK (email IS NULL OR (email = lower(btrim(email)) AND email LIKE '%_@_%'
                                               AND char_length(email) <= 254)),
    role         text NOT NULL DEFAULT 'required' CHECK (role IN ('required', 'optional')),
    response     text NOT NULL DEFAULT 'needs_action'
                 CHECK (response IN ('needs_action', 'accepted', 'declined', 'tentative')),
    responded_at timestamptz,
    created_at   timestamptz NOT NULL DEFAULT now(),
    CHECK (num_nonnulls(user_id, contact_id, email) = 1)
);
CREATE UNIQUE INDEX calendar_attendees_user_idx ON calendar.attendees (event_id, user_id)
    WHERE user_id IS NOT NULL;
CREATE UNIQUE INDEX calendar_attendees_contact_idx ON calendar.attendees (event_id, contact_id)
    WHERE contact_id IS NOT NULL;
CREATE UNIQUE INDEX calendar_attendees_email_idx ON calendar.attendees (event_id, email)
    WHERE email IS NOT NULL;
CREATE INDEX calendar_attendees_user_lookup_idx ON calendar.attendees (user_id, event_id)
    WHERE user_id IS NOT NULL;

-- One occurrence of a repeating event that differs from the series: cancelled, or moved/edited.
-- `recurrence_id` is the occurrence's original start. A NULL column inherits from the series.
CREATE TABLE calendar.exceptions (
    id            uuid PRIMARY KEY,
    event_id      uuid NOT NULL REFERENCES calendar.events(id) ON DELETE CASCADE,
    recurrence_id timestamptz NOT NULL,
    cancelled     boolean NOT NULL DEFAULT false,
    starts_at     timestamptz,
    ends_at       timestamptz,
    title         text CHECK (title IS NULL OR (btrim(title) <> '' AND char_length(title) <= 200)),
    description   text CHECK (description IS NULL OR char_length(description) <= 10000),
    location      text CHECK (location IS NULL OR char_length(location) <= 300),
    online_url    text CHECK (online_url IS NULL OR char_length(online_url) <= 500),
    created_at    timestamptz NOT NULL DEFAULT now(),
    CHECK ((starts_at IS NULL) = (ends_at IS NULL)),
    UNIQUE (event_id, recurrence_id)
);

-- Per-user preferences. No row means the defaults: reminder 15 minutes before, mail on changes.
CREATE TABLE calendar.user_settings (
    user_id            uuid NOT NULL REFERENCES core.users(id),
    company_id         uuid NOT NULL REFERENCES core.companies(id),
    -- minutes before a meeting; NULL switches the reminder mail off
    reminder_minutes   integer CHECK (reminder_minutes IS NULL OR reminder_minutes BETWEEN 0 AND 10080),
    -- mail when a meeting is created, moved or cancelled
    email_notifications boolean NOT NULL DEFAULT true,
    -- one mail per open activity that is due or overdue
    activity_reminders boolean NOT NULL DEFAULT true,
    updated_at         timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (user_id, company_id)
);

-- What the reminder pass has sent, so it never sends twice. `occurrence_start` is the start the
-- reminder was for (a repeating event has one reminder per occurrence).
CREATE TABLE calendar.sent_reminders (
    event_id         uuid NOT NULL REFERENCES calendar.events(id) ON DELETE CASCADE,
    user_id          uuid NOT NULL REFERENCES core.users(id),
    occurrence_start timestamptz NOT NULL,
    sent_at          timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (event_id, user_id, occurrence_start)
);

-- Activity reminders (ADR 0086 listed them as not yet): the reminder pass mails the assignee once
-- per activity that is due or overdue. Changing the due date or the assignee makes it due again.
ALTER TABLE chatter.activities ADD COLUMN reminded_at timestamptz;
CREATE INDEX chatter_activities_unreminded_idx ON chatter.activities (company_id, due_date)
    WHERE done_at IS NULL AND reminded_at IS NULL;
