-- Whether a unit moved during a count is read from the ledger (ADR 0159): the time in
-- `serial_stock` changes when the balances are rebuilt, and a unit without stock has no row there.
ALTER TABLE inventory.serial_count_units
    -- the last move of the unit when the count started (units that were expected)
    ADD COLUMN start_seq bigint,
    -- the last move of the unit when it was scanned
    ADD COLUMN seen_seq  bigint,
    DROP COLUMN seen_location_id;

UPDATE inventory.serial_count_units x
SET start_seq = CASE WHEN x.expected THEN
        (SELECT max(m.seq) FROM inventory.stock_moves m
         WHERE m.serial_unit_id = x.serial_unit_id AND m.created_at <= c.created_at) END,
    seen_seq = CASE WHEN x.found_at IS NOT NULL THEN
        (SELECT max(m.seq) FROM inventory.stock_moves m
         WHERE m.serial_unit_id = x.serial_unit_id AND m.created_at <= x.found_at) END
FROM inventory.serial_counts c
WHERE c.id = x.count_id;
