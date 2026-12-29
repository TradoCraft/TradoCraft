-- The trace of a lot or serial number (ADR 0161) looks up the moves of a lot, and every unit a
-- component was ever built into.
CREATE INDEX stock_moves_lot_idx ON inventory.stock_moves (lot_id, seq DESC) WHERE lot_id IS NOT NULL;
CREATE INDEX serial_unit_components_child_idx ON engineering.serial_unit_components (child_id);
