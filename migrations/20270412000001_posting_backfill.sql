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

-- An entry a later document took back in part, as the reversal of one stock move takes back its
-- part of a shipment or receipt entry: reversing it by hand would take that part back twice.
CREATE TABLE accounting.partial_reversals (
    entry_id     uuid NOT NULL REFERENCES accounting.journal_entries(id),
    reversed_by  uuid NOT NULL REFERENCES accounting.journal_entries(id),
    company_id   uuid NOT NULL REFERENCES core.companies(id),
    PRIMARY KEY (entry_id, reversed_by)
);

-- The revaluations of replaced supplier invoice lines that the backfill posted, so each is posted
-- once whatever order their lines are replaced in.
CREATE TABLE accounting.posted_revaluations (
    adjustment_id  uuid PRIMARY KEY REFERENCES inventory.cost_adjustments(id),
    entry_id       uuid NOT NULL REFERENCES accounting.journal_entries(id),
    company_id     uuid NOT NULL REFERENCES core.companies(id)
);

-- Goods receipts were posted before move_postings existed: their moves get the accounts of their
-- entry, so their reversals post back to them as well. Goods received not invoiced is the credit
-- with the supplier, and the stock account is its debit. An entry that debited several stock
-- accounts does not tell which product went to which, so its moves keep no record and their
-- reversals use the current mappings.
INSERT INTO inventory.move_postings
       (move_id, company_id, stock_account_id, counter_account_id, partner_type, partner_id)
SELECT m.id, m.company_id, stock.account_id, grni.account_id, grni.partner_type, grni.partner_id
  FROM inventory.stock_moves m
  JOIN accounting.journal_entries e
    ON e.company_id = m.company_id AND e.source_type = 'goods_receipt'
   AND e.source_id = m.reference_id AND e.status = 'posted' AND e.reversed_of IS NULL
   AND NOT EXISTS (SELECT 1 FROM accounting.journal_entries r WHERE r.reversed_of = e.id)
  CROSS JOIN LATERAL (
        SELECT l.account_id, l.partner_type, l.partner_id
          FROM accounting.journal_lines l
         WHERE l.entry_id = e.id AND l.credit > 0 AND l.partner_type = 'supplier'
         ORDER BY l.line_no LIMIT 1) grni
  CROSS JOIN LATERAL (
        SELECT min(l.account_id::text)::uuid AS account_id
          FROM accounting.journal_lines l
         WHERE l.entry_id = e.id AND l.debit > 0
        HAVING count(*) = 1) stock
 WHERE m.reference_type = 'goods_receipt' AND m.reversed_of IS NULL
   AND stock.account_id IS NOT NULL
ON CONFLICT (move_id) DO NOTHING;
