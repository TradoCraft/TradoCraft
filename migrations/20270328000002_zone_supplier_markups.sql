-- Sales prices from supplier catalogues (ADR 0111, section 6): per price zone, the percentage
-- added to a supplier's net price. The row without a supplier is the zone's markup for every
-- supplier; a row with a supplier replaces it for that supplier.
CREATE TABLE pricing.zone_supplier_markups (
    id             uuid PRIMARY KEY,
    company_id     uuid NOT NULL REFERENCES core.companies(id) ON DELETE CASCADE,
    zone_id        uuid NOT NULL,
    supplier_id    uuid,
    markup_percent numeric(7, 2) NOT NULL CHECK (markup_percent > -100 AND markup_percent <= 10000),
    updated_by     uuid REFERENCES core.users(id),
    updated_at     timestamptz NOT NULL DEFAULT now(),
    FOREIGN KEY (company_id, zone_id)
        REFERENCES pricing.price_zones (company_id, id) ON DELETE CASCADE,
    FOREIGN KEY (company_id, supplier_id)
        REFERENCES purchasing.suppliers (company_id, id) ON DELETE CASCADE
);
CREATE UNIQUE INDEX zone_supplier_markups_default_key
    ON pricing.zone_supplier_markups (zone_id) WHERE supplier_id IS NULL;
CREATE UNIQUE INDEX zone_supplier_markups_supplier_key
    ON pricing.zone_supplier_markups (zone_id, supplier_id) WHERE supplier_id IS NOT NULL;
