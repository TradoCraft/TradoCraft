-- Electronic invoices from customer documents (ADR 0133). Nothing is sent by this migration.

-- The Peppol address (`scheme:value`) and the reference a customer wants on every invoice. Empty is
-- unknown: the address of a Belgian business then follows from its VAT number.
ALTER TABLE crm.customers
    ADD COLUMN peppol_id         text NOT NULL DEFAULT '' CHECK (char_length(peppol_id) <= 100),
    ADD COLUMN invoice_reference text NOT NULL DEFAULT '' CHECK (char_length(invoice_reference) <= 100);

-- The UN/ECE Recommendation 20 or 21 code an electronic invoice needs.
ALTER TABLE inventory.uoms ADD COLUMN unece_code text CHECK (unece_code ~ '^[A-Z0-9]{2,3}$');
UPDATE inventory.uoms u SET unece_code = v.unece
  FROM (VALUES ('pcs', 'H87'), ('set', 'SET'), ('kg', 'KGM'), ('g', 'GRM'), ('t', 'TNE'), ('m', 'MTR'),
               ('cm', 'CMT'), ('mm', 'MMT'), ('km', 'KMT'), ('m2', 'MTK'), ('l', 'LTR'), ('ml', 'MLT'),
               ('m3', 'MTQ'), ('h', 'HUR'), ('min', 'MIN')) AS v (code, unece)
 WHERE u.code = v.code;

-- What an invoice has to repeat from its order and its delivery. Taken when the draft is made; a
-- credit note copies it from its invoice.
ALTER TABLE finance.customer_documents
    ADD COLUMN customer_reference text NOT NULL DEFAULT '',
    ADD COLUMN order_number       text NOT NULL DEFAULT '',
    ADD COLUMN delivery           jsonb;
UPDATE finance.customer_documents d
   SET customer_reference = o.customer_reference,
       order_number = o.number,
       delivery = jsonb_build_object('date', (n.shipped_at AT TIME ZONE 'UTC')::date,
           'name', n.ship_to_name, 'street', n.ship_to_street, 'postal_code', n.ship_to_postal_code,
           'city', n.ship_to_city, 'country_code', n.ship_to_country_code)
  FROM delivery.delivery_notes n
  JOIN sales.orders o ON o.id = n.order_id
 WHERE d.delivery_note_id = n.id AND n.shipped_at IS NOT NULL;
UPDATE finance.customer_documents c
   SET customer_reference = i.customer_reference, order_number = i.order_number, delivery = i.delivery
  FROM finance.customer_documents i
 WHERE c.kind = 'credit_note' AND i.id = c.source_invoice_id;

CREATE TABLE finance.einvoice_settings (
    company_id           uuid PRIMARY KEY REFERENCES core.companies(id),
    -- Refuses to post a document that needs an electronic invoice and cannot be written as one.
    required_to_post     boolean NOT NULL DEFAULT false,
    -- The company's own Peppol address; empty follows from a Belgian VAT number.
    peppol_id            text NOT NULL DEFAULT '',
    -- What a domestic line at 0 % is: Z (taxed at zero) or E (exempt). Unknown blocks such a line.
    zero_vat_category    text CHECK (zero_vat_category IN ('Z', 'E')),
    zero_vat_reason      text NOT NULL DEFAULT '',
    updated_by_user_id   uuid REFERENCES core.users(id),
    updated_at           timestamptz NOT NULL DEFAULT now()
);

-- The XML as it was written. A later version (after a wrong unit code was fixed, for example) is a
-- new row; the newest one counts.
CREATE TABLE finance.einvoices (
    id            uuid PRIMARY KEY,
    company_id    uuid NOT NULL REFERENCES core.companies(id),
    document_id   uuid NOT NULL REFERENCES finance.customer_documents(id),
    seller_id     text NOT NULL,
    recipient_id  text NOT NULL,
    xml           text NOT NULL,
    sha256        text NOT NULL,
    created_by    uuid NOT NULL REFERENCES core.users(id),
    created_at    timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX einvoices_document_idx ON finance.einvoices (document_id, created_at DESC, id DESC);
