-- Layouts of the profit and loss account and the balance sheet (ADR 0141, phase L6 of the
-- accounting plan). The generic ones are in the code; a company or a localisation pack adds its own.
CREATE TABLE accounting.report_layouts (
    id          uuid PRIMARY KEY,
    company_id  uuid NOT NULL REFERENCES core.companies(id),
    kind        text NOT NULL CHECK (kind IN ('profit_loss', 'balance_sheet')),
    name        text NOT NULL CHECK (btrim(name) <> ''),
    -- The lines in order; the API checks them (crates/accounting/src/layouts.rs).
    lines       jsonb NOT NULL CHECK (jsonb_typeof(lines) = 'array'),
    -- Used when a report names no layout; without one, the generic layout.
    is_default  boolean NOT NULL DEFAULT false,
    version     bigint NOT NULL DEFAULT 1,
    created_at  timestamptz NOT NULL DEFAULT now(),
    updated_at  timestamptz NOT NULL DEFAULT now(),
    UNIQUE (company_id, id),
    UNIQUE (company_id, kind, name)
);
CREATE UNIQUE INDEX report_layouts_default_idx ON accounting.report_layouts (company_id, kind)
 WHERE is_default;
CREATE TRIGGER report_layouts_bump_version BEFORE UPDATE ON accounting.report_layouts
    FOR EACH ROW EXECUTE FUNCTION core.bump_row_version();

-- The VAT report reads the lines by grid.
CREATE INDEX journal_lines_tax_tags_idx ON accounting.journal_lines USING gin (tax_tags)
 WHERE tax_tags <> '{}';
