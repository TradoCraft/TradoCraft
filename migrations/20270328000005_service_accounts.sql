-- Machine sign-in (ADR 0114): a service account is a user that no person signs in as, with roles
-- in one company; an external tool authenticates with an access key of that account.
ALTER TABLE core.users ADD COLUMN is_service boolean NOT NULL DEFAULT false;

CREATE TABLE core.access_keys (
    id           uuid PRIMARY KEY,
    company_id   uuid NOT NULL REFERENCES core.companies(id),
    user_id      uuid NOT NULL REFERENCES core.users(id),
    label        text NOT NULL DEFAULT '',
    -- SHA-256 of the key; the key itself is shown once and never stored
    key_hash     bytea NOT NULL UNIQUE,
    -- the last characters of the key, to tell keys apart in a list
    hint         text NOT NULL,
    expires_at   timestamptz NOT NULL,
    revoked_at   timestamptz,
    last_used_at timestamptz,
    created_by   uuid REFERENCES core.users(id),
    created_at   timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX access_keys_user ON core.access_keys (company_id, user_id);
