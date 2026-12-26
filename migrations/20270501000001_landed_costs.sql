-- Landed costs (ADR 0148, phase L7): a free line of an approved supplier invoice, such as freight
-- or customs duties, spread over goods receipt lines. Its amount leaves the purchase expense and
-- joins the value of the stock, for the share of the goods that is still there.
CREATE TABLE finance.landed_costs (
    id                uuid PRIMARY KEY,
    company_id        uuid NOT NULL REFERENCES core.companies(id) ON DELETE CASCADE,
    -- Both are emptied when the invoice of a landed cost that was taken back is edited or deleted.
    invoice_id        uuid REFERENCES finance.supplier_invoices(id) ON DELETE SET NULL,
    invoice_line_id   uuid REFERENCES finance.supplier_invoice_lines(id) ON DELETE SET NULL,
    description       text NOT NULL,
    basis             text NOT NULL CHECK (basis IN ('value', 'quantity', 'weight')),
    -- In the company currency: the line less its approved credit notes, at the rate of the invoice.
    amount            numeric(28, 2) NOT NULL CHECK (amount > 0),
    -- The same in the currency of the invoice. The backfill takes it off the expense account at the
    -- rate it books the approval at, which can have changed since.
    net_amount        numeric(28, 2) NOT NULL CHECK (net_amount > 0),
    created_by        uuid NOT NULL REFERENCES core.users(id),
    created_at        timestamptz NOT NULL DEFAULT now(),
    cancelled_by      uuid REFERENCES core.users(id),
    cancelled_at      timestamptz,
    CHECK ((cancelled_by IS NULL) = (cancelled_at IS NULL)),
    CHECK (cancelled_at IS NOT NULL OR (invoice_id IS NOT NULL AND invoice_line_id IS NOT NULL)),
    UNIQUE (company_id, id)
);
-- A line is spread once; taken back, it can be spread again.
CREATE UNIQUE INDEX landed_costs_live_idx ON finance.landed_costs (invoice_line_id)
    WHERE cancelled_at IS NULL;
CREATE INDEX landed_costs_invoice_idx ON finance.landed_costs (company_id, invoice_id);

CREATE TABLE finance.landed_cost_lines (
    id                     uuid PRIMARY KEY,
    company_id             uuid NOT NULL REFERENCES core.companies(id) ON DELETE CASCADE,
    landed_cost_id         uuid NOT NULL,
    position               integer NOT NULL,
    goods_receipt_line_id  uuid NOT NULL REFERENCES purchasing.goods_receipt_lines(id) ON DELETE RESTRICT,
    amount                 numeric(28, 2) NOT NULL CHECK (amount >= 0),
    FOREIGN KEY (company_id, landed_cost_id) REFERENCES finance.landed_costs (company_id, id) ON DELETE CASCADE,
    UNIQUE (landed_cost_id, goods_receipt_line_id)
);
CREATE INDEX landed_cost_lines_receipt_idx ON finance.landed_cost_lines (goods_receipt_line_id);

ALTER TABLE inventory.cost_adjustments
    DROP CONSTRAINT cost_adjustments_reason_check,
    ADD CONSTRAINT cost_adjustments_reason_check
        CHECK (reason IN ('reversal', 'rounding', 'opening', 'invoice_price', 'landed_cost'));
