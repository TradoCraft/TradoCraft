-- Calendar invitations by e-mail, answers read from the inbox, and a feed per person (ADR 0124).

-- A system mail can carry an iCalendar part: the mailer sends it as an inline text/calendar part
-- next to the text, and again as invite.ics.
ALTER TABLE core.mail_outbox
    ADD COLUMN calendar_part text,
    ADD COLUMN calendar_method text CHECK (calendar_method IN ('REQUEST', 'CANCEL')),
    ADD CONSTRAINT mail_outbox_calendar_complete
        CHECK ((calendar_part IS NULL) = (calendar_method IS NULL));

-- A colleague who wants a real invitation (with the iCalendar file) instead of the plain notice.
ALTER TABLE calendar.user_settings
    ADD COLUMN invite_mails boolean NOT NULL DEFAULT false;

-- The DTSTAMP of the last answer by mail that counted, as written in the mail: the same mail
-- imported again (or an older one) changes nothing, even when its DTSTAMP is ahead of the clock.
ALTER TABLE calendar.attendees
    ADD COLUMN reply_stamp timestamptz;

-- The secret link a calendar program subscribes to. Only the SHA-256 of the token is stored. A
-- person has at most one link in force; rotating revokes the old one.
CREATE TABLE calendar.feed_tokens (
    id          uuid PRIMARY KEY,
    user_id     uuid NOT NULL REFERENCES core.users(id),
    company_id  uuid NOT NULL REFERENCES core.companies(id),
    token_hash  bytea NOT NULL UNIQUE,
    created_at  timestamptz NOT NULL DEFAULT now(),
    revoked_at  timestamptz,
    -- the last time a calendar program read the feed (rounded to the minute)
    used_at     timestamptz
);
CREATE UNIQUE INDEX calendar_feed_tokens_active_idx ON calendar.feed_tokens (user_id, company_id)
    WHERE revoked_at IS NULL;
