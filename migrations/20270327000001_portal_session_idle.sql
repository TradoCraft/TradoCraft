-- A portal session ends after a period without requests, as well as at its fixed expiry.
ALTER TABLE portal.sessions ADD COLUMN last_seen_at timestamptz NOT NULL DEFAULT now();
