-- A supplier's country decides whether purchase-order lines get domestic VAT or 0 %, so it must be
-- a two-letter code: the API and the import already require that, and the table now does too
-- (QA 2026-12-12, "Invalid supplier countries skew tax"). Codes written in lower case or with
-- spaces are normalised first; anything that is still not two letters stops the migration so it
-- can be corrected by hand instead of being guessed.
UPDATE purchasing.suppliers
SET country = upper(btrim(country))
WHERE country <> upper(btrim(country)) AND upper(btrim(country)) ~ '^[A-Z]{2}$';

ALTER TABLE purchasing.suppliers
    ADD CONSTRAINT suppliers_country_check CHECK (country ~ '^[A-Z]{2}$');
