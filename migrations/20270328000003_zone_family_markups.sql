-- Markups per product family (ADR 0111, section 6): a markup row can name a product family, with
-- or without a supplier. For a product the most specific row counts: its family at its supplier,
-- its family, its supplier, then the zone's markup for every supplier.
ALTER TABLE pricing.zone_supplier_markups
    ADD COLUMN family_id uuid REFERENCES products.product_families(id) ON DELETE CASCADE;

DROP INDEX pricing.zone_supplier_markups_default_key;
DROP INDEX pricing.zone_supplier_markups_supplier_key;
-- one row per zone, supplier (or none) and family (or none)
CREATE UNIQUE INDEX zone_supplier_markups_key ON pricing.zone_supplier_markups (
    zone_id,
    coalesce(supplier_id, '00000000-0000-0000-0000-000000000000'),
    coalesce(family_id, '00000000-0000-0000-0000-000000000000')
);
