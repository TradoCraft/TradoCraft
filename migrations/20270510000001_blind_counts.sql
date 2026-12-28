-- Blind counts, recounts and the accuracy report (ADR 0158, phase WH4).

ALTER TABLE inventory.count_plans
    -- A difference above one of these is counted again before posting; NULL: not looked at.
    ADD COLUMN tolerance_percent numeric(5,2) CHECK (tolerance_percent BETWEEN 0 AND 100),
    -- in the company currency
    ADD COLUMN tolerance_value   numeric(18,2) CHECK (tolerance_value >= 0);

ALTER TABLE inventory.count_lines
    -- The stock when the counted quantity was entered: the count corrects the difference with this,
    -- so what moved afterwards is kept.
    ADD COLUMN stock_at_count numeric(18,4),
    -- The last move of the product at that moment (stock_moves.seq). Corrections after it are about
    -- the same difference and are not applied twice.
    ADD COLUMN counted_seq    bigint,
    -- Goes up each time the line has to be counted again. first_quantity is what was found first.
    ADD COLUMN round          integer NOT NULL DEFAULT 1,
    ADD COLUMN first_quantity numeric(18,4) CHECK (first_quantity >= 0);

-- Counts that are open now: from here on what moves is kept for them too.
UPDATE inventory.count_lines cl
SET stock_at_count = COALESCE((SELECT b.quantity FROM inventory.stock_balances b
                               WHERE b.company_id = cl.company_id AND b.product_id = cl.product_id
                                 AND b.location_id = cl.location_id AND b.lot_id IS NOT DISTINCT FROM cl.lot_id), 0),
    counted_seq = COALESCE((SELECT max(m.seq) FROM inventory.stock_moves m
                            WHERE m.company_id = cl.company_id AND m.product_id = cl.product_id), 0)
FROM inventory.counts c
WHERE c.id = cl.count_id AND c.status = 'counting' AND cl.counted_quantity IS NOT NULL;

-- The accuracy report reads the posted counts of a period.
CREATE INDEX counts_posted_idx ON inventory.counts (company_id, closed_at) WHERE status = 'posted';
