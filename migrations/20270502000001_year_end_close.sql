-- Year-end close (ADR 0149, phase L8 of the accounting plan).

-- The equity account that takes the result of a closed year. It starts on the account of the
-- generic chart, where the company has it.
ALTER TABLE accounting.account_mappings DROP CONSTRAINT account_mappings_role_check;
ALTER TABLE accounting.account_mappings ADD CONSTRAINT account_mappings_role_check CHECK (role IN (
    'receivable', 'payable', 'sales_goods', 'sales_services', 'stock',
    'goods_received_not_invoiced', 'cost_of_goods_sold', 'price_difference',
    'stock_adjustment', 'scrap', 'work_in_progress', 'service_cost',
    'purchase_expense', 'production_labour', 'opening_balance',
    'exchange_gain', 'exchange_loss', 'discount_granted', 'discount_received',
    'unrealised_exchange_gain', 'unrealised_exchange_loss', 'retained_earnings'));

INSERT INTO accounting.account_mappings (id, company_id, role, account_id)
SELECT gen_random_uuid(), a.company_id, 'retained_earnings', a.id
  FROM accounting.accounts a
 WHERE a.code = '3100' AND a.kind = 'equity' AND a.active;

-- A closed year: its result is moved to equity by the closing entry (none when there was nothing
-- to move), and its periods are closed or locked.
ALTER TABLE accounting.fiscal_years
    ADD COLUMN closed_at         timestamptz,
    ADD COLUMN closed_by         uuid REFERENCES core.users(id),
    ADD COLUMN closing_entry_id  uuid,
    -- The profit (positive) or loss that was moved.
    ADD COLUMN result            numeric(18,2),
    -- How often it was closed: each closing entry is the entry of its own purpose.
    ADD COLUMN closings          integer NOT NULL DEFAULT 0 CHECK (closings >= 0),
    ADD CHECK ((closed_at IS NULL) = (closed_by IS NULL)),
    ADD CHECK ((closed_at IS NULL) = (result IS NULL)),
    ADD CHECK (closing_entry_id IS NULL OR closed_at IS NOT NULL),
    ADD FOREIGN KEY (company_id, closing_entry_id) REFERENCES accounting.journal_entries (company_id, id);
