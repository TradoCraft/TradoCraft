-- Integrator packs (ADR 0112): which pack was loaded into a company last, in which version, by
-- whom, and what the load changed. One row per pack code; every load is also in the audit trail.
CREATE TABLE core.loaded_packs (
    id         uuid PRIMARY KEY,
    company_id uuid NOT NULL REFERENCES core.companies(id),
    code       text NOT NULL CHECK (btrim(code) <> ''),
    name       text NOT NULL CHECK (btrim(name) <> ''),
    version    text NOT NULL CHECK (btrim(version) <> ''),
    -- how many items the last load created, updated and left unchanged
    created    integer NOT NULL DEFAULT 0,
    updated    integer NOT NULL DEFAULT 0,
    unchanged  integer NOT NULL DEFAULT 0,
    loaded_by  uuid REFERENCES core.users(id),
    loaded_at  timestamptz NOT NULL DEFAULT now(),
    UNIQUE (company_id, code)
);
