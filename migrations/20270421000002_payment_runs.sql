-- Payment runs (ADR 0135, phase L3 of the accounting plan): supplier bank accounts that a second
-- person confirms, the reference a supplier asks to be paid with, and runs that pay approved
-- supplier invoices from a bank account (ADR 0139) with a SEPA credit transfer file (pain.001).

-- One bank account per supplier. A change of IBAN, BIC or holder clears the confirmation, so a
-- false "our account has changed" mail cannot be paid before a second person looked at it.
CREATE TABLE finance.supplier_bank_accounts (
    id            uuid PRIMARY KEY,
    company_id    uuid NOT NULL REFERENCES core.companies(id) ON DELETE CASCADE,
    supplier_id   uuid NOT NULL REFERENCES purchasing.suppliers(id) ON DELETE CASCADE,
    iban          text NOT NULL CHECK (iban ~ '^[A-Z]{2}[0-9]{2}[A-Z0-9]{11,30}$'),
    bic           text NOT NULL DEFAULT '' CHECK (bic = '' OR bic ~ '^[A-Z]{6}[A-Z2-9][A-NP-Z0-9]([A-Z0-9]{3})?$'),
    -- The account holder as the bank knows it; the supplier's name when empty.
    holder        text NOT NULL DEFAULT '',
    changed_by    uuid NOT NULL REFERENCES core.users(id),
    changed_at    timestamptz NOT NULL DEFAULT now(),
    confirmed_by  uuid REFERENCES core.users(id),
    confirmed_at  timestamptz,
    CHECK ((confirmed_by IS NULL) = (confirmed_at IS NULL)),
    UNIQUE (company_id, supplier_id)
);

-- The reference the supplier asks to be paid with: a Belgian structured communication or an
-- ISO 11649 reference, or free text. Empty pays with the supplier's invoice number.
ALTER TABLE finance.supplier_invoices
    ADD COLUMN remittance_reference text NOT NULL DEFAULT '';

-- A company with one user may prepare and approve payments alone (audited).
ALTER TABLE finance.settings
    ADD COLUMN payments_one_person boolean NOT NULL DEFAULT false;

CREATE TABLE finance.payment_runs (
    id                uuid PRIMARY KEY,
    company_id        uuid NOT NULL REFERENCES core.companies(id) ON DELETE CASCADE,
    -- Also the message and payment information id of its file.
    number            text NOT NULL,
    bank_account_id   uuid NOT NULL,
    -- The invoices due by this date were proposed.
    due_by            date NOT NULL,
    execution_date    date NOT NULL,
    status            text NOT NULL DEFAULT 'draft'
                      CHECK (status IN ('draft', 'approved', 'exported', 'executed', 'cancelled')),
    created_by        uuid NOT NULL REFERENCES core.users(id),
    created_at        timestamptz NOT NULL DEFAULT now(),
    approved_by       uuid REFERENCES core.users(id),
    approved_at       timestamptz,
    exported_by       uuid REFERENCES core.users(id),
    exported_at       timestamptz,
    -- The file, made once: a second download gives the same bytes.
    file              bytea,
    -- The entry that booked the payments, and the statement line it came from, if any.
    entry_id          uuid,
    executed_at       date,
    cancelled_by      uuid REFERENCES core.users(id),
    cancelled_at      timestamptz,
    UNIQUE (company_id, id),
    UNIQUE (company_id, number),
    FOREIGN KEY (company_id, bank_account_id)
        REFERENCES finance.bank_accounts (company_id, id),
    FOREIGN KEY (company_id, entry_id) REFERENCES accounting.journal_entries (company_id, id),
    CHECK ((status IN ('exported', 'executed')) = (file IS NOT NULL) OR status = 'cancelled'),
    CHECK ((status = 'executed') = (entry_id IS NOT NULL))
);
CREATE INDEX payment_runs_status_idx ON finance.payment_runs (company_id, status);

-- What a bank gives back of a batch it booked as one amount: the payment information id (or
-- else the message id) of the file. A run's number is both, so its statement line names it.
ALTER TABLE finance.bank_statement_lines
    ADD COLUMN batch_reference text NOT NULL DEFAULT '';

-- One transfer per supplier, with the account and reference as they were when it was prepared.
CREATE TABLE finance.payment_run_payments (
    id            uuid PRIMARY KEY,
    company_id    uuid NOT NULL,
    run_id        uuid NOT NULL,
    seq           integer NOT NULL CHECK (seq > 0),
    supplier_id   uuid NOT NULL REFERENCES purchasing.suppliers(id) ON DELETE RESTRICT,
    amount        numeric(15,2) NOT NULL CHECK (amount > 0),
    iban          text NOT NULL,
    bic           text NOT NULL,
    holder        text NOT NULL,
    -- A structured reference (BBA or ISO) or free text, and which it is.
    remittance    text NOT NULL,
    structured    text NOT NULL DEFAULT '' CHECK (structured IN ('', 'BBA', 'ISO')),
    -- Taken out of the run: removed while it was prepared, or rejected by the bank.
    removed       boolean NOT NULL DEFAULT false,
    UNIQUE (company_id, id),
    UNIQUE (run_id, seq),
    FOREIGN KEY (company_id, run_id) REFERENCES finance.payment_runs (company_id, id)
        ON DELETE CASCADE
);

-- The open items a transfer settles: payable lines of approved invoices (positive) and of
-- credit notes (negative), each in one live run at a time.
CREATE TABLE finance.payment_run_items (
    company_id    uuid NOT NULL,
    payment_id    uuid NOT NULL,
    line_id       uuid NOT NULL,
    invoice_id    uuid NOT NULL REFERENCES finance.supplier_invoices(id) ON DELETE RESTRICT,
    amount        numeric(15,2) NOT NULL CHECK (amount <> 0),
    -- In a run that is neither executed nor cancelled, and a transfer still in it.
    live          boolean NOT NULL DEFAULT true,
    PRIMARY KEY (payment_id, line_id),
    FOREIGN KEY (company_id, payment_id)
        REFERENCES finance.payment_run_payments (company_id, id) ON DELETE CASCADE,
    FOREIGN KEY (company_id, line_id) REFERENCES accounting.journal_lines (company_id, id)
);
CREATE UNIQUE INDEX payment_run_items_live_key
    ON finance.payment_run_items (company_id, line_id) WHERE live;
CREATE INDEX payment_run_items_invoice_idx
    ON finance.payment_run_items (company_id, invoice_id) WHERE live;
