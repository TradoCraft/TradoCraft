-- The order of work within a day of a work centre (ADR 0163). Null: not put in order, it comes after
-- those that are. It is cleared when the operation goes to another day or work centre.
ALTER TABLE production.order_operations
    ADD COLUMN day_rank integer CHECK (day_rank > 0);
