-- Budgets per account and analytic value (ADR 0146, phase L5 of the accounting plan).

CREATE TABLE accounting.budgets (
    id              uuid PRIMARY KEY,
    company_id      uuid NOT NULL REFERENCES core.companies(id),
    fiscal_year_id  uuid NOT NULL,
    name            text NOT NULL CHECK (btrim(name) <> ''),
    notes           text NOT NULL DEFAULT '',
    -- An approved budget does not change; it can go back to draft.
    status          text NOT NULL DEFAULT 'draft' CHECK (status IN ('draft', 'approved')),
    approved_by     uuid REFERENCES core.users(id),
    approved_at     timestamptz,
    version         bigint NOT NULL DEFAULT 1,
    created_by      uuid NOT NULL REFERENCES core.users(id),
    created_at      timestamptz NOT NULL DEFAULT now(),
    updated_at      timestamptz NOT NULL DEFAULT now(),
    UNIQUE (company_id, id),
    UNIQUE (company_id, fiscal_year_id, name),
    CHECK ((status = 'approved') = (approved_at IS NOT NULL)),
    CHECK ((approved_at IS NULL) = (approved_by IS NULL)),
    FOREIGN KEY (company_id, fiscal_year_id) REFERENCES accounting.fiscal_years (company_id, id)
);
CREATE TRIGGER budgets_bump_version BEFORE UPDATE ON accounting.budgets
    FOR EACH ROW EXECUTE FUNCTION core.bump_row_version();

-- What is planned on an income or expense account, for the analytic values of the line together.
-- The lines of an account add up: one without values is for what has none.
CREATE TABLE accounting.budget_lines (
    id             uuid PRIMARY KEY,
    company_id     uuid NOT NULL REFERENCES core.companies(id),
    budget_id      uuid NOT NULL,
    account_id     uuid NOT NULL,
    -- The ids of its analytic accounts in order, so that a combination is there once.
    analytic_key   text NOT NULL DEFAULT '',
    notes          text NOT NULL DEFAULT '',
    version        bigint NOT NULL DEFAULT 1,
    created_at     timestamptz NOT NULL DEFAULT now(),
    updated_at     timestamptz NOT NULL DEFAULT now(),
    UNIQUE (company_id, id),
    UNIQUE (budget_id, account_id, analytic_key),
    FOREIGN KEY (company_id, budget_id) REFERENCES accounting.budgets (company_id, id) ON DELETE CASCADE,
    FOREIGN KEY (company_id, account_id) REFERENCES accounting.accounts (company_id, id)
);
CREATE INDEX budget_lines_account_idx ON accounting.budget_lines (company_id, account_id);
CREATE TRIGGER budget_lines_bump_version BEFORE UPDATE ON accounting.budget_lines
    FOR EACH ROW EXECUTE FUNCTION core.bump_row_version();

-- At most one analytic account per dimension, as on a journal line.
CREATE TABLE accounting.budget_line_analytics (
    company_id           uuid NOT NULL REFERENCES core.companies(id),
    line_id              uuid NOT NULL,
    dimension_id         uuid NOT NULL,
    analytic_account_id  uuid NOT NULL,
    PRIMARY KEY (line_id, dimension_id),
    FOREIGN KEY (company_id, line_id) REFERENCES accounting.budget_lines (company_id, id) ON DELETE CASCADE,
    FOREIGN KEY (company_id, dimension_id) REFERENCES accounting.analytic_dimensions (company_id, id),
    FOREIGN KEY (dimension_id, analytic_account_id) REFERENCES accounting.analytic_accounts (dimension_id, id)
);

-- Per period, in company currency: positive for a revenue on an income account and for a cost on
-- an expense account. A period without a row has no budget.
CREATE TABLE accounting.budget_amounts (
    company_id  uuid NOT NULL REFERENCES core.companies(id),
    line_id     uuid NOT NULL,
    period_id   uuid NOT NULL,
    amount      numeric(18,2) NOT NULL,
    PRIMARY KEY (line_id, period_id),
    FOREIGN KEY (company_id, line_id) REFERENCES accounting.budget_lines (company_id, id) ON DELETE CASCADE,
    FOREIGN KEY (company_id, period_id) REFERENCES accounting.fiscal_periods (company_id, id)
);
