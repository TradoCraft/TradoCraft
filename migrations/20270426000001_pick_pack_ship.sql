-- Pick, pack and ship (ADR 0143, phase WH3): pick lists over several delivery notes, confirmed
-- by scanning, and the packages a delivery note leaves in.

-- Where a location is on the walk through the warehouse, and the zone it is in. A pick list is
-- walked in this order; 0 is "no place in the walk" and comes last.
ALTER TABLE inventory.locations
    ADD COLUMN pick_sequence integer NOT NULL DEFAULT 0 CHECK (pick_sequence >= 0),
    ADD COLUMN zone          text    NOT NULL DEFAULT '' CHECK (char_length(zone) <= 40);

-- The GS1 company prefix the company's own SSCCs start with; without one no SSCC is generated.
ALTER TABLE delivery.settings
    ADD COLUMN gs1_company_prefix text CHECK (gs1_company_prefix ~ '^[0-9]{4,12}$');

CREATE TABLE delivery.pick_lists (
    id           uuid PRIMARY KEY,
    company_id   uuid NOT NULL REFERENCES core.companies(id),
    number       text NOT NULL,
    -- the lists of a wave that was split by zone share a number
    wave_number  text,
    warehouse_id uuid NOT NULL REFERENCES inventory.warehouses(id),
    -- the zone the list was made for; empty: the whole warehouse
    zone         text NOT NULL DEFAULT '',
    status       text NOT NULL DEFAULT 'open' CHECK (status IN ('open', 'completed', 'cancelled')),
    assigned_to  uuid REFERENCES core.users(id),
    notes        text NOT NULL DEFAULT '',
    created_by   uuid REFERENCES core.users(id),
    created_at   timestamptz NOT NULL DEFAULT now(),
    closed_at    timestamptz,
    UNIQUE (company_id, number),
    CHECK ((status = 'open') = (closed_at IS NULL))
);
CREATE INDEX pick_lists_list_idx ON delivery.pick_lists (company_id, status, created_at);

-- One line per pick of a delivery note. What had to be picked is kept here, because a short pick
-- changes (or removes) the line of the delivery note.
CREATE TABLE delivery.pick_list_lines (
    id                    uuid PRIMARY KEY,
    company_id            uuid NOT NULL REFERENCES core.companies(id),
    pick_list_id          uuid NOT NULL REFERENCES delivery.pick_lists(id) ON DELETE CASCADE,
    delivery_note_id      uuid NOT NULL REFERENCES delivery.delivery_notes(id),
    delivery_note_line_id uuid REFERENCES delivery.delivery_note_lines(id) ON DELETE SET NULL,
    product_id            uuid NOT NULL REFERENCES products.products(id),
    location_id           uuid NOT NULL REFERENCES inventory.locations(id),
    lot_id                uuid REFERENCES inventory.lots(id),
    serial_unit_id        uuid REFERENCES engineering.serial_units(id),
    quantity              numeric(18,4) NOT NULL CHECK (quantity > 0),
    -- open      still to pick
    -- picked    everything picked
    -- short     less was picked, with a reason
    -- released  the list was closed before it was picked; the note line can go on another list
    status                text NOT NULL DEFAULT 'open' CHECK (status IN ('open', 'picked', 'short', 'released')),
    picked_quantity       numeric(18,4) CHECK (picked_quantity >= 0 AND picked_quantity <= quantity),
    short_reason          text CHECK (short_reason IN ('not_found', 'too_few', 'damaged', 'other')),
    short_note            text NOT NULL DEFAULT '',
    -- the part of the shortage that was found at other places and added to the list
    reallocated_quantity  numeric(18,4) NOT NULL DEFAULT 0 CHECK (reallocated_quantity >= 0),
    picked_by             uuid REFERENCES core.users(id),
    picked_at             timestamptz,
    CHECK ((status IN ('picked', 'short')) = (picked_quantity IS NOT NULL)),
    CHECK ((status = 'short') = (short_reason IS NOT NULL))
);
CREATE INDEX pick_list_lines_list_idx ON delivery.pick_list_lines (pick_list_id);
CREATE INDEX pick_list_lines_note_idx ON delivery.pick_list_lines (delivery_note_id);
CREATE INDEX pick_list_lines_note_line_idx ON delivery.pick_list_lines (delivery_note_line_id);
-- A line of a delivery note is picked once: on one list at a time, and not again after that.
CREATE UNIQUE INDEX pick_list_lines_once_idx ON delivery.pick_list_lines (delivery_note_line_id)
    WHERE status <> 'released';

-- The packages a delivery note leaves in, numbered from 1 within the note.
CREATE TABLE delivery.packages (
    id               uuid PRIMARY KEY,
    company_id       uuid NOT NULL REFERENCES core.companies(id),
    delivery_note_id uuid NOT NULL REFERENCES delivery.delivery_notes(id) ON DELETE CASCADE,
    position         integer NOT NULL CHECK (position > 0),
    package_type     text NOT NULL DEFAULT 'box'
                     CHECK (package_type IN ('box', 'pallet', 'crate', 'envelope', 'other')),
    weight_kg        numeric(12,3) CHECK (weight_kg > 0),
    length_cm        numeric(8,1) CHECK (length_cm > 0),
    width_cm         numeric(8,1) CHECK (width_cm > 0),
    height_cm        numeric(8,1) CHECK (height_cm > 0),
    -- Serial Shipping Container Code (GS1 AI 00), with its check digit
    sscc             text CHECK (sscc ~ '^[0-9]{18}$'),
    created_by       uuid REFERENCES core.users(id),
    created_at       timestamptz NOT NULL DEFAULT now(),
    updated_at       timestamptz NOT NULL DEFAULT now(),
    UNIQUE (delivery_note_id, position)
);
CREATE UNIQUE INDEX packages_sscc_idx ON delivery.packages (company_id, sscc) WHERE sscc IS NOT NULL;

-- What is in a package: (a part of) a line of its delivery note, in the stock unit.
CREATE TABLE delivery.package_lines (
    package_id            uuid NOT NULL REFERENCES delivery.packages(id) ON DELETE CASCADE,
    delivery_note_line_id uuid NOT NULL REFERENCES delivery.delivery_note_lines(id),
    company_id            uuid NOT NULL REFERENCES core.companies(id),
    quantity              numeric(18,4) NOT NULL CHECK (quantity > 0),
    PRIMARY KEY (package_id, delivery_note_line_id)
);
CREATE INDEX package_lines_note_line_idx ON delivery.package_lines (delivery_note_line_id);
