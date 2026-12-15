-- Staff bearer tokens that were signed out before they expired (ADR 0111). Only a SHA-256 hash of
-- the token is kept, and only until the token would have expired anyway.
CREATE TABLE core.revoked_tokens (
    token_hash  bytea PRIMARY KEY,
    user_id     uuid NOT NULL REFERENCES core.users(id) ON DELETE CASCADE,
    expires_at  timestamptz NOT NULL,
    revoked_at  timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX revoked_tokens_expires_idx ON core.revoked_tokens (expires_at);
