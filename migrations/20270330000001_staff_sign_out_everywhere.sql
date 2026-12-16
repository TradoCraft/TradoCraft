-- Signing a person out everywhere (ADR 0117): every staff token issued at or before this time is
-- refused, on every device. NULL until the person first signs out everywhere.
ALTER TABLE core.users ADD COLUMN tokens_valid_after timestamptz;
