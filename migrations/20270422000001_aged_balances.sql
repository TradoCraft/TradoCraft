-- Aged balances, customer statements and revaluation (ADR 0140, phase L3g of the accounting plan).

-- Posting roles for the exchange differences of items that are still open. They start on the
-- accounts of the realised differences; a company that has to defer unrealised gains gives them
-- their own.
ALTER TABLE accounting.account_mappings DROP CONSTRAINT account_mappings_role_check;
ALTER TABLE accounting.account_mappings ADD CONSTRAINT account_mappings_role_check CHECK (role IN (
    'receivable', 'payable', 'sales_goods', 'sales_services', 'stock',
    'goods_received_not_invoiced', 'cost_of_goods_sold', 'price_difference',
    'stock_adjustment', 'scrap', 'work_in_progress', 'service_cost',
    'purchase_expense', 'production_labour', 'opening_balance',
    'exchange_gain', 'exchange_loss', 'discount_granted', 'discount_received',
    'unrealised_exchange_gain', 'unrealised_exchange_loss'));

INSERT INTO accounting.account_mappings (id, company_id, role, account_id)
SELECT gen_random_uuid(), m.company_id, 'unrealised_' || m.role, m.account_id
  FROM accounting.account_mappings m
 WHERE m.role IN ('exchange_gain', 'exchange_loss')
   AND m.product_id IS NULL AND m.product_family_id IS NULL;

-- The accounts of what customers owe (`receivable`) or of what is owed to suppliers (`payable`):
-- those of that kind in the chart, and the one the posting role is mapped to.
CREATE FUNCTION accounting.partner_accounts(p_company uuid, p_role text)
RETURNS TABLE (account_id uuid) LANGUAGE sql STABLE AS $$
    SELECT a.id FROM accounting.accounts a
     WHERE a.company_id = p_company
       AND (a.subkind = p_role
            OR EXISTS (SELECT 1 FROM accounting.account_mappings m
                        WHERE m.company_id = a.company_id AND m.role = p_role AND m.account_id = a.id))
$$;

-- What the lines of those accounts left open at the end of a day. A reconciliation counts from
-- the day of the latest line it took: before the payment was booked, its invoice was open. Such
-- a reconciliation has all its lines on or before the day and adds up to zero per account, so
-- the open amounts of an account always add up to its balance on that day.
CREATE FUNCTION accounting.open_on(p_company uuid, p_role text, p_day date)
RETURNS TABLE (line_id uuid, residual numeric, residual_currency numeric) LANGUAGE sql STABLE AS $$
    WITH later AS (
        SELECT DISTINCT x.reconciliation_id
          FROM accounting.reconciliation_lines x
          JOIN accounting.journal_lines l ON l.company_id = x.company_id AND l.id = x.line_id
          JOIN accounting.journal_entries e ON e.company_id = l.company_id AND e.id = l.entry_id
         WHERE x.company_id = p_company AND e.entry_date > p_day
    ), taken AS (
        SELECT x.line_id, sum(x.amount) AS amount, sum(x.amount_currency) AS amount_currency
          FROM accounting.reconciliation_lines x
         WHERE x.company_id = p_company
           AND NOT EXISTS (SELECT 1 FROM later WHERE later.reconciliation_id = x.reconciliation_id)
         GROUP BY x.line_id
    )
    SELECT l.id, l.debit - l.credit - COALESCE(t.amount, 0),
           l.amount_currency - COALESCE(t.amount_currency, 0)
      FROM accounting.journal_lines l
      JOIN accounting.journal_entries e ON e.company_id = l.company_id AND e.id = l.entry_id
      JOIN accounting.partner_accounts(p_company, p_role) a ON a.account_id = l.account_id
      LEFT JOIN taken t ON t.line_id = l.id
     WHERE l.company_id = p_company AND e.status = 'posted' AND e.entry_date <= p_day
       AND (l.debit - l.credit <> COALESCE(t.amount, 0)
            OR l.amount_currency <> COALESCE(t.amount_currency, 0))
$$;

-- A revaluation books what open items in a foreign currency are worth at the rate of a day, and
-- takes it back the next day. Undoing one posts the opposite pair, since a posted entry stays.
CREATE TABLE accounting.revaluations (
    id            uuid PRIMARY KEY,
    company_id    uuid NOT NULL REFERENCES core.companies(id),
    day           date NOT NULL,
    entry_id      uuid NOT NULL,
    reversal_id   uuid NOT NULL,
    gain          numeric(18,2) NOT NULL CHECK (gain >= 0),
    loss          numeric(18,2) NOT NULL CHECK (loss >= 0),
    -- The rates it used: {"USD": "0.92"}.
    rates         jsonb NOT NULL CHECK (jsonb_typeof(rates) = 'object'),
    created_by    uuid NOT NULL REFERENCES core.users(id),
    created_at    timestamptz NOT NULL DEFAULT now(),
    undo_entry_id uuid,
    undone_by     uuid REFERENCES core.users(id),
    undone_at     timestamptz,
    UNIQUE (company_id, id),
    CHECK ((undone_at IS NULL) = (undo_entry_id IS NULL)),
    CHECK ((undone_at IS NULL) = (undone_by IS NULL)),
    FOREIGN KEY (company_id, entry_id) REFERENCES accounting.journal_entries (company_id, id),
    FOREIGN KEY (company_id, reversal_id) REFERENCES accounting.journal_entries (company_id, id),
    FOREIGN KEY (company_id, undo_entry_id) REFERENCES accounting.journal_entries (company_id, id)
);
CREATE UNIQUE INDEX revaluations_live_idx ON accounting.revaluations (company_id, day)
 WHERE undone_at IS NULL;
