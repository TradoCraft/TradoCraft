-- How much of a product a picking location should hold (ADR 0156, phase WH2): below the minimum it
-- is filled up to the maximum from storage.

CREATE TABLE inventory.replenishment_levels (
    id           uuid PRIMARY KEY,
    company_id   uuid NOT NULL REFERENCES core.companies(id),
    location_id  uuid NOT NULL,
    product_id   uuid NOT NULL REFERENCES products.products(id),
    -- in the stock unit of the product
    min_quantity numeric(18,4) NOT NULL CHECK (min_quantity > 0),
    max_quantity numeric(18,4) NOT NULL,
    created_at   timestamptz NOT NULL DEFAULT now(),
    CHECK (max_quantity >= min_quantity),
    UNIQUE (location_id, product_id),
    FOREIGN KEY (company_id, location_id) REFERENCES inventory.locations (company_id, id)
);
CREATE INDEX replenishment_levels_product_idx ON inventory.replenishment_levels (company_id, product_id);
