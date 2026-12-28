-- Blind counts, recounts and the accuracy report (ADR 0158, phase WH4).

ALTER TABLE inventory.count_plans
    -- A difference above one of these is counted again before posting; NULL: not looked at.
    ADD COLUMN tolerance_percent numeric(5,2) CHECK (tolerance_percent BETWEEN 0 AND 100),
    -- in the company currency
    ADD COLUMN tolerance_value   numeric(18,2) CHECK (tolerance_value >= 0);

ALTER TABLE inventory.count_lines
    -- The stock when the counted quantity was entered: the count corrects the difference with this,
    -- so what moved afterwards is kept. NULL on lines from before this column.
    ADD COLUMN stock_at_count numeric(18,4),
    -- The difference was too large: counted a second time. first_quantity is what was found first.
    ADD COLUMN recount        boolean NOT NULL DEFAULT false,
    ADD COLUMN first_quantity numeric(18,4) CHECK (first_quantity >= 0);

-- The accuracy report reads the posted counts of a period.
CREATE INDEX counts_posted_idx ON inventory.counts (company_id, closed_at) WHERE status = 'posted';
