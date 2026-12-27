-- Transfers between warehouses in two steps (ADR 0155, phase WH2): what is sent goes to the virtual
-- location `transit` and comes out of it when it is received, returned or written off.

CREATE TABLE inventory.transfers (
    id                 uuid PRIMARY KEY,
    company_id         uuid NOT NULL REFERENCES core.companies(id),
    number             text NOT NULL,
    from_warehouse_id  uuid NOT NULL REFERENCES inventory.warehouses(id),
    to_warehouse_id    uuid NOT NULL REFERENCES inventory.warehouses(id),
    -- draft       being prepared; no stock has moved
    -- in_transit  sent, and something is still on its way
    -- done        nothing is on its way any more
    -- cancelled   a draft that was not sent
    status             text NOT NULL DEFAULT 'draft'
                       CHECK (status IN ('draft', 'in_transit', 'done', 'cancelled')),
    expected_on        date,
    note               text NOT NULL DEFAULT '',
    -- goes up with every change, so that a draft is not changed or sent by who saw an older one
    version            bigint NOT NULL DEFAULT 1,
    created_by         uuid NOT NULL REFERENCES core.users(id),
    created_at         timestamptz NOT NULL DEFAULT now(),
    sent_by            uuid REFERENCES core.users(id),
    sent_at            timestamptz,
    closed_by          uuid REFERENCES core.users(id),
    closed_at          timestamptz,
    UNIQUE (company_id, number),
    CHECK (from_warehouse_id <> to_warehouse_id),
    CHECK ((status IN ('in_transit', 'done')) = (sent_at IS NOT NULL)),
    CHECK ((status IN ('done', 'cancelled')) = (closed_at IS NOT NULL))
);
CREATE INDEX transfers_list_idx ON inventory.transfers (company_id, status, created_at);
CREATE INDEX transfers_from_idx ON inventory.transfers (from_warehouse_id) WHERE status = 'in_transit';
CREATE INDEX transfers_to_idx ON inventory.transfers (to_warehouse_id) WHERE status = 'in_transit';

CREATE TABLE inventory.transfer_lines (
    id                 uuid PRIMARY KEY,
    company_id         uuid NOT NULL REFERENCES core.companies(id),
    transfer_id        uuid NOT NULL REFERENCES inventory.transfers(id) ON DELETE CASCADE,
    position           integer NOT NULL,
    product_id         uuid NOT NULL REFERENCES products.products(id),
    from_location_id   uuid NOT NULL REFERENCES inventory.locations(id),
    lot_id             uuid REFERENCES inventory.lots(id),
    serial_unit_id     uuid REFERENCES engineering.serial_units(id),
    -- in the stock unit of the product; once the transfer is sent, what was sent
    quantity           numeric(18,4) NOT NULL CHECK (quantity > 0),
    received_quantity  numeric(18,4) NOT NULL DEFAULT 0 CHECK (received_quantity >= 0),
    returned_quantity  numeric(18,4) NOT NULL DEFAULT 0 CHECK (returned_quantity >= 0),
    lost_quantity      numeric(18,4) NOT NULL DEFAULT 0 CHECK (lost_quantity >= 0),
    CHECK (serial_unit_id IS NULL OR quantity = 1),
    CHECK (received_quantity + returned_quantity + lost_quantity <= quantity),
    UNIQUE (transfer_id, position),
    UNIQUE (transfer_id, serial_unit_id)
);
CREATE INDEX transfer_lines_product_idx ON inventory.transfer_lines (company_id, product_id);

-- The stock moves of each line. The id of a move is chosen by who books it, so a retry is
-- recognised here.
CREATE TABLE inventory.transfer_moves (
    move_id           uuid PRIMARY KEY REFERENCES inventory.stock_moves(id),
    company_id        uuid NOT NULL REFERENCES core.companies(id),
    transfer_line_id  uuid NOT NULL REFERENCES inventory.transfer_lines(id),
    step              text NOT NULL CHECK (step IN ('sent', 'received', 'returned', 'lost'))
);
CREATE INDEX transfer_moves_line_idx ON inventory.transfer_moves (transfer_line_id);
