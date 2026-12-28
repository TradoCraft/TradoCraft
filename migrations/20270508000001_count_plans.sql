-- Planned cycle counts (ADR 0157, phase WH4): products get a class per warehouse by the value of
-- what was used of them, and each class is counted every so many days, a few places a day.

CREATE TABLE inventory.count_plans (
    warehouse_id  uuid PRIMARY KEY,
    company_id    uuid NOT NULL REFERENCES core.companies(id),
    active        boolean NOT NULL DEFAULT true,
    -- how far back the use of the products is looked at
    period_months integer NOT NULL DEFAULT 12 CHECK (period_months BETWEEN 1 AND 36),
    -- the products that make up this part of the value are class A; up to b_share class B; the rest C
    a_share       numeric(5,2) NOT NULL DEFAULT 80 CHECK (a_share > 0),
    b_share       numeric(5,2) NOT NULL DEFAULT 95 CHECK (b_share <= 100),
    -- each class is counted once in this many days
    a_days        integer NOT NULL DEFAULT 30  CHECK (a_days BETWEEN 1 AND 1095),
    b_days        integer NOT NULL DEFAULT 90  CHECK (b_days BETWEEN 1 AND 1095),
    c_days        integer NOT NULL DEFAULT 365 CHECK (c_days BETWEEN 1 AND 1095),
    classified_on date NOT NULL,
    -- the last day the worker looked at this plan
    checked_on    date,
    -- who set the plan up: the counts the worker makes are in their name
    updated_by    uuid NOT NULL REFERENCES core.users(id),
    updated_at    timestamptz NOT NULL DEFAULT now(),
    CHECK (a_share < b_share),
    FOREIGN KEY (company_id, warehouse_id) REFERENCES inventory.warehouses (company_id, id)
);

CREATE TABLE inventory.count_classes (
    warehouse_id     uuid NOT NULL REFERENCES inventory.count_plans(warehouse_id),
    company_id       uuid NOT NULL REFERENCES core.companies(id),
    product_id       uuid NOT NULL REFERENCES products.products(id),
    computed_class   text NOT NULL CHECK (computed_class IN ('A', 'B', 'C')),
    -- set by hand; goes before the computed one
    fixed_class      text CHECK (fixed_class IN ('A', 'B', 'C')),
    -- value of what was issued in the period, in the company currency
    value            numeric(28,8) NOT NULL DEFAULT 0,
    -- the part of it from before average costing, at the standard cost of that time
    older_value      numeric(28,8) NOT NULL DEFAULT 0,
    -- issued without a known cost: not in the value
    unknown_quantity numeric(20,4) NOT NULL DEFAULT 0,
    PRIMARY KEY (warehouse_id, product_id)
);

ALTER TABLE inventory.counts ADD COLUMN planned boolean NOT NULL DEFAULT false;
-- One planned count at a time in a warehouse.
CREATE UNIQUE INDEX counts_planned_open_idx ON inventory.counts (warehouse_id) WHERE planned AND status = 'counting';
-- When a product was last counted at a location.
CREATE INDEX count_lines_place_idx ON inventory.count_lines (company_id, product_id, location_id);
