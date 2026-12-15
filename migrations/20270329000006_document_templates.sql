-- A company's own document templates (ADR 0116): the Typst source that replaces the shipped
-- file of the same name for this company. No row: the file in TEMPLATE_DIR is used.
CREATE TABLE core.document_templates (
    id         uuid PRIMARY KEY,
    company_id uuid NOT NULL REFERENCES core.companies(id) ON DELETE CASCADE,
    -- the name of a shipped template, without `.typ`
    name       text NOT NULL CHECK (name ~ '^[a-z][a-z0-9_]*$'),
    source     text NOT NULL CHECK (btrim(source) <> ''),
    updated_by uuid REFERENCES core.users(id) ON DELETE SET NULL,
    updated_at timestamptz NOT NULL DEFAULT now(),
    UNIQUE (company_id, name)
);
