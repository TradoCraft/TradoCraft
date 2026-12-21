-- General ledger core (ADR 0123, phase L1): chart of accounts, fiscal years and periods, journals,
-- double-entry journal entries with analytic dimensions, and the balance projections.
--
-- Invariants kept by the database:
--   * a posted entry and its lines are immutable (corrections are reversal entries);
--   * a posted entry balances: debits = credits, checked when the transaction commits;
--   * a line is either a debit or a credit, never both, never negative.

CREATE SCHEMA IF NOT EXISTS accounting;

-- ---------------------------------------------------------------------------------------------
-- Settings per company: the lock date (nothing can be posted on or before it).
-- ---------------------------------------------------------------------------------------------
CREATE TABLE accounting.settings (
    company_id  uuid PRIMARY KEY REFERENCES core.companies(id),
    -- export: the ledger is kept and exported; book_of_record: TradoCraft is the statutory ledger.
    mode        text NOT NULL DEFAULT 'export' CHECK (mode IN ('export', 'book_of_record')),
    lock_date   date,
    updated_at  timestamptz NOT NULL DEFAULT now()
);

-- ---------------------------------------------------------------------------------------------
-- Chart of accounts
-- ---------------------------------------------------------------------------------------------
CREATE TABLE accounting.accounts (
    id                 uuid PRIMARY KEY,
    company_id         uuid NOT NULL REFERENCES core.companies(id),
    code               text NOT NULL CHECK (btrim(code) <> '' AND length(code) <= 32),
    name               text NOT NULL CHECK (btrim(name) <> ''),
    -- Names in other languages: {"nl": "...", "fr": "..."}.
    name_translations  jsonb NOT NULL DEFAULT '{}'::jsonb CHECK (jsonb_typeof(name_translations) = 'object'),
    kind               text NOT NULL CHECK (kind IN ('asset', 'liability', 'equity', 'income', 'expense')),
    -- receivable, payable, bank, cash, stock, vat, fixed_asset, ... ('' for none).
    subkind            text NOT NULL DEFAULT '' CHECK (subkind ~ '^[a-z_]*$'),
    reconcilable       boolean NOT NULL DEFAULT false,
    active             boolean NOT NULL DEFAULT true,
    parent_id          uuid,
    version            bigint NOT NULL DEFAULT 1,
    created_at         timestamptz NOT NULL DEFAULT now(),
    updated_at         timestamptz NOT NULL DEFAULT now(),
    UNIQUE (company_id, code),
    UNIQUE (company_id, id),
    FOREIGN KEY (company_id, parent_id) REFERENCES accounting.accounts (company_id, id),
    CHECK (parent_id IS NULL OR parent_id <> id)
);
CREATE TRIGGER accounts_bump_version BEFORE UPDATE ON accounting.accounts
    FOR EACH ROW EXECUTE FUNCTION core.bump_row_version();

-- ---------------------------------------------------------------------------------------------
-- Fiscal years and their (monthly) periods
-- ---------------------------------------------------------------------------------------------
CREATE TABLE accounting.fiscal_years (
    id          uuid PRIMARY KEY,
    company_id  uuid NOT NULL REFERENCES core.companies(id),
    name        text NOT NULL CHECK (btrim(name) <> ''),
    start_date  date NOT NULL,
    end_date    date NOT NULL,
    created_at  timestamptz NOT NULL DEFAULT now(),
    CHECK (end_date >= start_date),
    UNIQUE (company_id, name),
    UNIQUE (company_id, id)
);

CREATE TABLE accounting.fiscal_periods (
    id              uuid PRIMARY KEY,
    company_id      uuid NOT NULL REFERENCES core.companies(id),
    fiscal_year_id  uuid NOT NULL,
    number          integer NOT NULL CHECK (number >= 1),
    start_date      date NOT NULL,
    end_date        date NOT NULL,
    -- open: anything can be posted; closed: nothing (an accountant can reopen it); locked: final.
    status          text NOT NULL DEFAULT 'open' CHECK (status IN ('open', 'closed', 'locked')),
    updated_at      timestamptz NOT NULL DEFAULT now(),
    CHECK (end_date >= start_date),
    UNIQUE (fiscal_year_id, number),
    UNIQUE (company_id, id),
    FOREIGN KEY (company_id, fiscal_year_id) REFERENCES accounting.fiscal_years (company_id, id) ON DELETE CASCADE
);

-- ---------------------------------------------------------------------------------------------
-- Journals: each numbers its posted entries per year without gaps (core.number_sequences).
-- ---------------------------------------------------------------------------------------------
CREATE TABLE accounting.journals (
    id          uuid PRIMARY KEY,
    company_id  uuid NOT NULL REFERENCES core.companies(id),
    code        text NOT NULL CHECK (code ~ '^[A-Z0-9_-]{1,10}$'),
    name        text NOT NULL CHECK (btrim(name) <> ''),
    kind        text NOT NULL CHECK (kind IN ('sales', 'purchase', 'bank', 'cash', 'stock', 'general', 'opening', 'closing')),
    -- The account a bank or cash journal books against.
    default_account_id  uuid,
    active      boolean NOT NULL DEFAULT true,
    version     bigint NOT NULL DEFAULT 1,
    created_at  timestamptz NOT NULL DEFAULT now(),
    UNIQUE (company_id, code),
    UNIQUE (company_id, id),
    FOREIGN KEY (company_id, default_account_id) REFERENCES accounting.accounts (company_id, id)
);
CREATE TRIGGER journals_bump_version BEFORE UPDATE ON accounting.journals
    FOR EACH ROW EXECUTE FUNCTION core.bump_row_version();

-- ---------------------------------------------------------------------------------------------
-- Analytic dimensions (cost centre, project, division and those a company adds) and their values.
-- ---------------------------------------------------------------------------------------------
CREATE TABLE accounting.analytic_dimensions (
    id          uuid PRIMARY KEY,
    company_id  uuid NOT NULL REFERENCES core.companies(id),
    code        text NOT NULL CHECK (code ~ '^[a-z][a-z0-9_]{0,31}$'),
    name        text NOT NULL CHECK (btrim(name) <> ''),
    active      boolean NOT NULL DEFAULT true,
    created_at  timestamptz NOT NULL DEFAULT now(),
    UNIQUE (company_id, code),
    UNIQUE (company_id, id)
);

CREATE TABLE accounting.analytic_accounts (
    id            uuid PRIMARY KEY,
    company_id    uuid NOT NULL REFERENCES core.companies(id),
    dimension_id  uuid NOT NULL,
    code          text NOT NULL CHECK (btrim(code) <> '' AND length(code) <= 32),
    name          text NOT NULL CHECK (btrim(name) <> ''),
    active        boolean NOT NULL DEFAULT true,
    created_at    timestamptz NOT NULL DEFAULT now(),
    UNIQUE (dimension_id, code),
    UNIQUE (company_id, id),
    UNIQUE (dimension_id, id),
    FOREIGN KEY (company_id, dimension_id) REFERENCES accounting.analytic_dimensions (company_id, id)
);

-- A dimension that lines must carry: on one account, or on every account of a kind.
CREATE TABLE accounting.analytic_requirements (
    id            uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    company_id    uuid NOT NULL REFERENCES core.companies(id),
    dimension_id  uuid NOT NULL,
    account_kind  text CHECK (account_kind IN ('asset', 'liability', 'equity', 'income', 'expense')),
    account_id    uuid,
    CHECK ((account_kind IS NULL) <> (account_id IS NULL)),
    FOREIGN KEY (company_id, dimension_id) REFERENCES accounting.analytic_dimensions (company_id, id) ON DELETE CASCADE,
    FOREIGN KEY (company_id, account_id) REFERENCES accounting.accounts (company_id, id) ON DELETE CASCADE
);
CREATE UNIQUE INDEX analytic_requirements_key_idx ON accounting.analytic_requirements
    (company_id, dimension_id, COALESCE(account_kind, ''), COALESCE(account_id, '00000000-0000-0000-0000-000000000000'::uuid));

-- ---------------------------------------------------------------------------------------------
-- Entries and lines
-- ---------------------------------------------------------------------------------------------
CREATE TABLE accounting.journal_entries (
    id           uuid PRIMARY KEY,
    company_id   uuid NOT NULL REFERENCES core.companies(id),
    journal_id   uuid NOT NULL,
    -- Given when the entry is posted: JOURNAL/YEAR/NNNNN, gapless per journal and year.
    number       text,
    entry_date   date NOT NULL,
    period_id    uuid,
    status       text NOT NULL DEFAULT 'draft' CHECK (status IN ('draft', 'posted')),
    reference    text NOT NULL DEFAULT '',
    memo         text NOT NULL DEFAULT '',
    -- The document that generated the entry, and what for (an invoice can have several).
    source_type  text,
    source_id    uuid,
    purpose      text NOT NULL DEFAULT '',
    reversed_of  uuid UNIQUE,
    created_by   uuid NOT NULL REFERENCES core.users(id),
    posted_by    uuid REFERENCES core.users(id),
    posted_at    timestamptz,
    version      bigint NOT NULL DEFAULT 1,
    created_at   timestamptz NOT NULL DEFAULT now(),
    updated_at   timestamptz NOT NULL DEFAULT now(),
    UNIQUE (company_id, id),
    UNIQUE (company_id, number),
    FOREIGN KEY (company_id, journal_id) REFERENCES accounting.journals (company_id, id),
    FOREIGN KEY (company_id, period_id) REFERENCES accounting.fiscal_periods (company_id, id),
    FOREIGN KEY (company_id, reversed_of) REFERENCES accounting.journal_entries (company_id, id),
    CHECK ((source_type IS NULL) = (source_id IS NULL)),
    CHECK ((status = 'posted') = (number IS NOT NULL AND period_id IS NOT NULL AND posted_at IS NOT NULL))
);
-- Posting a document twice returns the existing entry.
CREATE UNIQUE INDEX journal_entries_source_idx ON accounting.journal_entries
    (company_id, source_type, source_id, purpose) WHERE source_type IS NOT NULL;
CREATE INDEX journal_entries_date_idx ON accounting.journal_entries (company_id, entry_date DESC);
CREATE INDEX journal_entries_journal_idx ON accounting.journal_entries (company_id, journal_id, entry_date DESC);
CREATE TRIGGER journal_entries_bump_version BEFORE UPDATE ON accounting.journal_entries
    FOR EACH ROW EXECUTE FUNCTION core.bump_row_version();

CREATE TABLE accounting.journal_lines (
    id               uuid PRIMARY KEY,
    company_id       uuid NOT NULL REFERENCES core.companies(id),
    entry_id         uuid NOT NULL,
    line_no          integer NOT NULL CHECK (line_no >= 1),
    account_id       uuid NOT NULL,
    label            text NOT NULL DEFAULT '',
    -- Company currency.
    debit            numeric(18,2) NOT NULL DEFAULT 0 CHECK (debit >= 0),
    credit           numeric(18,2) NOT NULL DEFAULT 0 CHECK (credit >= 0),
    -- The amount in the document currency (signed: positive for a debit), with its rate.
    amount_currency  numeric(18,2),
    currency         char(3),
    rate             numeric(18,8) CHECK (rate > 0),
    -- customer | supplier, and its id.
    partner_type     text CHECK (partner_type IN ('customer', 'supplier')),
    partner_id       uuid,
    tax_code         text,
    tax_tags         text[] NOT NULL DEFAULT '{}',
    due_date         date,
    UNIQUE (entry_id, line_no),
    UNIQUE (company_id, id),
    FOREIGN KEY (company_id, entry_id) REFERENCES accounting.journal_entries (company_id, id) ON DELETE CASCADE,
    FOREIGN KEY (company_id, account_id) REFERENCES accounting.accounts (company_id, id),
    CHECK (debit = 0 OR credit = 0),
    CHECK (debit > 0 OR credit > 0),
    CHECK ((currency IS NULL) = (amount_currency IS NULL) AND (currency IS NULL) = (rate IS NULL)),
    CHECK ((partner_type IS NULL) = (partner_id IS NULL))
);
CREATE INDEX journal_lines_account_idx ON accounting.journal_lines (company_id, account_id);
CREATE INDEX journal_lines_partner_idx ON accounting.journal_lines (company_id, partner_type, partner_id) WHERE partner_id IS NOT NULL;

CREATE TABLE accounting.journal_line_analytics (
    line_id              uuid NOT NULL,
    company_id           uuid NOT NULL REFERENCES core.companies(id),
    dimension_id         uuid NOT NULL,
    analytic_account_id  uuid NOT NULL,
    PRIMARY KEY (line_id, dimension_id),
    FOREIGN KEY (company_id, line_id) REFERENCES accounting.journal_lines (company_id, id) ON DELETE CASCADE,
    FOREIGN KEY (dimension_id, analytic_account_id) REFERENCES accounting.analytic_accounts (dimension_id, id)
);
CREATE INDEX journal_line_analytics_account_idx ON accounting.journal_line_analytics (analytic_account_id);

-- Posted entries are immutable: only a draft can change or go, and posting is one-way.
CREATE FUNCTION accounting.guard_posted_entry() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    IF OLD.status = 'posted' THEN
        RAISE EXCEPTION 'posted journal entry % is immutable: post a reversal instead', OLD.number
            USING ERRCODE = 'restrict_violation';
    END IF;
    RETURN CASE WHEN TG_OP = 'DELETE' THEN OLD ELSE NEW END;
END $$;
CREATE TRIGGER journal_entries_immutable BEFORE UPDATE OR DELETE ON accounting.journal_entries
    FOR EACH ROW EXECUTE FUNCTION accounting.guard_posted_entry();

-- The line and analytic guards check the entry a row leaves and the one it joins, and hold both
-- with FOR SHARE until the commit: posting updates the entry, so it waits for a line writer
-- that saw a draft, and a line writer waits for a posting in progress and then sees it posted.
CREATE FUNCTION accounting.guard_posted_line() RETURNS trigger LANGUAGE plpgsql AS $$
DECLARE
    old_entry uuid := CASE WHEN TG_OP <> 'INSERT' THEN OLD.entry_id END;
    new_entry uuid := CASE WHEN TG_OP <> 'DELETE' THEN NEW.entry_id END;
BEGIN
    PERFORM 1 FROM accounting.journal_entries
      WHERE id IN (old_entry, new_entry) ORDER BY id FOR SHARE;
    IF EXISTS (SELECT 1 FROM accounting.journal_entries
                WHERE id IN (old_entry, new_entry) AND status = 'posted') THEN
        RAISE EXCEPTION 'the lines of a posted journal entry are immutable'
            USING ERRCODE = 'restrict_violation';
    END IF;
    RETURN CASE WHEN TG_OP = 'DELETE' THEN OLD ELSE NEW END;
END $$;
CREATE TRIGGER journal_lines_immutable BEFORE INSERT OR UPDATE OR DELETE ON accounting.journal_lines
    FOR EACH ROW EXECUTE FUNCTION accounting.guard_posted_line();

CREATE FUNCTION accounting.guard_posted_analytic() RETURNS trigger LANGUAGE plpgsql AS $$
DECLARE
    old_line uuid := CASE WHEN TG_OP <> 'INSERT' THEN OLD.line_id END;
    new_line uuid := CASE WHEN TG_OP <> 'DELETE' THEN NEW.line_id END;
BEGIN
    -- Hold the lines first: moving a line to another entry updates it, so it waits for this
    -- writer, and the entries are then looked up as they are after any move that committed.
    PERFORM 1 FROM accounting.journal_lines
      WHERE id IN (old_line, new_line) ORDER BY id FOR SHARE;
    PERFORM 1 FROM accounting.journal_entries
      WHERE id IN (SELECT entry_id FROM accounting.journal_lines WHERE id IN (old_line, new_line))
      ORDER BY id FOR SHARE;
    IF EXISTS (SELECT 1 FROM accounting.journal_lines l
                 JOIN accounting.journal_entries e ON e.id = l.entry_id
                WHERE l.id IN (old_line, new_line) AND e.status = 'posted') THEN
        RAISE EXCEPTION 'the analytics of a posted journal entry are immutable'
            USING ERRCODE = 'restrict_violation';
    END IF;
    RETURN CASE WHEN TG_OP = 'DELETE' THEN OLD ELSE NEW END;
END $$;
CREATE TRIGGER journal_line_analytics_immutable BEFORE INSERT OR UPDATE OR DELETE ON accounting.journal_line_analytics
    FOR EACH ROW EXECUTE FUNCTION accounting.guard_posted_analytic();
CREATE FUNCTION accounting.no_truncate() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    RAISE EXCEPTION 'the journal is append-only' USING ERRCODE = 'restrict_violation';
END $$;
CREATE TRIGGER journal_entries_no_truncate BEFORE TRUNCATE ON accounting.journal_entries
    FOR EACH STATEMENT EXECUTE FUNCTION accounting.no_truncate();
CREATE TRIGGER journal_lines_no_truncate BEFORE TRUNCATE ON accounting.journal_lines
    FOR EACH STATEMENT EXECUTE FUNCTION accounting.no_truncate();
CREATE TRIGGER journal_line_analytics_no_truncate BEFORE TRUNCATE ON accounting.journal_line_analytics
    FOR EACH STATEMENT EXECUTE FUNCTION accounting.no_truncate();

-- Balance: when an entry is posted, its debits equal its credits and it has at least two lines.
-- Deferred to the commit, so the lines and the status can be written in any order.
CREATE FUNCTION accounting.check_entry_balance() RETURNS trigger LANGUAGE plpgsql AS $$
DECLARE
    d numeric;
    c numeric;
    n integer;
BEGIN
    IF NEW.status <> 'posted' THEN
        RETURN NULL;
    END IF;
    SELECT COALESCE(sum(debit), 0), COALESCE(sum(credit), 0), count(*)
      INTO d, c, n
      FROM accounting.journal_lines WHERE entry_id = NEW.id;
    IF d <> c OR n < 2 THEN
        RAISE EXCEPTION 'journal entry % does not balance: debit %, credit %, % lines', NEW.number, d, c, n
            USING ERRCODE = 'check_violation';
    END IF;
    RETURN NULL;
END $$;
CREATE CONSTRAINT TRIGGER journal_entries_balance AFTER INSERT OR UPDATE ON accounting.journal_entries
    DEFERRABLE INITIALLY DEFERRED
    FOR EACH ROW EXECUTE FUNCTION accounting.check_entry_balance();

-- ---------------------------------------------------------------------------------------------
-- Projections of the posted lines, written in the posting transaction. Can be rebuilt.
-- partner_id is the nil uuid for lines without a partner.
-- ---------------------------------------------------------------------------------------------
CREATE TABLE accounting.account_balances (
    company_id  uuid NOT NULL REFERENCES core.companies(id),
    account_id  uuid NOT NULL,
    period_id   uuid NOT NULL,
    partner_id  uuid NOT NULL DEFAULT '00000000-0000-0000-0000-000000000000',
    debit       numeric(20,2) NOT NULL DEFAULT 0,
    credit      numeric(20,2) NOT NULL DEFAULT 0,
    PRIMARY KEY (company_id, account_id, period_id, partner_id),
    FOREIGN KEY (company_id, account_id) REFERENCES accounting.accounts (company_id, id),
    FOREIGN KEY (company_id, period_id) REFERENCES accounting.fiscal_periods (company_id, id)
);

CREATE TABLE accounting.analytic_balances (
    company_id           uuid NOT NULL REFERENCES core.companies(id),
    account_id           uuid NOT NULL,
    period_id            uuid NOT NULL,
    analytic_account_id  uuid NOT NULL,
    debit                numeric(20,2) NOT NULL DEFAULT 0,
    credit               numeric(20,2) NOT NULL DEFAULT 0,
    PRIMARY KEY (company_id, account_id, period_id, analytic_account_id),
    FOREIGN KEY (company_id, account_id) REFERENCES accounting.accounts (company_id, id),
    FOREIGN KEY (company_id, period_id) REFERENCES accounting.fiscal_periods (company_id, id),
    FOREIGN KEY (company_id, analytic_account_id) REFERENCES accounting.analytic_accounts (company_id, id)
);
