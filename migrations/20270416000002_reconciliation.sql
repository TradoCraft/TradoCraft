-- Reconciliation and payments (ADR 0135, phase L3 of the accounting plan).
--
-- A reconciliation matches lines of one reconcilable account and one partner: an invoice with
-- its payment, a credit note with its invoice. Each of its lines records how much of a journal
-- line it took, in the company currency and in the line's own currency, so a line can be taken
-- in part by several reconciliations. What a line has not given yet is its residual, and a line
-- with a residual is an open item. The amounts of a reconciliation add up to zero: when lines in
-- a foreign currency are matched at different rates, an exchange difference entry takes the rest
-- and its line on the account is part of the reconciliation.

-- Posting roles for exchange differences and early-payment discounts.
ALTER TABLE accounting.account_mappings DROP CONSTRAINT account_mappings_role_check;
ALTER TABLE accounting.account_mappings ADD CONSTRAINT account_mappings_role_check CHECK (role IN (
    'receivable', 'payable', 'sales_goods', 'sales_services', 'stock',
    'goods_received_not_invoiced', 'cost_of_goods_sold', 'price_difference',
    'stock_adjustment', 'scrap', 'work_in_progress', 'service_cost',
    'purchase_expense', 'production_labour', 'opening_balance',
    'exchange_gain', 'exchange_loss', 'discount_granted', 'discount_received'));

-- Companies that ran the setup get the accounts of the generic chart and the company mappings,
-- as the setup would add them, so automatic posting stays complete.
INSERT INTO accounting.accounts (id, company_id, code, name, kind)
SELECT gen_random_uuid(), c.company_id, n.code, n.name, n.kind
  FROM (SELECT DISTINCT company_id FROM accounting.account_mappings) c
 CROSS JOIN (VALUES ('4960', 'Cash discounts received', 'income'),
                    ('6050', 'Cash discounts granted', 'expense')) AS n (code, name, kind)
 WHERE NOT EXISTS (SELECT 1 FROM accounting.accounts a
                    WHERE a.company_id = c.company_id AND a.code = n.code);

INSERT INTO accounting.account_mappings (id, company_id, role, account_id)
SELECT gen_random_uuid(), a.company_id, r.role, a.id
  FROM (VALUES ('exchange_gain', '4950'), ('exchange_loss', '6900'),
               ('discount_granted', '6050'), ('discount_received', '4960')) AS r (role, code)
  JOIN accounting.accounts a ON a.code = r.code
 WHERE a.company_id IN (SELECT company_id FROM accounting.account_mappings)
   AND NOT EXISTS (SELECT 1 FROM accounting.account_mappings m
                    WHERE m.company_id = a.company_id AND m.role = r.role
                      AND m.product_id IS NULL AND m.product_family_id IS NULL);

CREATE TABLE accounting.reconciliations (
    id                 uuid PRIMARY KEY,
    company_id         uuid NOT NULL REFERENCES core.companies(id),
    -- The exchange difference entry, when the matched lines were booked at different rates.
    exchange_entry_id  uuid,
    created_by         uuid NOT NULL REFERENCES core.users(id),
    created_at         timestamptz NOT NULL DEFAULT now(),
    UNIQUE (company_id, id),
    FOREIGN KEY (company_id, exchange_entry_id) REFERENCES accounting.journal_entries (company_id, id)
);

CREATE TABLE accounting.reconciliation_lines (
    reconciliation_id  uuid NOT NULL,
    company_id         uuid NOT NULL REFERENCES core.companies(id),
    line_id            uuid NOT NULL,
    -- What the reconciliation took of the line, signed as the line (positive for a debit), in
    -- the company currency and in the line's currency (NULL for a line in the company currency).
    amount             numeric(18,2) NOT NULL,
    amount_currency    numeric(18,2),
    PRIMARY KEY (reconciliation_id, line_id),
    FOREIGN KEY (company_id, reconciliation_id) REFERENCES accounting.reconciliations (company_id, id) ON DELETE CASCADE,
    FOREIGN KEY (company_id, line_id) REFERENCES accounting.journal_lines (company_id, id)
);
CREATE INDEX reconciliation_lines_line_idx ON accounting.reconciliation_lines (company_id, line_id);

-- What each line of a reconcilable account has not given to a reconciliation yet.
CREATE VIEW accounting.line_residuals AS
SELECT l.id AS line_id, l.company_id,
       l.debit - l.credit - COALESCE(r.amount, 0) AS residual,
       l.amount_currency - COALESCE(r.amount_currency, 0) AS residual_currency
  FROM accounting.journal_lines l
  JOIN accounting.accounts a ON a.company_id = l.company_id AND a.id = l.account_id AND a.reconcilable
  LEFT JOIN (SELECT company_id, line_id, sum(amount) AS amount, sum(amount_currency) AS amount_currency
               FROM accounting.reconciliation_lines GROUP BY company_id, line_id) r
         ON r.company_id = l.company_id AND r.line_id = l.id;

-- An entry and its reversal cancel out: their lines on reconcilable accounts are matched, as
-- reversing an entry does from now on. A reversal can itself have been reversed (A, B reversing
-- A, C reversing B): the chain is matched in pairs from its start (A with B), so no entry is
-- matched twice and the last one of an odd chain (C, which books A again) stays open.
CREATE TEMPORARY TABLE reversal_pairs ON COMMIT DROP AS
WITH RECURSIVE chain (id, depth) AS (
    SELECT e.id, 0 FROM accounting.journal_entries e
     WHERE e.reversed_of IS NULL AND e.status = 'posted'
    UNION ALL
    SELECT r.id, c.depth + 1 FROM accounting.journal_entries r
      JOIN chain c ON r.reversed_of = c.id
     WHERE r.status = 'posted'
)
SELECT gen_random_uuid() AS reconciliation_id, r.company_id, r.id AS reversal_id, r.created_by
  FROM accounting.journal_entries r
  JOIN chain c ON c.id = r.id AND c.depth % 2 = 1
 WHERE r.reversed_of IS NOT NULL AND r.status = 'posted'
   AND EXISTS (SELECT 1 FROM accounting.journal_lines l
                 JOIN accounting.accounts a ON a.company_id = l.company_id AND a.id = l.account_id
                WHERE l.entry_id = r.id AND a.reconcilable);

INSERT INTO accounting.reconciliations (id, company_id, created_by)
SELECT reconciliation_id, company_id, created_by FROM reversal_pairs;

INSERT INTO accounting.reconciliation_lines (reconciliation_id, company_id, line_id, amount, amount_currency)
SELECT p.reconciliation_id, p.company_id, l.id, l.debit - l.credit, l.amount_currency
  FROM reversal_pairs p
  JOIN accounting.journal_entries r ON r.id = p.reversal_id
  JOIN accounting.journal_lines rl ON rl.entry_id = r.id
  JOIN accounting.journal_lines ol ON ol.entry_id = r.reversed_of AND ol.line_no = rl.line_no
  JOIN accounting.accounts a ON a.company_id = rl.company_id AND a.id = rl.account_id AND a.reconcilable
 CROSS JOIN LATERAL (VALUES (rl.id, rl.debit, rl.credit, rl.amount_currency),
                            (ol.id, ol.debit, ol.credit, ol.amount_currency)) AS l (id, debit, credit, amount_currency);
