-- The delivery country a shipping quote was priced for (QA 2026-12-12, ADR 0026). Saving a draft
-- whose delivery country no longer matches reopens the request instead of keeping freight priced
-- for another destination. Existing quoted requests take their quotation's current country.
ALTER TABLE sales.shipping_requests ADD COLUMN quoted_country_code char(2);

UPDATE sales.shipping_requests r SET quoted_country_code = q.delivery_country_code
FROM sales.quotations q
WHERE q.id = r.quotation_id AND r.status = 'quoted';
