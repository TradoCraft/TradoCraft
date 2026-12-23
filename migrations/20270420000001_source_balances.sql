-- What a document leaves open is read from the reconciliations of its partner lines, not from
-- `accounting.line_residuals`, which only holds lines of accounts that are reconcilable now: a
-- document keeps its payment state when its account stops being reconcilable (ADR 0135).
CREATE OR REPLACE VIEW accounting.source_balances AS
SELECT e.company_id, e.source_type, e.source_id,
       sum(COALESCE(l.amount_currency, l.debit - l.credit)) AS total,
       sum(CASE WHEN l.currency IS NULL THEN l.debit - l.credit - COALESCE(r.amount, 0)
                ELSE l.amount_currency - COALESCE(r.amount_currency, 0) END) AS open
  FROM accounting.journal_entries e
  JOIN accounting.journal_lines l ON l.company_id = e.company_id AND l.entry_id = e.id
  LEFT JOIN (SELECT company_id, line_id, sum(amount) AS amount, sum(amount_currency) AS amount_currency
               FROM accounting.reconciliation_lines GROUP BY company_id, line_id) r
         ON r.company_id = l.company_id AND r.line_id = l.id
 WHERE e.status = 'posted' AND e.source_type IS NOT NULL AND l.partner_id IS NOT NULL
   AND NOT EXISTS (SELECT 1 FROM accounting.journal_entries v
                    WHERE v.company_id = e.company_id AND v.reversed_of = e.id
                      AND v.status = 'posted')
 GROUP BY e.company_id, e.source_type, e.source_id;
