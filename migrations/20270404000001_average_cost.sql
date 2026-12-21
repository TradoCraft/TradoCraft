-- Average cost in inventory (ADR 0019, ADR 0123 decision 4): one weighted average cost per company
-- and product, kept in the transaction of every move, cost adjustments that keep reversals and
-- rounding from changing it, and the exchange rates that bring foreign-currency costs into the
-- company currency.

-- ---------------------------------------------------------------------------------------------
-- Exchange rates: how many units of the company currency one unit of `currency` is worth, from
-- `rate_date` until the next rate of that currency.
-- ---------------------------------------------------------------------------------------------
CREATE TABLE core.exchange_rates (
    id          uuid PRIMARY KEY,
    company_id  uuid NOT NULL REFERENCES core.companies(id),
    currency    char(3) NOT NULL CHECK (currency ~ '^[A-Z]{3}$'),
    rate_date   date NOT NULL,
    rate        numeric(18,8) NOT NULL CHECK (rate > 0),
    source      text NOT NULL DEFAULT 'manual' CHECK (source IN ('manual', 'import')),
    created_by  uuid REFERENCES core.users(id),
    created_at  timestamptz NOT NULL DEFAULT now(),
    updated_at  timestamptz NOT NULL DEFAULT now(),
    UNIQUE (company_id, currency, rate_date)
);

-- ---------------------------------------------------------------------------------------------
-- The value of a move in the company currency: quantity × unit cost × exchange rate. Moves posted
-- before average costing have none; the opening cost adjustments below carry their value.
-- (Adding nullable columns rewrites no row, so the append-only trigger is not involved.)
-- ---------------------------------------------------------------------------------------------
ALTER TABLE inventory.stock_moves
    ADD COLUMN exchange_rate numeric(18,8) CHECK (exchange_rate > 0),
    ADD COLUMN value         numeric(28,8) CHECK (value >= 0);

-- ---------------------------------------------------------------------------------------------
-- Projection: stock on hand at internal locations per company and product, its value and the
-- weighted average cost, written in the transaction of each move. Can be rebuilt.
-- ---------------------------------------------------------------------------------------------
CREATE TABLE inventory.product_costs (
    company_id    uuid NOT NULL REFERENCES core.companies(id),
    product_id    uuid NOT NULL REFERENCES products.products(id),
    quantity      numeric(20,4) NOT NULL DEFAULT 0,
    value         numeric(28,8) NOT NULL DEFAULT 0,
    -- Value / quantity while there is stock; the last average when there is none; NULL before the
    -- first costed receipt.
    -- 14 integer digits like standard_cost, which seeds it.
    average_cost  numeric(20,6) CHECK (average_cost >= 0),
    updated_at    timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (company_id, product_id)
);

-- ---------------------------------------------------------------------------------------------
-- Cost adjustments: changes of stock value without a change of quantity. Append-only, in ledger
-- order (their `seq` comes from the stock move sequence).
--   reversal       a reversal moved stock at the original cost; this restores the average
--   rounding       the quantity reached zero with a value left over
--   opening        the value of the stock on hand when average costing started
--   invoice_price  a supplier invoice priced the receipt differently; `price_difference` is the
--                  share that was already issued (for the price difference account)
-- ---------------------------------------------------------------------------------------------
CREATE TABLE inventory.cost_adjustments (
    id                uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    seq               bigint NOT NULL UNIQUE,
    company_id        uuid NOT NULL REFERENCES core.companies(id),
    product_id        uuid NOT NULL REFERENCES products.products(id),
    move_id           uuid REFERENCES inventory.stock_moves(id),
    amount            numeric(28,8) NOT NULL,
    price_difference  numeric(28,8) NOT NULL DEFAULT 0,
    reason            text NOT NULL CHECK (reason IN ('reversal', 'rounding', 'opening', 'invoice_price')),
    reference_type    text,
    reference_id      uuid,
    created_by        uuid REFERENCES core.users(id),
    created_at        timestamptz NOT NULL DEFAULT now(),
    CHECK ((reference_type IS NULL) = (reference_id IS NULL))
);
CREATE INDEX cost_adjustments_product_idx ON inventory.cost_adjustments (company_id, product_id, seq);
CREATE INDEX cost_adjustments_move_idx ON inventory.cost_adjustments (move_id) WHERE move_id IS NOT NULL;
-- Revaluations of an invoice line: a new approval books only the change against what was booked.
CREATE INDEX cost_adjustments_reference_idx ON inventory.cost_adjustments
    (company_id, reference_type, reference_id) WHERE reference_type IS NOT NULL;

CREATE FUNCTION inventory.refuse_cost_adjustment_change() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    RAISE EXCEPTION 'inventory.cost_adjustments is append-only: add an adjustment instead'
        USING ERRCODE = 'restrict_violation';
END $$;
CREATE TRIGGER cost_adjustments_immutable BEFORE UPDATE OR DELETE ON inventory.cost_adjustments
    FOR EACH ROW EXECUTE FUNCTION inventory.refuse_cost_adjustment_change();
CREATE TRIGGER cost_adjustments_no_truncate BEFORE TRUNCATE ON inventory.cost_adjustments
    FOR EACH STATEMENT EXECUTE FUNCTION inventory.refuse_cost_adjustment_change();

-- ---------------------------------------------------------------------------------------------
-- Start: the stock on hand enters at the standard cost of the product (what moves were booked at
-- until now), zero without one. Negative stock has no value.
-- ---------------------------------------------------------------------------------------------
-- Values are held with 20 integer digits (the most the application can compute with at eight
-- decimals). A stock larger than that is not truncated: the upgrade stops and names the products,
-- whose standard cost or quantity must be corrected first.
DO $$
DECLARE
    too_large text;
BEGIN
    SELECT string_agg(p.id::text, ', ' ORDER BY p.id) INTO too_large
    FROM (
        SELECT sb.company_id, sb.product_id, sum(sb.quantity) AS quantity
        FROM inventory.stock_balances sb
        JOIN inventory.locations l ON l.id = sb.location_id AND l.kind = 'internal'
        GROUP BY sb.company_id, sb.product_id
    ) b
    JOIN products.products p ON p.id = b.product_id
    WHERE abs(b.quantity) >= 1e16
       OR (b.quantity > 0 AND b.quantity * COALESCE(p.standard_cost, 0) >= 1e20);
    IF too_large IS NOT NULL THEN
        RAISE EXCEPTION 'average costing cannot value the stock of these products: %', too_large
            USING HINT = 'Correct their standard cost or quantity on hand (at most 20 integer digits of value, 16 of quantity), then run the upgrade again.';
    END IF;
END $$;

INSERT INTO inventory.product_costs (company_id, product_id, quantity, value, average_cost)
SELECT b.company_id, b.product_id, b.quantity,
       CASE WHEN b.quantity > 0 THEN b.quantity * COALESCE(p.standard_cost, 0) ELSE 0 END,
       p.standard_cost
FROM (
    SELECT sb.company_id, sb.product_id, sum(sb.quantity) AS quantity
    FROM inventory.stock_balances sb
    JOIN inventory.locations l ON l.id = sb.location_id AND l.kind = 'internal'
    GROUP BY sb.company_id, sb.product_id
) b
JOIN products.products p ON p.id = b.product_id;

INSERT INTO inventory.cost_adjustments (seq, company_id, product_id, amount, reason)
SELECT nextval(pg_get_serial_sequence('inventory.stock_moves', 'seq')), company_id, product_id, value, 'opening'
FROM inventory.product_costs
WHERE value <> 0
ORDER BY company_id, product_id;
