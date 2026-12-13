-- Supplier catalogues (ADR 0110): terms on supplier products, a discount per supplier and dated
-- prices with quantity breaks. The single `unit_price` of a supplier product becomes a price set.

ALTER TABLE purchasing.suppliers
    -- the discount the company receives on this supplier's list prices
    ADD COLUMN discount_percent numeric(5, 2) NOT NULL DEFAULT 0
        CHECK (discount_percent >= 0 AND discount_percent <= 100);

ALTER TABLE purchasing.supplier_products
    -- as on the selling side (ADR 0084): no list price exists; the list price is a guide; the
    -- supplier's discount does not apply
    ADD COLUMN price_on_request    boolean NOT NULL DEFAULT false,
    ADD COLUMN price_is_indicative boolean NOT NULL DEFAULT false,
    ADD COLUMN non_discountable    boolean NOT NULL DEFAULT false,
    -- orders are placed in multiples of this quantity; null: none
    ADD COLUMN order_multiple      numeric(15, 4) CHECK (order_multiple > 0),
    -- the supplier's page or datasheet of the product
    ADD COLUMN url                 text NOT NULL DEFAULT ''
        CHECK (url = '' OR (url LIKE 'https://%' AND char_length(url) <= 2000));

ALTER TABLE purchasing.supplier_products
    ADD CONSTRAINT supplier_products_company_id_key UNIQUE (company_id, id);

-- The list prices of a supplier product. The rows of one `valid_from` are a price set; the set in
-- effect on a date is the one with the latest `valid_from` on or before it, and within it the
-- price of a quantity is the row with the largest `min_quantity` at or below it.
CREATE TABLE purchasing.supplier_prices (
    id                  uuid PRIMARY KEY,
    company_id          uuid NOT NULL REFERENCES core.companies(id) ON DELETE CASCADE,
    supplier_product_id uuid NOT NULL,
    valid_from          date NOT NULL,
    min_quantity        numeric(15, 4) NOT NULL CHECK (min_quantity > 0),
    unit_price          numeric(15, 4) NOT NULL CHECK (unit_price >= 0),
    created_by          uuid REFERENCES core.users(id),
    created_at          timestamptz NOT NULL DEFAULT now(),
    UNIQUE (supplier_product_id, valid_from, min_quantity),
    FOREIGN KEY (company_id, supplier_product_id)
        REFERENCES purchasing.supplier_products (company_id, id) ON DELETE CASCADE
);

CREATE INDEX supplier_prices_company_idx ON purchasing.supplier_prices (company_id);

-- Every price so far becomes a set of one row that started when the entry was made.
INSERT INTO purchasing.supplier_prices
    (id, company_id, supplier_product_id, valid_from, min_quantity, unit_price, created_at)
SELECT gen_random_uuid(), company_id, id, created_at::date, moq, unit_price, created_at
FROM purchasing.supplier_products;

ALTER TABLE purchasing.supplier_products DROP COLUMN unit_price;
