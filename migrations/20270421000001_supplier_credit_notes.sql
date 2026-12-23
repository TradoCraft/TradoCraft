-- Supplier credit notes (ADR 0135, phase L3 of the accounting plan): a supplier document that
-- credits an approved invoice of the same supplier, line by line. It has no purchase order and
-- its lines no order lines, so the three-way match, the billed quantities and the stock
-- revaluation of the order leave it out; a line points at the invoice line it credits.
ALTER TABLE finance.supplier_invoices
    ADD COLUMN kind text NOT NULL DEFAULT 'invoice' CHECK (kind IN ('invoice', 'credit_note')),
    ADD COLUMN credited_invoice_id uuid REFERENCES finance.supplier_invoices(id) ON DELETE RESTRICT,
    ADD CONSTRAINT supplier_invoices_credit_note_check CHECK (
        (kind = 'credit_note') = (credited_invoice_id IS NOT NULL)
        AND (kind = 'invoice' OR purchase_order_id IS NULL));

CREATE INDEX supplier_invoices_credited_idx
    ON finance.supplier_invoices (company_id, credited_invoice_id)
    WHERE credited_invoice_id IS NOT NULL;

ALTER TABLE finance.supplier_invoice_lines
    ADD COLUMN credited_line_id uuid REFERENCES finance.supplier_invoice_lines(id) ON DELETE RESTRICT,
    ADD CONSTRAINT supplier_invoice_lines_credit_check CHECK (
        credited_line_id IS NULL OR purchase_order_line_id IS NULL);

CREATE INDEX supplier_invoice_lines_credited_idx
    ON finance.supplier_invoice_lines (credited_line_id) WHERE credited_line_id IS NOT NULL;
