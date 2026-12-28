-- The quality of a lot: whether it can be used (ADR 0160, first part of phase WH5).

ALTER TABLE inventory.lots
    ADD COLUMN status text NOT NULL DEFAULT 'available'
        CHECK (status IN ('available', 'quarantine', 'blocked'));
-- The few lots that cannot be used.
CREATE INDEX lots_restricted_idx ON inventory.lots (company_id, status) WHERE status <> 'available';

-- Who decided what about a lot, and why.
CREATE TABLE inventory.lot_status_changes (
    id           uuid PRIMARY KEY,
    company_id   uuid NOT NULL REFERENCES core.companies(id),
    lot_id       uuid NOT NULL REFERENCES inventory.lots(id),
    -- empty for a lot that arrived in quarantine
    from_status  text,
    to_status    text NOT NULL CHECK (to_status IN ('available', 'quarantine', 'blocked')),
    reason       text NOT NULL DEFAULT '',
    changed_by   uuid NOT NULL REFERENCES core.users(id),
    changed_at   timestamptz NOT NULL DEFAULT clock_timestamp()
);
CREATE INDEX lot_status_changes_lot_idx ON inventory.lot_status_changes (lot_id, changed_at DESC);

-- New lots of these products, or from these suppliers, start in quarantine.
CREATE TABLE inventory.quarantine_rules (
    id           uuid PRIMARY KEY,
    company_id   uuid NOT NULL REFERENCES core.companies(id),
    product_id   uuid REFERENCES products.products(id),
    supplier_id  uuid REFERENCES purchasing.suppliers(id),
    created_by   uuid NOT NULL REFERENCES core.users(id),
    created_at   timestamptz NOT NULL DEFAULT now(),
    CHECK (num_nonnulls(product_id, supplier_id) = 1),
    UNIQUE (company_id, product_id),
    UNIQUE (company_id, supplier_id)
);
