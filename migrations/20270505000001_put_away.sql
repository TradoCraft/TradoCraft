-- What a location is for, what fits in it, and where received goods are put away (ADR 0154,
-- phase WH2).

ALTER TABLE inventory.locations
    -- receiving:  goods arrive here and wait to be put away
    -- storage:    stock is kept here
    -- picking:    stock is kept here to pick from
    -- packing, shipping: goods on their way out
    -- quarantine: stock that may not be reserved, shipped or used
    ADD COLUMN purpose text NOT NULL DEFAULT 'storage'
        CHECK (purpose IN ('receiving', 'storage', 'picking', 'packing', 'shipping', 'quarantine')),
    -- What fits in it; empty: no limit. Put-away keeps to it, other moves do not.
    ADD COLUMN max_quantity  numeric(18,4) CHECK (max_quantity > 0),
    ADD COLUMN max_weight_kg numeric(12,3) CHECK (max_weight_kg > 0),
    ADD COLUMN max_volume_m3 numeric(12,4) CHECK (max_volume_m3 > 0),
    ADD COLUMN mixed_products boolean NOT NULL DEFAULT true,
    ADD COLUMN mixed_lots     boolean NOT NULL DEFAULT true;

-- Where goods that were received go: a product, else the products of a family, else everything.
CREATE TABLE inventory.putaway_rules (
    id           uuid PRIMARY KEY,
    company_id   uuid NOT NULL REFERENCES core.companies(id),
    warehouse_id uuid NOT NULL,
    product_id   uuid REFERENCES products.products(id),
    family_id    uuid REFERENCES products.product_families(id),
    -- one place, or any place of a zone
    location_id  uuid,
    zone         text CHECK (btrim(zone) <> '' AND char_length(zone) <= 40),
    -- the order among rules for the same goods
    position     integer NOT NULL DEFAULT 0 CHECK (position >= 0),
    created_at   timestamptz NOT NULL DEFAULT now(),
    CHECK (product_id IS NULL OR family_id IS NULL),
    CHECK ((location_id IS NULL) <> (zone IS NULL)),
    FOREIGN KEY (company_id, warehouse_id) REFERENCES inventory.warehouses (company_id, id),
    FOREIGN KEY (company_id, location_id) REFERENCES inventory.locations (company_id, id)
);
CREATE INDEX putaway_rules_warehouse_idx ON inventory.putaway_rules (company_id, warehouse_id);
CREATE INDEX putaway_rules_location_idx ON inventory.putaway_rules (location_id) WHERE location_id IS NOT NULL;
CREATE INDEX putaway_rules_product_idx ON inventory.putaway_rules (product_id) WHERE product_id IS NOT NULL;
CREATE INDEX putaway_rules_family_idx ON inventory.putaway_rules (family_id) WHERE family_id IS NOT NULL;
