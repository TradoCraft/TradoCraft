-- Bank statements (ADR 0135, phase L3 of the accounting plan): statements imported from CAMT.053
-- and CODA files into a bank journal, one row per movement. A movement is open until an entry in
-- the journal books it; that entry is reconciled with the open items it settles.
-- The company's bank accounts (ADR 0135, decision 13): each with the bank journal that books it.
-- A statement goes into the journal of the account its IBAN names.
CREATE TABLE accounting.bank_accounts (
    id          uuid PRIMARY KEY,
    company_id  uuid NOT NULL REFERENCES core.companies(id),
    journal_id  uuid NOT NULL,
    -- Without spaces, upper case.
    iban        text NOT NULL CHECK (iban ~ '^[A-Z]{2}[0-9]{2}[A-Z0-9]{11,30}$'),
    bic         text NOT NULL DEFAULT '' CHECK (bic ~ '^([A-Z0-9]{8}|[A-Z0-9]{11})?$'),
    currency    char(3) NOT NULL,
    created_at  timestamptz NOT NULL DEFAULT now(),
    UNIQUE (company_id, id),
    UNIQUE (company_id, iban),
    UNIQUE (company_id, journal_id),
    FOREIGN KEY (company_id, journal_id) REFERENCES accounting.journals (company_id, id)
);

CREATE TABLE accounting.bank_statements (
    id               uuid PRIMARY KEY,
    company_id       uuid NOT NULL REFERENCES core.companies(id),
    journal_id       uuid NOT NULL,
    bank_account_id  uuid NOT NULL,
    format           text NOT NULL CHECK (format IN ('camt053', 'coda')),
    -- The bank's identification of the statement; a journal takes it once.
    reference        text NOT NULL CHECK (btrim(reference) <> ''),
    -- The IBAN of the statement's account, as it was.
    account          text NOT NULL,
    currency         char(3) NOT NULL,
    statement_date   date NOT NULL,
    opening_balance  numeric(18,2) NOT NULL,
    closing_balance  numeric(18,2) NOT NULL,
    file_name        text NOT NULL DEFAULT '',
    imported_by      uuid NOT NULL REFERENCES core.users(id),
    imported_at      timestamptz NOT NULL DEFAULT now(),
    UNIQUE (company_id, id),
    UNIQUE (company_id, journal_id, reference),
    FOREIGN KEY (company_id, bank_account_id) REFERENCES accounting.bank_accounts (company_id, id),
    FOREIGN KEY (company_id, journal_id) REFERENCES accounting.journals (company_id, id)
);
CREATE INDEX bank_statements_journal_idx
    ON accounting.bank_statements (company_id, journal_id, statement_date DESC);

CREATE TABLE accounting.bank_statement_lines (
    id                    uuid PRIMARY KEY,
    company_id            uuid NOT NULL,
    statement_id          uuid NOT NULL,
    seq                   integer NOT NULL CHECK (seq > 0),
    booking_date          date NOT NULL,
    value_date            date,
    -- Positive is money in.
    amount                numeric(18,2) NOT NULL,
    counterparty_name     text NOT NULL DEFAULT '',
    counterparty_account  text NOT NULL DEFAULT '',
    structured_reference  text NOT NULL DEFAULT '',
    communication         text NOT NULL DEFAULT '',
    bank_reference        text NOT NULL DEFAULT '',
    -- The payment information id of a batch the bank booked as one amount (CAMT.053 only).
    batch_reference       text NOT NULL DEFAULT '',
    -- The entry that books the movement; none while it is open.
    entry_id              uuid,
    -- The entry is a payment registered by hand that the movement was linked to: undoing the
    -- link leaves it.
    linked                boolean NOT NULL DEFAULT false,
    UNIQUE (company_id, id),
    CHECK (entry_id IS NOT NULL OR NOT linked),
    UNIQUE (statement_id, seq),
    FOREIGN KEY (company_id, statement_id)
        REFERENCES accounting.bank_statements (company_id, id) ON DELETE CASCADE,
    FOREIGN KEY (company_id, entry_id) REFERENCES accounting.journal_entries (company_id, id)
);
CREATE UNIQUE INDEX bank_statement_lines_entry_key
    ON accounting.bank_statement_lines (company_id, entry_id) WHERE entry_id IS NOT NULL;
CREATE INDEX bank_statement_lines_open_idx
    ON accounting.bank_statement_lines (company_id, statement_id) WHERE entry_id IS NULL;
