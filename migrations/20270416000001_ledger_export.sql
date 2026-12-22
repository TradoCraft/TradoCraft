-- Export of posted journal entries (ADR 0129, phase L2): each export keeps its file, and each
-- entry is exported once, so the next export takes only what was posted since.
CREATE TABLE accounting.exports (
    id           uuid PRIMARY KEY,
    company_id   uuid NOT NULL REFERENCES core.companies(id),
    -- 1, 2, 3, ... per company.
    number       integer NOT NULL CHECK (number >= 1),
    format       text NOT NULL CHECK (format IN ('csv', 'xml')),
    -- The filters it was made with: entry dates and journals (none: every journal).
    date_from    date,
    date_to      date,
    journal_ids  uuid[] NOT NULL DEFAULT '{}',
    entries      integer NOT NULL CHECK (entries >= 1),
    lines        integer NOT NULL CHECK (lines >= 1),
    -- The sum of the debits, in the company currency.
    total        numeric(18,2) NOT NULL,
    content      text NOT NULL,
    created_by   uuid NOT NULL REFERENCES core.users(id),
    created_at   timestamptz NOT NULL DEFAULT now(),
    UNIQUE (company_id, number),
    UNIQUE (company_id, id),
    CHECK (date_from IS NULL OR date_to IS NULL OR date_from <= date_to)
);

CREATE TABLE accounting.exported_entries (
    entry_id    uuid PRIMARY KEY,
    company_id  uuid NOT NULL REFERENCES core.companies(id),
    export_id   uuid NOT NULL,
    FOREIGN KEY (company_id, entry_id) REFERENCES accounting.journal_entries (company_id, id),
    FOREIGN KEY (company_id, export_id) REFERENCES accounting.exports (company_id, id)
);
CREATE INDEX exported_entries_export_idx ON accounting.exported_entries (export_id);

-- An export is a record of what was sent: it does not change.
CREATE FUNCTION accounting.guard_export() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    RAISE EXCEPTION 'an accounting export cannot be changed or deleted';
END;
$$;
CREATE TRIGGER exports_immutable BEFORE UPDATE OR DELETE ON accounting.exports
    FOR EACH ROW EXECUTE FUNCTION accounting.guard_export();
CREATE TRIGGER exported_entries_immutable BEFORE UPDATE OR DELETE ON accounting.exported_entries
    FOR EACH ROW EXECUTE FUNCTION accounting.guard_export();
