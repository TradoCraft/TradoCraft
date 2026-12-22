-- What a customer has to mention when paying, and the account to pay to (phase L3b). Both are taken
-- when an invoice is posted, so that later changes to the company do not change it. Documents posted
-- before this migration have neither.
ALTER TABLE finance.customer_documents
    ADD COLUMN payment_reference text,
    ADD COLUMN payment_iban      text,
    ADD CONSTRAINT customer_documents_payment_check CHECK (
        (payment_reference IS NULL AND payment_iban IS NULL)
        OR (kind = 'invoice' AND status = 'posted' AND NOT is_legacy AND payment_reference IS NOT NULL)),
    ADD CONSTRAINT customer_documents_payment_reference_key UNIQUE (company_id, payment_reference);
