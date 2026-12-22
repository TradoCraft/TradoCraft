-- Automatic posting of stock moves (ADR 0129, phase L2): a posting role for the labour a
-- production order adds to the cost of what it makes. The output goes into stock at the cost of
-- its components plus that labour; the labour is credited to this account, so work in progress
-- is cleared when the order completes.

ALTER TABLE accounting.account_mappings DROP CONSTRAINT account_mappings_role_check;
ALTER TABLE accounting.account_mappings ADD CONSTRAINT account_mappings_role_check CHECK (role IN (
    'receivable', 'payable', 'sales_goods', 'sales_services', 'stock',
    'goods_received_not_invoiced', 'cost_of_goods_sold', 'price_difference',
    'stock_adjustment', 'scrap', 'work_in_progress', 'service_cost',
    'purchase_expense', 'production_labour'));

-- Companies that ran the setup get the account of the generic chart and the company mapping, as
-- the setup would add them, so automatic posting keeps working for production.
INSERT INTO accounting.accounts (id, company_id, code, name, kind)
SELECT gen_random_uuid(), c.company_id, '5500', 'Production labour absorbed', 'expense'
  FROM (SELECT DISTINCT company_id FROM accounting.account_mappings) c
 WHERE NOT EXISTS (SELECT 1 FROM accounting.accounts a
                    WHERE a.company_id = c.company_id AND a.code = '5500');

INSERT INTO accounting.account_mappings (id, company_id, role, account_id)
SELECT gen_random_uuid(), a.company_id, 'production_labour', a.id
  FROM accounting.accounts a
 WHERE a.code = '5500'
   AND a.company_id IN (SELECT company_id FROM accounting.account_mappings)
   AND NOT EXISTS (SELECT 1 FROM accounting.account_mappings m
                    WHERE m.company_id = a.company_id AND m.role = 'production_labour'
                      AND m.product_id IS NULL AND m.product_family_id IS NULL);
