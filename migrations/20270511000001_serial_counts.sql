-- Counting units with a serial number (ADR 0159, last part of phase WH4).

CREATE TABLE inventory.serial_counts (
    id           uuid PRIMARY KEY,
    company_id   uuid NOT NULL REFERENCES core.companies(id),
    number       text NOT NULL,
    location_id  uuid NOT NULL REFERENCES inventory.locations(id),
    -- only the units of this product
    product_id   uuid REFERENCES products.products(id),
    status       text NOT NULL DEFAULT 'counting' CHECK (status IN ('counting', 'posted', 'cancelled')),
    note         text NOT NULL DEFAULT '',
    created_by   uuid NOT NULL REFERENCES core.users(id),
    created_at   timestamptz NOT NULL DEFAULT now(),
    closed_by    uuid REFERENCES core.users(id),
    closed_at    timestamptz,
    UNIQUE (company_id, number)
);
CREATE INDEX serial_counts_created_idx ON inventory.serial_counts (company_id, created_at DESC);

-- What was at the location when the count started, and what was scanned there.
CREATE TABLE inventory.serial_count_units (
    count_id            uuid NOT NULL REFERENCES inventory.serial_counts(id),
    serial_unit_id      uuid NOT NULL REFERENCES engineering.serial_units(id),
    company_id          uuid NOT NULL REFERENCES core.companies(id),
    expected            boolean NOT NULL,
    found_at            timestamptz,
    found_by            uuid REFERENCES core.users(id),
    -- Where the system had the unit, and its status, when it was scanned: a unit that moved since
    -- is not moved back.
    seen_location_id    uuid REFERENCES inventory.locations(id),
    seen_status         text,
    -- Kept when the count is closed; worked out from the stock while it is open.
    result              text CHECK (result IN ('missing', 'left', 'here', 'moved', 'elsewhere',
                                               'unlocated', 'scrapped', 'unavailable')),
    -- What was decided about a missing unit.
    action              text CHECK (action IN ('scrap', 'move', 'keep')),
    system_location_id  uuid REFERENCES inventory.locations(id),
    -- The last move the count posted for the unit.
    move_id             uuid REFERENCES inventory.stock_moves(id),
    PRIMARY KEY (count_id, serial_unit_id),
    CHECK (expected OR found_at IS NOT NULL)
);
CREATE INDEX serial_count_units_unit_idx ON inventory.serial_count_units (serial_unit_id);
