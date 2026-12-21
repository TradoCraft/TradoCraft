-- Automatic posting (ADR 0123, phase L2): where documents post to, and whether they post.
--
-- A company posts its documents to the ledger once `automatic_posting` is on. The accounts come
-- from `account_mappings`: one account per role for the company, overridden per product family
-- or per product. VAT goes by `tax_mappings`: per direction, VAT regime and rate, the VAT account
-- and the tax grid tags of the base and of the tax. A missing mapping blocks the posting (422);
-- nothing goes to a suspense account.

ALTER TABLE accounting.settings
    ADD COLUMN automatic_posting boolean NOT NULL DEFAULT false;

CREATE TABLE accounting.account_mappings (
    id                 uuid PRIMARY KEY,
    company_id         uuid NOT NULL REFERENCES core.companies(id),
    role               text NOT NULL CHECK (role IN (
                           'receivable', 'payable', 'sales_goods', 'sales_services', 'stock',
                           'goods_received_not_invoiced', 'cost_of_goods_sold', 'price_difference',
                           'stock_adjustment', 'scrap', 'work_in_progress', 'service_cost',
                           'purchase_expense')),
    -- At most one of the two: a mapping for a product family or a product overrides the
    -- company's. They are not checked against the products tables (the ledger reads no other
    -- module's tables).
    product_family_id  uuid,
    product_id         uuid,
    account_id         uuid NOT NULL,
    version            bigint NOT NULL DEFAULT 1,
    created_at         timestamptz NOT NULL DEFAULT now(),
    updated_at         timestamptz NOT NULL DEFAULT now(),
    CHECK (product_family_id IS NULL OR product_id IS NULL),
    -- Receivables and payables belong to the partner, not to a product.
    CHECK (role NOT IN ('receivable', 'payable') OR (product_family_id IS NULL AND product_id IS NULL)),
    FOREIGN KEY (company_id, account_id) REFERENCES accounting.accounts (company_id, id)
);
CREATE UNIQUE INDEX account_mappings_scope_uq ON accounting.account_mappings (
    company_id, role,
    COALESCE(product_family_id, '00000000-0000-0000-0000-000000000000'::uuid),
    COALESCE(product_id, '00000000-0000-0000-0000-000000000000'::uuid));
CREATE TRIGGER account_mappings_bump_version BEFORE UPDATE ON accounting.account_mappings
    FOR EACH ROW EXECUTE FUNCTION core.bump_row_version();

CREATE TABLE accounting.tax_mappings (
    id            uuid PRIMARY KEY,
    company_id    uuid NOT NULL REFERENCES core.companies(id),
    -- sales: customer invoices and credit notes; purchase: supplier invoices.
    direction     text NOT NULL CHECK (direction IN ('sales', 'purchase')),
    vat_regime    text NOT NULL CHECK (vat_regime IN ('domestic', 'domestic_reverse_charge', 'intra_eu', 'outside_eu')),
    -- The rate charged: 0 for the regimes without VAT.
    vat_rate      numeric(5,2) NOT NULL CHECK (vat_rate >= 0 AND vat_rate <= 100),
    -- Where the VAT goes. Only needed when there is VAT to post.
    account_id    uuid,
    tax_code      text NOT NULL DEFAULT '' CHECK (length(tax_code) <= 32),
    -- Tax grid tags of the base (net) lines and of the VAT line, for the VAT report (L6).
    base_tags     text[] NOT NULL DEFAULT '{}',
    tax_tags      text[] NOT NULL DEFAULT '{}',
    version       bigint NOT NULL DEFAULT 1,
    created_at    timestamptz NOT NULL DEFAULT now(),
    updated_at    timestamptz NOT NULL DEFAULT now(),
    UNIQUE (company_id, direction, vat_regime, vat_rate),
    FOREIGN KEY (company_id, account_id) REFERENCES accounting.accounts (company_id, id)
);
CREATE TRIGGER tax_mappings_bump_version BEFORE UPDATE ON accounting.tax_mappings
    FOR EACH ROW EXECUTE FUNCTION core.bump_row_version();
