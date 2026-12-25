-- Sale and disposal of fixed assets (ADR 0145, second part of phase L4 of the accounting plan).

-- Where the profit or loss on a disposal goes. Asked for when the first one is needed.
ALTER TABLE accounting.asset_categories
    ADD COLUMN gain_account_id uuid,
    ADD COLUMN loss_account_id uuid,
    ADD FOREIGN KEY (company_id, gain_account_id) REFERENCES accounting.accounts (company_id, id),
    ADD FOREIGN KEY (company_id, loss_account_id) REFERENCES accounting.accounts (company_id, id);

ALTER TABLE accounting.assets DROP CONSTRAINT assets_status_check;
ALTER TABLE accounting.assets ADD CONSTRAINT assets_status_check
    CHECK (status IN ('draft', 'active', 'disposed'));

-- An asset that was sold or thrown away: what it had cost, what was depreciated by then and what
-- it brought in. At most one per asset that is not undone.
CREATE TABLE accounting.asset_disposals (
    id                   uuid PRIMARY KEY,
    company_id           uuid NOT NULL REFERENCES core.companies(id),
    -- Empty once the asset is deleted, which its draft can be after the disposal was undone: the
    -- entries stay, and the cash flow statement of their periods needs this row.
    asset_id             uuid,
    disposed_on          date NOT NULL,
    value                numeric(18,2) NOT NULL CHECK (value > 0),
    depreciated          numeric(18,2) NOT NULL CHECK (depreciated >= 0 AND depreciated <= value),
    proceeds             numeric(18,2) NOT NULL CHECK (proceeds >= 0),
    -- The accounts of the asset at that time; it can get others after it went back to draft.
    asset_account_id     uuid NOT NULL,
    depreciation_account_id uuid NOT NULL,
    -- The account the sale was booked on.
    proceeds_account_id  uuid,
    entry_id             uuid NOT NULL,
    created_by           uuid NOT NULL REFERENCES core.users(id),
    created_at           timestamptz NOT NULL DEFAULT now(),
    undone_entry_id      uuid,
    undone_by            uuid REFERENCES core.users(id),
    undone_at            timestamptz,
    UNIQUE (company_id, id),
    CHECK ((proceeds > 0) = (proceeds_account_id IS NOT NULL)),
    CHECK (asset_id IS NOT NULL OR undone_at IS NOT NULL),
    CHECK ((undone_at IS NULL) = (undone_entry_id IS NULL)),
    CHECK ((undone_at IS NULL) = (undone_by IS NULL)),
    FOREIGN KEY (company_id, asset_id) REFERENCES accounting.assets (company_id, id),
    FOREIGN KEY (company_id, asset_account_id) REFERENCES accounting.accounts (company_id, id),
    FOREIGN KEY (company_id, depreciation_account_id) REFERENCES accounting.accounts (company_id, id),
    FOREIGN KEY (company_id, proceeds_account_id) REFERENCES accounting.accounts (company_id, id),
    FOREIGN KEY (company_id, entry_id) REFERENCES accounting.journal_entries (company_id, id),
    FOREIGN KEY (company_id, undone_entry_id) REFERENCES accounting.journal_entries (company_id, id)
);
CREATE UNIQUE INDEX asset_disposals_live_idx ON accounting.asset_disposals (company_id, asset_id)
    WHERE undone_at IS NULL;

-- The months a disposal posted itself, up to its day: undoing it takes them back too.
ALTER TABLE accounting.asset_depreciations
    ADD COLUMN disposal_id uuid,
    ADD FOREIGN KEY (company_id, disposal_id) REFERENCES accounting.asset_disposals (company_id, id)
        DEFERRABLE INITIALLY DEFERRED;
