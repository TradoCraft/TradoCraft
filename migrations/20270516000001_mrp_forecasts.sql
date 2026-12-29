-- Demand forecasts (ADR 0109): how many of a product a company expects to sell in a period. The
-- planning needs what is not sold yet on the first day of the period.
CREATE TABLE mrp.forecasts (
    id            uuid PRIMARY KEY,
    company_id    uuid NOT NULL REFERENCES core.companies(id) ON DELETE CASCADE,
    product_id    uuid NOT NULL REFERENCES products.products(id),
    -- both days included; the periods of a product do not overlap (checked on write, under a lock)
    period_start  date NOT NULL,
    period_end    date NOT NULL,
    quantity      numeric(18,4) NOT NULL CHECK (quantity > 0),
    notes         text NOT NULL DEFAULT '',
    created_by    uuid NOT NULL REFERENCES core.users(id),
    created_at    timestamptz NOT NULL DEFAULT now(),
    updated_at    timestamptz NOT NULL DEFAULT now(),
    CHECK (period_end >= period_start),
    UNIQUE (company_id, product_id, period_start)
);

CREATE TRIGGER mrp_dirty BEFORE INSERT OR DELETE OR UPDATE OF company_id, product_id, period_start, period_end, quantity
    ON mrp.forecasts FOR EACH ROW EXECUTE FUNCTION mrp.mark_changed_input('direct');

-- What was sold of a product, for its forecasts.
CREATE INDEX sales_order_lines_product_idx ON sales.order_lines (product_id) WHERE product_id IS NOT NULL;
