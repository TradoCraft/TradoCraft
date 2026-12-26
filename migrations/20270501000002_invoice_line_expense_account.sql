-- The account the approval of a supplier invoice or credit note booked a free line on (ADR 0148).
-- An entry line adds up several invoice lines, and the account mappings can change afterwards, so
-- neither says it for one line. NULL while no approval of the document is in the ledger, for a line
-- that bills or credits an order line, and for what was booked before this column.
ALTER TABLE finance.supplier_invoice_lines ADD COLUMN expense_account_id uuid;
