-- Barcodes and scanning (ADR 0124): several barcodes per product, each optionally for a unit of
-- the product (the box barcode means 12 pieces), replacing products.barcode; and a scannable
-- code on every stock location.

-- ---------------------------------------------------------------------------------------------
-- Product barcodes. Products are shared master data (no company_id), and so are their barcodes:
-- a code belongs to one product in the whole installation.
-- ---------------------------------------------------------------------------------------------
CREATE TABLE inventory.product_barcodes (
    id          uuid PRIMARY KEY,
    product_id  uuid NOT NULL REFERENCES products.products(id) ON DELETE CASCADE,
    -- What the scanner sends: no surrounding spaces, no control characters.
    code        text NOT NULL CHECK (code <> '' AND code = btrim(code) AND code !~ '[[:cntrl:]]'),
    -- The unit the code stands for (a box): one of the product's own units, whose factor gives
    -- the stock units per scan. NULL: one stock unit. The key is checked at commit, so the units
    -- of a product can be replaced (deleted and inserted again) in one transaction.
    uom_code    text,
    -- Order in the product: the first barcode without a unit is the product's main barcode
    -- (exported, printed on labels).
    position    integer NOT NULL DEFAULT 0,
    -- Every length of GTIN (EAN-8, UPC-A, EAN-13, GTIN-14) in its GTIN-14 form, so that a GTIN read
    -- from a GS1 code (always 14 digits) finds the EAN-13 printed on the product, and two
    -- spellings of one GTIN cannot belong to two products.
    gtin14      text GENERATED ALWAYS AS (
                    CASE WHEN code ~ '^([0-9]{8}|[0-9]{12,14})$' THEN lpad(code, 14, '0') END
                ) STORED,
    created_at  timestamptz NOT NULL DEFAULT now(),
    FOREIGN KEY (product_id, uom_code) REFERENCES inventory.product_uoms (product_id, uom_code)
        DEFERRABLE INITIALLY DEFERRED
);
CREATE UNIQUE INDEX product_barcodes_code_idx ON inventory.product_barcodes (code);
CREATE UNIQUE INDEX product_barcodes_gtin14_idx ON inventory.product_barcodes (gtin14)
    WHERE gtin14 IS NOT NULL;
-- A scanner in the wrong case (caps lock) still finds a code.
CREATE INDEX product_barcodes_upper_idx ON inventory.product_barcodes (upper(code));
CREATE INDEX product_barcodes_product_idx ON inventory.product_barcodes (product_id, position);

-- Preflight: the old column was unique only as written, so two products could hold one GTIN in
-- two lengths (5412345678908 and 05412345678908), and it allowed control characters. Neither can
-- be moved without dropping one assignment, so the migration stops and names every product
-- concerned; fix them (or remove one of the codes) and run it again.
DO $$
DECLARE
    clash text;
    bad   text;
BEGIN
    SELECT string_agg(format('%s (%s)', g.codes, g.products), '; ') INTO clash
    FROM (
        SELECT string_agg(btrim(p.barcode), ' = ' ORDER BY p.code) AS codes,
               string_agg(p.code, ', ' ORDER BY p.code) AS products
        FROM products.products p
        WHERE p.barcode IS NOT NULL AND btrim(p.barcode) ~ '^([0-9]{8}|[0-9]{12,14})$'
        GROUP BY lpad(btrim(p.barcode), 14, '0')
        HAVING count(*) > 1
    ) g;
    SELECT string_agg(p.code, ', ' ORDER BY p.code) INTO bad
    FROM products.products p
    WHERE p.barcode IS NOT NULL AND btrim(p.barcode) ~ '[[:cntrl:]]';
    IF clash IS NOT NULL OR bad IS NOT NULL THEN
        RAISE EXCEPTION 'product barcodes cannot be moved to inventory.product_barcodes'
            USING DETAIL = concat_ws(E'\n',
                CASE WHEN clash IS NOT NULL THEN 'one GTIN on several products: ' || clash END,
                CASE WHEN bad IS NOT NULL THEN 'barcodes with control characters: ' || bad END),
                  HINT = 'Change or clear products.barcode of these products, then run the migrations again.';
    END IF;
END $$;

INSERT INTO inventory.product_barcodes (id, product_id, code, position)
SELECT gen_random_uuid(), id, btrim(barcode), 0
FROM products.products
WHERE barcode IS NOT NULL;

DROP INDEX products.products_barcode_idx;
ALTER TABLE products.products DROP COLUMN barcode;

-- Products are found by their code when scanned (a label with the product code).
CREATE INDEX IF NOT EXISTS products_upper_code_idx ON products.products (upper(code));

-- ---------------------------------------------------------------------------------------------
-- Location codes. Every location of a warehouse has a code to scan, unique in the company. It
-- defaults to `<warehouse code>-<location code>` (with a number added if that is taken).
-- ---------------------------------------------------------------------------------------------
ALTER TABLE inventory.locations
    ADD COLUMN barcode text
        CHECK (barcode IS NULL OR (barcode <> '' AND barcode = btrim(barcode) AND barcode !~ '[[:cntrl:]]'));
CREATE UNIQUE INDEX locations_barcode_idx ON inventory.locations (company_id, upper(barcode))
    WHERE barcode IS NOT NULL;

CREATE FUNCTION inventory.location_default_barcode() RETURNS trigger
LANGUAGE plpgsql AS $$
DECLARE
    base      text;
    candidate text;
    n         integer := 1;
BEGIN
    IF NEW.barcode IS NOT NULL OR NEW.warehouse_id IS NULL THEN
        RETURN NEW;
    END IF;
    SELECT btrim(w.code) || '-' || btrim(NEW.code) INTO base
    FROM inventory.warehouses w WHERE w.id = NEW.warehouse_id;
    -- A label prints the code as Code 128, which holds printable ASCII only: anything else
    -- (control characters, accented letters) becomes '-'.
    base := regexp_replace(base, '[^ -~]', '-', 'g');
    candidate := base;
    WHILE EXISTS (SELECT 1 FROM inventory.locations l
                  WHERE l.company_id = NEW.company_id AND upper(l.barcode) = upper(candidate)
                    AND l.id <> NEW.id) LOOP
        n := n + 1;
        candidate := base || '-' || n;
    END LOOP;
    NEW.barcode := candidate;
    RETURN NEW;
END $$;

CREATE TRIGGER locations_default_barcode
    BEFORE INSERT OR UPDATE OF barcode ON inventory.locations
    FOR EACH ROW EXECUTE FUNCTION inventory.location_default_barcode();

-- Existing locations: the trigger fills in the default.
UPDATE inventory.locations SET barcode = NULL WHERE warehouse_id IS NOT NULL;

ALTER TABLE inventory.locations
    ADD CONSTRAINT locations_barcode_required CHECK (warehouse_id IS NULL OR barcode IS NOT NULL);

-- Scanned lot and serial numbers, delivery notes and receipts are found case-insensitively.
CREATE INDEX lots_upper_number_idx ON inventory.lots (company_id, upper(lot_number));
CREATE INDEX serial_units_upper_number_idx ON engineering.serial_units (company_id, upper(serial_number));
