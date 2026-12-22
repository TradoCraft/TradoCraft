-- The payment state of invoices follows from reconciliation (ADR 0135, phase L3 of the accounting
-- plan). The supplier invoice `paid` status, `paid_at`, `payment_reference` and `mark-paid` of
-- ADR 0046 go (ADR 0123, decision 7): an invoice is paid when the payable line of its approval is
-- matched with payments.

-- What the partner lines of each document's entries amount to and what of it is still open, in
-- the document currency (positive for a debit). An entry that was reversed does not count: its
-- reversal settled it.
CREATE VIEW accounting.source_balances AS
SELECT e.company_id, e.source_type, e.source_id,
       sum(COALESCE(l.amount_currency, l.debit - l.credit)) AS total,
       sum(CASE WHEN l.currency IS NULL THEN r.residual ELSE r.residual_currency END) AS open
  FROM accounting.journal_entries e
  JOIN accounting.journal_lines l ON l.company_id = e.company_id AND l.entry_id = e.id
  JOIN accounting.line_residuals r ON r.company_id = l.company_id AND r.line_id = l.id
 WHERE e.status = 'posted' AND e.source_type IS NOT NULL AND l.partner_id IS NOT NULL
   AND NOT EXISTS (SELECT 1 FROM accounting.journal_entries v
                    WHERE v.company_id = e.company_id AND v.reversed_of = e.id
                      AND v.status = 'posted')
 GROUP BY e.company_id, e.source_type, e.source_id;

-- An invoice marked paid is approved.
ALTER TABLE finance.supplier_invoices DROP CONSTRAINT supplier_invoices_status_check;
UPDATE finance.supplier_invoices SET status = 'approved' WHERE status = 'paid';
ALTER TABLE finance.supplier_invoices ADD CONSTRAINT supplier_invoices_status_check
    CHECK (status IN ('draft', 'matched', 'disputed', 'approved'));
ALTER TABLE finance.supplier_invoices DROP COLUMN paid_at, DROP COLUMN payment_reference;

-- Match what posting does from now on with what was posted before:
-- * the partner lines of a withdrawn approval with those of its withdrawal, which mirror them;
-- * a customer credit note with the invoice it credits, as far as the invoice is open, when both
--   are in the company currency (others are matched by hand on the Open items screen).
DO $$
DECLARE
    pair record;
    taken numeric;
    rec uuid;
BEGIN
    FOR pair IN
        SELECT a.company_id, w.created_by,
               array_agg(l.id) AS line_ids
          FROM accounting.journal_entries a
          JOIN accounting.journal_entries w
            ON w.company_id = a.company_id AND w.source_type = a.source_type
           AND w.source_id = a.source_id AND w.purpose = 'withdrawal ' || substr(a.purpose, 10)
           AND w.status = 'posted'
          JOIN accounting.journal_lines l
            ON l.company_id = a.company_id AND l.entry_id IN (a.id, w.id) AND l.partner_id IS NOT NULL
          JOIN accounting.line_residuals r ON r.company_id = l.company_id AND r.line_id = l.id
         WHERE a.source_type = 'supplier_invoice' AND a.purpose LIKE 'approval %'
           AND a.status = 'posted'
         GROUP BY a.company_id, a.id, w.id, w.created_by
        -- Only untouched lines that cancel out.
        HAVING bool_and(r.residual = l.debit - l.credit)
           AND sum(l.debit - l.credit) = 0
           AND sum(COALESCE(l.amount_currency, 0)) = 0
    LOOP
        rec := gen_random_uuid();
        INSERT INTO accounting.reconciliations (id, company_id, created_by)
        VALUES (rec, pair.company_id, pair.created_by);
        INSERT INTO accounting.reconciliation_lines
               (reconciliation_id, company_id, line_id, amount, amount_currency)
        SELECT rec, l.company_id, l.id, l.debit - l.credit, l.amount_currency
          FROM accounting.journal_lines l WHERE l.id = ANY (pair.line_ids);
    END LOOP;

    FOR pair IN
        SELECT c.company_id, ce.created_by, cl.id AS credit_line, il.id AS invoice_line
          FROM finance.customer_documents c
          JOIN accounting.journal_entries ce
            ON ce.company_id = c.company_id AND ce.source_type = 'customer_credit_note'
           AND ce.source_id = c.id AND ce.status = 'posted'
          JOIN accounting.journal_lines cl
            ON cl.company_id = ce.company_id AND cl.entry_id = ce.id AND cl.partner_id IS NOT NULL
          JOIN accounting.journal_entries ie
            ON ie.company_id = c.company_id AND ie.source_type = 'customer_invoice'
           AND ie.source_id = c.source_invoice_id AND ie.status = 'posted'
          JOIN accounting.journal_lines il
            ON il.company_id = ie.company_id AND il.entry_id = ie.id AND il.partner_id IS NOT NULL
           AND il.account_id = cl.account_id AND il.partner_id = cl.partner_id
         WHERE c.kind = 'credit_note' AND cl.currency IS NULL AND il.currency IS NULL
           AND cl.credit > 0 AND il.debit > 0
           AND NOT EXISTS (SELECT 1 FROM accounting.journal_entries v
                            WHERE v.company_id = c.company_id AND v.reversed_of IN (ce.id, ie.id))
         ORDER BY ce.created_at, ce.id
    LOOP
        -- Read the residuals now: an earlier credit note of the same invoice took its part.
        SELECT least((SELECT residual FROM accounting.line_residuals WHERE line_id = pair.invoice_line),
                     -(SELECT residual FROM accounting.line_residuals WHERE line_id = pair.credit_line))
          INTO taken;
        CONTINUE WHEN taken IS NULL OR taken <= 0;
        rec := gen_random_uuid();
        INSERT INTO accounting.reconciliations (id, company_id, created_by)
        VALUES (rec, pair.company_id, pair.created_by);
        INSERT INTO accounting.reconciliation_lines
               (reconciliation_id, company_id, line_id, amount, amount_currency)
        VALUES (rec, pair.company_id, pair.invoice_line, taken, NULL),
               (rec, pair.company_id, pair.credit_line, -taken, NULL);
    END LOOP;
END $$;
