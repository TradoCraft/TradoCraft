-- Machine sign-in (ADR 0115): a service account is a user that no person signs in as, with roles
-- in one company; an external tool authenticates with an API token of that account.
ALTER TABLE core.users ADD COLUMN is_service boolean NOT NULL DEFAULT false;

CREATE TABLE core.api_tokens (
    id           uuid PRIMARY KEY,
    company_id   uuid NOT NULL REFERENCES core.companies(id),
    user_id      uuid NOT NULL REFERENCES core.users(id),
    label        text NOT NULL DEFAULT '',
    -- SHA-256 of the token; the token itself is shown once and never stored
    token_hash   bytea NOT NULL UNIQUE,
    -- the last characters of the token, to tell tokens apart in a list
    hint         text NOT NULL,
    expires_at   timestamptz NOT NULL,
    revoked_at   timestamptz,
    last_used_at timestamptz,
    created_by   uuid REFERENCES core.users(id),
    created_at   timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX api_tokens_user ON core.api_tokens (company_id, user_id);
