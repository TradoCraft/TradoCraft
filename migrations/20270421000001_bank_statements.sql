-- Bank statements (ADR 0139, phase L3d of the accounting plan): the company's bank accounts, the
-- statements imported for them, and what each movement became in the ledger.

CREATE TABLE finance.bank_accounts (
    id          uuid PRIMARY KEY,
    company_id  uuid NOT NULL REFERENCES core.companies(id) ON DELETE CASCADE,
    -- Without spaces. A Belgian account in several currencies has one IBAN.
    iban        text NOT NULL,
    currency    char(3) NOT NULL,
    name        text NOT NULL DEFAULT '',
    -- The bank journal the movements are booked in, one per account.
    journal_id  uuid NOT NULL,
    active      boolean NOT NULL DEFAULT true,
    version     bigint NOT NULL DEFAULT 1,
    created_at  timestamptz NOT NULL DEFAULT now(),
    UNIQUE (company_id, id),
    UNIQUE (company_id, iban, currency),
    UNIQUE (company_id, journal_id),
    FOREIGN KEY (company_id, journal_id) REFERENCES accounting.journals (company_id, id)
);
CREATE TRIGGER bank_accounts_bump_version BEFORE UPDATE ON finance.bank_accounts
    FOR EACH ROW EXECUTE FUNCTION core.bump_row_version();

CREATE TABLE finance.bank_statements (
    id               uuid PRIMARY KEY,
    company_id       uuid NOT NULL REFERENCES core.companies(id) ON DELETE CASCADE,
    bank_account_id  uuid NOT NULL,
    format           text NOT NULL CHECK (format IN ('coda', 'camt053')),
    -- The bank's own number, which starts again every year.
    number           text NOT NULL DEFAULT '',
    opening_date     date NOT NULL,
    opening_balance  numeric(18,2) NOT NULL,
    statement_date   date NOT NULL,
    closing_balance  numeric(18,2) NOT NULL,
    file_name        text NOT NULL DEFAULT '',
    -- The number, date, balances and movements: the same statement is not imported twice.
    fingerprint      text NOT NULL,
    imported_by      uuid NOT NULL REFERENCES core.users(id),
    -- Not now(): of two imports at once, the one that waited for the account is the later one.
    imported_at      timestamptz NOT NULL DEFAULT clock_timestamp(),
    UNIQUE (company_id, id),
    UNIQUE (company_id, bank_account_id, fingerprint),
    FOREIGN KEY (company_id, bank_account_id) REFERENCES finance.bank_accounts (company_id, id)
);
CREATE INDEX bank_statements_date_idx
    ON finance.bank_statements (company_id, bank_account_id, statement_date DESC);

CREATE TABLE finance.bank_statement_lines (
    id                    uuid PRIMARY KEY,
    company_id            uuid NOT NULL REFERENCES core.companies(id) ON DELETE CASCADE,
    statement_id          uuid NOT NULL,
    position              integer NOT NULL,
    booking_date          date NOT NULL,
    value_date            date,
    -- In the currency of the account, positive for money received.
    amount                numeric(18,2) NOT NULL,
    bank_reference        text NOT NULL DEFAULT '',
    counterparty_name     text NOT NULL DEFAULT '',
    counterparty_account  text NOT NULL DEFAULT '',
    -- A structured payment reference without separators.
    reference             text NOT NULL DEFAULT '',
    communication         text NOT NULL DEFAULT '',
    -- The movements of a batch: amount, name, account, reference, communication.
    details               jsonb NOT NULL DEFAULT '[]',
    -- The same movement on a statement imported before, which overlaps this one. Nothing is left
    -- to do for it.
    duplicate_of          uuid,
    -- It may be that movement, or another payment of the same day and amount: a person says which.
    maybe_duplicate_of    uuid,
    -- What it became: an entry made for it, or a payment that was registered before. The line is
    -- the one on the account of the bank. A reversed entry leaves the movement open again.
    resolution            text CHECK (resolution IN ('booked', 'linked')),
    ledger_line_id        uuid,
    resolved_by           uuid REFERENCES core.users(id),
    resolved_at           timestamptz,
    UNIQUE (company_id, id),
    UNIQUE (statement_id, position),
    -- A payment is on the statement once.
    UNIQUE (company_id, ledger_line_id),
    CHECK ((resolution IS NULL) = (ledger_line_id IS NULL)),
    FOREIGN KEY (company_id, statement_id)
        REFERENCES finance.bank_statements (company_id, id) ON DELETE CASCADE,
    CHECK (duplicate_of IS NULL OR ledger_line_id IS NULL),
    CHECK (maybe_duplicate_of IS NULL OR (duplicate_of IS NULL AND ledger_line_id IS NULL)),
    FOREIGN KEY (company_id, maybe_duplicate_of)
        REFERENCES finance.bank_statement_lines (company_id, id) ON DELETE SET NULL (maybe_duplicate_of),
    FOREIGN KEY (company_id, duplicate_of)
        REFERENCES finance.bank_statement_lines (company_id, id) ON DELETE SET NULL (duplicate_of),
    FOREIGN KEY (company_id, ledger_line_id) REFERENCES accounting.journal_lines (company_id, id)
);
CREATE INDEX bank_statement_lines_duplicate_idx
    ON finance.bank_statement_lines (company_id, duplicate_of) WHERE duplicate_of IS NOT NULL;
CREATE INDEX bank_statement_lines_maybe_duplicate_idx
    ON finance.bank_statement_lines (company_id, maybe_duplicate_of) WHERE maybe_duplicate_of IS NOT NULL;
-- Which partner an account belongs to is learned from the movements that were booked.
CREATE INDEX bank_statement_lines_account_idx
    ON finance.bank_statement_lines (company_id, counterparty_account)
    WHERE counterparty_account <> '' AND ledger_line_id IS NOT NULL;

-- Whether an entry is undone: its reversal counts, unless that was reversed too, and so on.
CREATE FUNCTION accounting.is_reversed(company uuid, entry uuid) RETURNS boolean
LANGUAGE sql STABLE AS $$
    WITH RECURSIVE chain (id, n) AS (
        SELECT entry, 0
        UNION ALL
        SELECT v.id, c.n + 1
          FROM chain c
          JOIN accounting.journal_entries v ON v.company_id = company AND v.reversed_of = c.id
    )
    SELECT max(n) % 2 = 1 FROM chain
$$;
