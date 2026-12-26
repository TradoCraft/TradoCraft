-- VAT on purchases from abroad and other reverse charge (ADR 0150, phase L8 of the accounting plan).

-- How the supplier charged VAT. What is there keeps what it was booked as.
ALTER TABLE finance.supplier_invoices
    ADD COLUMN vat_regime text NOT NULL DEFAULT 'domestic'
        CHECK (vat_regime IN ('domestic', 'domestic_reverse_charge', 'intra_eu', 'outside_eu'));

-- The rate at which the company itself owes the VAT of a line the supplier charged none on.
ALTER TABLE finance.supplier_invoice_lines
    ADD COLUMN reverse_charge_rate numeric(5,2) NOT NULL DEFAULT 0
        CHECK (reverse_charge_rate >= 0 AND reverse_charge_rate <= 100),
    ADD CHECK (reverse_charge_rate = 0 OR vat_rate = 0);

-- Reverse charge books the VAT twice: deductible on `account_id`, due on `due_account_id`.
ALTER TABLE accounting.tax_mappings
    ADD COLUMN due_account_id uuid,
    ADD COLUMN due_tags text[] NOT NULL DEFAULT '{}',
    ADD FOREIGN KEY (company_id, due_account_id) REFERENCES accounting.accounts (company_id, id);

-- For each rate with a domestic mapping: the deductible VAT where that of domestic purchases goes,
-- the VAT due where that of domestic sales goes.
INSERT INTO accounting.tax_mappings
    (id, company_id, direction, vat_regime, vat_rate, account_id, due_account_id)
SELECT gen_random_uuid(), p.company_id, 'purchase', r.regime, p.vat_rate, p.account_id, s.account_id
  FROM accounting.tax_mappings p
  JOIN accounting.tax_mappings s
    ON s.company_id = p.company_id AND s.direction = 'sales' AND s.vat_regime = 'domestic'
   AND s.vat_rate = p.vat_rate
 CROSS JOIN (VALUES ('domestic_reverse_charge'), ('intra_eu'), ('outside_eu')) AS r (regime)
 WHERE p.direction = 'purchase' AND p.vat_regime = 'domestic' AND p.vat_rate > 0
ON CONFLICT (company_id, direction, vat_regime, vat_rate) DO NOTHING;
