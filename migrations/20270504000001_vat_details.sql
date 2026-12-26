-- The VAT figures of invoices and credit notes, and the Belgian VAT return (ADR 0151, phase L8).

-- What a purchase line is for the VAT return.
ALTER TABLE finance.supplier_invoice_lines
    ADD COLUMN nature text NOT NULL DEFAULT 'services'
        CHECK (nature IN ('goods', 'other_goods', 'services', 'investment'));
UPDATE finance.supplier_invoice_lines l SET nature = 'goods'
  FROM products.products p WHERE p.id = l.product_id AND p.product_type <> 'service';

-- What each entry of an invoice or credit note says about VAT, in the company currency. The account
-- lines cannot tell it: goods received before are booked at the value of the receipt, not at what
-- was invoiced. A document has positive amounts, also a credit note; an entry that takes one back
-- has the same rows with the opposite sign.
CREATE TABLE accounting.vat_details (
    id           uuid PRIMARY KEY,
    company_id   uuid NOT NULL REFERENCES core.companies(id),
    entry_id     uuid NOT NULL,
    direction    text NOT NULL CHECK (direction IN ('sales', 'purchase')),
    credit_note  boolean NOT NULL,
    vat_regime   text NOT NULL CHECK (vat_regime IN ('domestic', 'domestic_reverse_charge', 'intra_eu', 'outside_eu')),
    -- The rate charged; for a purchase without VAT, that of the VAT the company owes itself.
    vat_rate     numeric(5,2) NOT NULL CHECK (vat_rate >= 0 AND vat_rate <= 100),
    nature       text NOT NULL CHECK (nature IN ('goods', 'other_goods', 'services', 'investment')),
    -- The customer or supplier.
    partner_id   uuid NOT NULL,
    base         numeric(18,2) NOT NULL,
    vat          numeric(18,2) NOT NULL,
    FOREIGN KEY (company_id, entry_id) REFERENCES accounting.journal_entries (company_id, id) ON DELETE CASCADE
);
CREATE INDEX vat_details_entry_idx ON accounting.vat_details (company_id, entry_id);

-- Entries posted before. A posted customer document does not change. A supplier invoice that was
-- disputed may have other lines now, so only its standing approval is filled; the return names the rest.
INSERT INTO accounting.vat_details
    (id, company_id, entry_id, direction, credit_note, vat_regime, vat_rate, nature, partner_id, base, vat)
SELECT gen_random_uuid(), e.company_id, e.id, 'sales', d.kind = 'credit_note', d.vat_regime, x.rate, x.nature,
       d.customer_id, round(sum(x.net) * r.rate, 2), round(sum(x.vat) * r.rate, 2)
  FROM accounting.journal_entries e
  JOIN finance.customer_documents d ON d.company_id = e.company_id AND d.id = e.source_id
  JOIN LATERAL (SELECT CASE WHEN d.vat_regime = 'domestic' THEN l.vat_rate ELSE 0 END AS rate,
                       CASE WHEN p.product_type = 'service' THEN 'services' ELSE 'goods' END AS nature,
                       l.net_total AS net, l.vat_total AS vat
                  FROM finance.customer_document_lines l
                  LEFT JOIN products.products p ON p.id = l.product_id
                 WHERE l.document_id = d.id) x ON true
 CROSS JOIN LATERAL (SELECT COALESCE(max(jl.rate), 1) AS rate FROM accounting.journal_lines jl
                      WHERE jl.company_id = e.company_id AND jl.entry_id = e.id) r
 WHERE e.status = 'posted' AND e.source_type IN ('customer_invoice', 'customer_credit_note')
 GROUP BY e.company_id, e.id, d.kind, d.vat_regime, x.rate, x.nature, d.customer_id, r.rate
HAVING sum(x.net) <> 0 OR sum(x.vat) <> 0;

INSERT INTO accounting.vat_details
    (id, company_id, entry_id, direction, credit_note, vat_regime, vat_rate, nature, partner_id, base, vat)
SELECT gen_random_uuid(), e.company_id, e.id, 'purchase', i.kind = 'credit_note', i.vat_regime,
       greatest(l.vat_rate, l.reverse_charge_rate), l.nature, i.supplier_id,
       round(sum(l.line_net) * r.rate, 2),
       round((sum(l.line_vat) + round(sum(l.line_net) * l.reverse_charge_rate / 100, 2)) * r.rate, 2)
  FROM accounting.journal_entries e
  JOIN finance.supplier_invoices i ON i.company_id = e.company_id AND i.id = e.source_id
  JOIN finance.supplier_invoice_lines l ON l.invoice_id = i.id
 CROSS JOIN LATERAL (SELECT COALESCE(max(jl.rate), 1) AS rate FROM accounting.journal_lines jl
                      WHERE jl.company_id = e.company_id AND jl.entry_id = e.id) r
 WHERE e.status = 'posted' AND e.source_type IN ('supplier_invoice', 'supplier_credit_note')
   AND i.status = 'approved' AND e.purpose LIKE 'approval %'
   AND NOT EXISTS (SELECT 1 FROM accounting.journal_entries w
                    WHERE w.company_id = e.company_id AND w.source_type = e.source_type
                      AND w.source_id = e.source_id
                      AND w.purpose = 'withdrawal ' || substr(e.purpose, 10))
 GROUP BY e.company_id, e.id, i.kind, i.vat_regime, l.vat_rate, l.reverse_charge_rate, l.nature, i.supplier_id, r.rate
HAVING sum(l.line_net) <> 0 OR sum(l.line_vat) <> 0;

-- Their reversals by hand, and the reversals of those.
INSERT INTO accounting.vat_details
    (id, company_id, entry_id, direction, credit_note, vat_regime, vat_rate, nature, partner_id, base, vat)
WITH RECURSIVE reversals AS (
    SELECT e.company_id, e.id, d.entry_id AS original, -1 AS sign
      FROM (SELECT DISTINCT company_id, entry_id FROM accounting.vat_details) d
      JOIN accounting.journal_entries e ON e.company_id = d.company_id AND e.reversed_of = d.entry_id
     WHERE e.status = 'posted'
    UNION ALL
    SELECT e.company_id, e.id, r.original, -r.sign
      FROM reversals r
      JOIN accounting.journal_entries e ON e.company_id = r.company_id AND e.reversed_of = r.id
     WHERE e.status = 'posted'
)
SELECT gen_random_uuid(), v.company_id, r.id, v.direction, v.credit_note, v.vat_regime, v.vat_rate, v.nature,
       v.partner_id, r.sign * v.base, r.sign * v.vat
  FROM reversals r
  JOIN accounting.vat_details v ON v.company_id = r.company_id AND v.entry_id = r.original;
