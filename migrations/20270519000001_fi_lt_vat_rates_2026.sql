-- Finland lowered its 14 % rate to 13.5 % and Lithuania replaced its 9 % rate by 12 % on 2026-01-01.
-- A rule that an administrator already changed is left alone, and so is a note of their own.
WITH closed AS (
    UPDATE core.country_vat_rates
    SET end_date = DATE '2025-12-31',
        notes = CASE notes WHEN 'Intermediate rate' THEN 'Historical intermediate rate' ELSE notes END,
        updated_at = now()
    WHERE (country_code, category, rate) IN (('FI', 'intermediate', 14.00), ('LT', 'intermediate', 9.00))
      AND start_date = DATE '2000-01-01'
      AND end_date IS NULL
    RETURNING country_code, category
)
INSERT INTO core.country_vat_rates (country_code, category, rate, start_date, notes)
SELECT country_code, category, CASE country_code WHEN 'FI' THEN 13.50 ELSE 12.00 END,
       DATE '2026-01-01', 'Intermediate rate'
FROM closed;
