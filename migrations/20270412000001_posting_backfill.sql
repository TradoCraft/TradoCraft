-- Backfill of automatic posting (ADR 0129, phase L2): a posting role for the stock that was on
-- hand before it was valued or posted (the opening values of the average cost and the stock
-- opening balances), which the backfill and the opening balance imports post against.

ALTER TABLE accounting.account_mappings DROP CONSTRAINT account_mappings_role_check;
ALTER TABLE accounting.account_mappings ADD CONSTRAINT account_mappings_role_check CHECK (role IN (
    'receivable', 'payable', 'sales_goods', 'sales_services', 'stock',
    'goods_received_not_invoiced', 'cost_of_goods_sold', 'price_difference',
    'stock_adjustment', 'scrap', 'work_in_progress', 'service_cost',
    'purchase_expense', 'production_labour', 'opening_balance'));

-- Companies that ran the setup get the account of the generic chart and the company mapping, as
-- the setup would add them, so automatic posting stays complete.
INSERT INTO accounting.accounts (id, company_id, code, name, kind)
SELECT gen_random_uuid(), c.company_id, '3900', 'Opening balance', 'equity'
  FROM (SELECT DISTINCT company_id FROM accounting.account_mappings) c
 WHERE NOT EXISTS (SELECT 1 FROM accounting.accounts a
                    WHERE a.company_id = c.company_id AND a.code = '3900');

INSERT INTO accounting.account_mappings (id, company_id, role, account_id)
SELECT gen_random_uuid(), a.company_id, 'opening_balance', a.id
  FROM accounting.accounts a
 WHERE a.code = '3900'
   AND a.company_id IN (SELECT company_id FROM accounting.account_mappings)
   AND NOT EXISTS (SELECT 1 FROM accounting.account_mappings m
                    WHERE m.company_id = a.company_id AND m.role = 'opening_balance'
                      AND m.product_id IS NULL AND m.product_family_id IS NULL);

-- The accounts each stock move was posted to, so its reversal posts back to the same accounts
-- (and the same supplier on goods received not invoiced), even when a mapping changed in between.
CREATE TABLE inventory.move_postings (
    move_id             uuid PRIMARY KEY REFERENCES inventory.stock_moves(id),
    company_id          uuid NOT NULL REFERENCES core.companies(id),
    stock_account_id    uuid NOT NULL REFERENCES accounting.accounts(id),
    counter_account_id  uuid NOT NULL REFERENCES accounting.accounts(id),
    partner_type        text,
    partner_id          uuid,
    CHECK ((partner_type IS NULL) = (partner_id IS NULL))
);
