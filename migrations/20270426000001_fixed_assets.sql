-- Fixed assets and their depreciation (ADR 0143, phase L4 of the accounting plan).

-- What the assets of a kind have in common: their accounts, and the defaults of a new asset.
CREATE TABLE accounting.asset_categories (
    id                       uuid PRIMARY KEY,
    company_id               uuid NOT NULL REFERENCES core.companies(id),
    name                     text NOT NULL CHECK (btrim(name) <> ''),
    -- Holds what the assets cost.
    asset_account_id         uuid NOT NULL,
    -- Holds what was depreciated so far (a credit).
    depreciation_account_id  uuid NOT NULL,
    expense_account_id       uuid NOT NULL,
    method                   text NOT NULL CHECK (method IN ('straight_line', 'declining_balance')),
    life_months              integer NOT NULL CHECK (life_months BETWEEN 1 AND 1200),
    -- Percent per year of the book value; without it, twice the straight-line rate.
    declining_rate           numeric(5,2) CHECK (declining_rate > 0 AND declining_rate <= 100),
    -- The first month counts in full (month) or by its days (day).
    proration                text NOT NULL DEFAULT 'month' CHECK (proration IN ('month', 'day')),
    active                   boolean NOT NULL DEFAULT true,
    version                  bigint NOT NULL DEFAULT 1,
    created_at               timestamptz NOT NULL DEFAULT now(),
    updated_at               timestamptz NOT NULL DEFAULT now(),
    UNIQUE (company_id, id),
    UNIQUE (company_id, name),
    CHECK (method = 'declining_balance' OR declining_rate IS NULL),
    FOREIGN KEY (company_id, asset_account_id) REFERENCES accounting.accounts (company_id, id),
    FOREIGN KEY (company_id, depreciation_account_id) REFERENCES accounting.accounts (company_id, id),
    FOREIGN KEY (company_id, expense_account_id) REFERENCES accounting.accounts (company_id, id)
);
CREATE TRIGGER asset_categories_bump_version BEFORE UPDATE ON accounting.asset_categories
    FOR EACH ROW EXECUTE FUNCTION core.bump_row_version();

CREATE TABLE accounting.assets (
    id                       uuid PRIMARY KEY,
    company_id               uuid NOT NULL REFERENCES core.companies(id),
    number                   text NOT NULL,
    name                     text NOT NULL CHECK (btrim(name) <> ''),
    notes                    text NOT NULL DEFAULT '',
    category_id              uuid NOT NULL,
    status                   text NOT NULL DEFAULT 'draft' CHECK (status IN ('draft', 'active')),
    -- Taken from the category while a draft, fixed once the asset is active.
    asset_account_id         uuid NOT NULL,
    depreciation_account_id  uuid NOT NULL,
    expense_account_id       uuid NOT NULL,
    -- In the company currency, as every amount here.
    value                    numeric(18,2) NOT NULL CHECK (value > 0),
    salvage_value            numeric(18,2) NOT NULL DEFAULT 0 CHECK (salvage_value >= 0),
    start_date               date NOT NULL,
    method                   text NOT NULL CHECK (method IN ('straight_line', 'declining_balance')),
    life_months              integer NOT NULL CHECK (life_months BETWEEN 1 AND 1200),
    declining_rate           numeric(5,2) CHECK (declining_rate > 0 AND declining_rate <= 100),
    proration                text NOT NULL CHECK (proration IN ('month', 'day')),
    -- An asset that another program depreciated before: how much, up to and including which day.
    prior_depreciation       numeric(18,2) NOT NULL DEFAULT 0 CHECK (prior_depreciation >= 0),
    prior_until              date,
    -- The document it was bought with, such as a supplier invoice and its line.
    source_type              text,
    source_id                uuid,
    source_line_id           uuid,
    -- The account the purchase was booked on: activating the asset moves its value from there to
    -- the asset account. Without it, the value is on the asset account already.
    from_account_id          uuid,
    acquisition_entry_id     uuid,
    -- How often it was activated: each time posts its own entry.
    activations              integer NOT NULL DEFAULT 0,
    created_by               uuid NOT NULL REFERENCES core.users(id),
    version                  bigint NOT NULL DEFAULT 1,
    created_at               timestamptz NOT NULL DEFAULT now(),
    updated_at               timestamptz NOT NULL DEFAULT now(),
    UNIQUE (company_id, id),
    UNIQUE (company_id, number),
    CHECK (salvage_value < value),
    CHECK (prior_depreciation <= value - salvage_value),
    CHECK ((prior_depreciation > 0) = (prior_until IS NOT NULL)),
    CHECK (method = 'declining_balance' OR declining_rate IS NULL),
    CHECK ((source_type IS NULL) = (source_id IS NULL)),
    CHECK (source_line_id IS NULL OR source_id IS NOT NULL),
    CHECK (acquisition_entry_id IS NULL OR status <> 'draft'),
    FOREIGN KEY (company_id, category_id) REFERENCES accounting.asset_categories (company_id, id),
    FOREIGN KEY (company_id, asset_account_id) REFERENCES accounting.accounts (company_id, id),
    FOREIGN KEY (company_id, depreciation_account_id) REFERENCES accounting.accounts (company_id, id),
    FOREIGN KEY (company_id, expense_account_id) REFERENCES accounting.accounts (company_id, id),
    FOREIGN KEY (company_id, from_account_id) REFERENCES accounting.accounts (company_id, id),
    FOREIGN KEY (company_id, acquisition_entry_id) REFERENCES accounting.journal_entries (company_id, id)
);
CREATE INDEX assets_category_idx ON accounting.assets (company_id, category_id);
CREATE INDEX assets_source_idx ON accounting.assets (company_id, source_type, source_id)
 WHERE source_type IS NOT NULL;
CREATE TRIGGER assets_bump_version BEFORE UPDATE ON accounting.assets
    FOR EACH ROW EXECUTE FUNCTION core.bump_row_version();

-- The analytic accounts of an asset, at most one per dimension.
CREATE TABLE accounting.asset_analytics (
    company_id           uuid NOT NULL REFERENCES core.companies(id),
    asset_id             uuid NOT NULL,
    dimension_id         uuid NOT NULL,
    analytic_account_id  uuid NOT NULL,
    PRIMARY KEY (asset_id, dimension_id),
    FOREIGN KEY (company_id, asset_id) REFERENCES accounting.assets (company_id, id) ON DELETE CASCADE,
    FOREIGN KEY (company_id, dimension_id) REFERENCES accounting.analytic_dimensions (company_id, id),
    FOREIGN KEY (dimension_id, analytic_account_id) REFERENCES accounting.analytic_accounts (dimension_id, id)
);

-- The depreciation that was posted, one row per asset and month. What is still to come is worked
-- out from the asset and these rows (crates/accounting/src/depreciation.rs).
CREATE TABLE accounting.asset_depreciations (
    id               uuid PRIMARY KEY,
    company_id       uuid NOT NULL REFERENCES core.companies(id),
    asset_id         uuid NOT NULL,
    -- The last day of the month it is for.
    month_end        date NOT NULL,
    amount           numeric(18,2) NOT NULL CHECK (amount > 0),
    -- Later than month_end when that month was closed.
    entry_id         uuid NOT NULL,
    created_by       uuid NOT NULL REFERENCES core.users(id),
    created_at       timestamptz NOT NULL DEFAULT now(),
    undone_entry_id  uuid,
    undone_by        uuid REFERENCES core.users(id),
    undone_at        timestamptz,
    UNIQUE (company_id, id),
    CHECK ((undone_at IS NULL) = (undone_entry_id IS NULL)),
    CHECK ((undone_at IS NULL) = (undone_by IS NULL)),
    FOREIGN KEY (company_id, asset_id) REFERENCES accounting.assets (company_id, id),
    FOREIGN KEY (company_id, entry_id) REFERENCES accounting.journal_entries (company_id, id),
    FOREIGN KEY (company_id, undone_entry_id) REFERENCES accounting.journal_entries (company_id, id)
);
CREATE UNIQUE INDEX asset_depreciations_live_idx ON accounting.asset_depreciations
    (company_id, asset_id, month_end) WHERE undone_at IS NULL;

-- The worker posts the depreciation of each month that has ended, in the name of who switched it
-- on, and tries once a day.
ALTER TABLE accounting.settings
    ADD COLUMN automatic_depreciation boolean NOT NULL DEFAULT false,
    ADD COLUMN depreciation_user_id uuid REFERENCES core.users(id),
    ADD COLUMN depreciation_checked_on date,
    -- Why the last automatic run left something undone; empty when it did not.
    ADD COLUMN depreciation_problem text NOT NULL DEFAULT '',
    ADD CONSTRAINT settings_depreciation_user_check
        CHECK (NOT automatic_depreciation OR depreciation_user_id IS NOT NULL);
