-- A transfer taken out after the file was made, because the bank rejected it: the file still holds
-- it, so the file is not given out any more.
ALTER TABLE finance.payment_run_payments
    ADD COLUMN rejected boolean NOT NULL DEFAULT false,
    ADD CONSTRAINT payment_run_payments_rejected_check CHECK (removed OR NOT rejected);
