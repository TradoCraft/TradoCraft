-- Cost centre, project and other analytic accounts on purchase orders and supplier invoices (ADR
-- 0147, phase L5), at most one per dimension, as on a journal line.
CREATE TABLE purchasing.purchase_order_analytics (
    company_id           uuid NOT NULL REFERENCES core.companies(id) ON DELETE CASCADE,
    order_id             uuid NOT NULL REFERENCES purchasing.purchase_orders(id) ON DELETE CASCADE,
    dimension_id         uuid NOT NULL,
    analytic_account_id  uuid NOT NULL,
    PRIMARY KEY (order_id, dimension_id),
    FOREIGN KEY (company_id, dimension_id) REFERENCES accounting.analytic_dimensions (company_id, id),
    FOREIGN KEY (dimension_id, analytic_account_id) REFERENCES accounting.analytic_accounts (dimension_id, id)
);

-- What was ordered per value of a dimension.
CREATE INDEX purchase_order_analytics_dimension_idx
    ON purchasing.purchase_order_analytics (company_id, dimension_id);

CREATE TABLE finance.supplier_invoice_line_analytics (
    company_id           uuid NOT NULL REFERENCES core.companies(id) ON DELETE CASCADE,
    line_id              uuid NOT NULL REFERENCES finance.supplier_invoice_lines(id) ON DELETE CASCADE,
    dimension_id         uuid NOT NULL,
    analytic_account_id  uuid NOT NULL,
    PRIMARY KEY (line_id, dimension_id),
    FOREIGN KEY (company_id, dimension_id) REFERENCES accounting.analytic_dimensions (company_id, id),
    FOREIGN KEY (dimension_id, analytic_account_id) REFERENCES accounting.analytic_accounts (dimension_id, id)
);

-- Those of the invoice line an asset was made of. The asset can get others afterwards, but its value
-- leaves the expense account with the ones the invoice was booked on.
CREATE TABLE accounting.asset_source_analytics (
    company_id           uuid NOT NULL REFERENCES core.companies(id) ON DELETE CASCADE,
    asset_id             uuid NOT NULL,
    dimension_id         uuid NOT NULL,
    analytic_account_id  uuid NOT NULL,
    PRIMARY KEY (asset_id, dimension_id),
    FOREIGN KEY (company_id, asset_id) REFERENCES accounting.assets (company_id, id) ON DELETE CASCADE,
    FOREIGN KEY (company_id, dimension_id) REFERENCES accounting.analytic_dimensions (company_id, id),
    FOREIGN KEY (dimension_id, analytic_account_id) REFERENCES accounting.analytic_accounts (dimension_id, id)
);
