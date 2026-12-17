-- Integrator-defined custom fields (ADR 0118): extra fields an administrator defines per company
-- for customers, contacts, suppliers and products, so that the columns a company brings from its
-- previous system do not become fields of the core model.

-- What a company defines. Customers, contacts and products are shared between the companies, so
-- the definitions belong to the company and the values (below) are kept apart from the records.
CREATE TABLE core.custom_field_definitions (
    id         uuid PRIMARY KEY,
    company_id uuid NOT NULL REFERENCES core.companies(id),
    entity     text NOT NULL CHECK (entity IN ('customer', 'contact', 'supplier', 'product')),
    -- snake_case: the name in the API, in the `cf_<key>` column of an import and in an export
    key        text NOT NULL CHECK (key ~ '^[a-z][a-z0-9_]*$' AND char_length(key) <= 64),
    -- what a person sees, by ISO 639-1 language code: {"en": "Service region", "nl": "Servicezone"}
    labels     jsonb NOT NULL CHECK (jsonb_typeof(labels) = 'object' AND labels <> '{}'::jsonb),
    kind       text NOT NULL CHECK (kind IN ('text', 'number', 'boolean', 'date', 'choice')),
    -- the options of a choice: [{"value": "north", "labels": {"en": "North"}}]; empty otherwise
    options    jsonb NOT NULL DEFAULT '[]'::jsonb CHECK (jsonb_typeof(options) = 'array'),
    sort_order integer NOT NULL DEFAULT 0,
    -- a retired definition keeps its stored values readable but accepts no new ones
    active     boolean NOT NULL DEFAULT true,
    created_by uuid REFERENCES core.users(id),
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    UNIQUE (company_id, entity, key)
);
CREATE INDEX custom_field_definitions_entity_idx
    ON core.custom_field_definitions (company_id, entity, sort_order, key);

-- The values of one record for one company: an object `{key: value}`. Not a foreign key to the
-- record (the entities live in their own schemas, as with the external references); the records are
-- deactivated, never deleted.
CREATE TABLE core.custom_field_values (
    company_id uuid NOT NULL REFERENCES core.companies(id),
    entity     text NOT NULL CHECK (entity IN ('customer', 'contact', 'supplier', 'product')),
    record_id  uuid NOT NULL,
    "values"   jsonb NOT NULL DEFAULT '{}'::jsonb CHECK (jsonb_typeof("values") = 'object'),
    -- concurrent-edit protection (ADR 0073)
    version    bigint NOT NULL DEFAULT 1,
    updated_by uuid REFERENCES core.users(id),
    updated_at timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (company_id, entity, record_id)
);

CREATE TRIGGER custom_field_values_bump_version BEFORE UPDATE ON core.custom_field_values
    FOR EACH ROW EXECUTE FUNCTION core.bump_row_version();
