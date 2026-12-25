-- Two corrections of pick, pack and ship (ADR 0144).

-- What was asked for the rest of a short pick, to tell the same confirmation sent again from
-- another decision. For earlier picks it shows only when something was found elsewhere.
ALTER TABLE delivery.pick_list_lines
    ADD COLUMN short_action text CHECK (short_action IN ('back_order', 'reallocate'));
UPDATE delivery.pick_list_lines
SET short_action = CASE WHEN reallocated_quantity > 0 THEN 'reallocate' ELSE 'back_order' END
WHERE short_reason IS NOT NULL;
ALTER TABLE delivery.pick_list_lines
    ADD CONSTRAINT pick_list_lines_short_reason_and_action
    CHECK ((short_reason IS NULL) = (short_action IS NULL));

-- The highest package number a delivery note has given out. The number of a removed package is not
-- given to another one: its label may still be on a box.
ALTER TABLE delivery.delivery_notes
    ADD COLUMN last_package integer NOT NULL DEFAULT 0 CHECK (last_package >= 0);
UPDATE delivery.delivery_notes n
SET last_package = k.last
FROM (SELECT delivery_note_id, max(position) AS last FROM delivery.packages GROUP BY delivery_note_id) k
WHERE k.delivery_note_id = n.id;
