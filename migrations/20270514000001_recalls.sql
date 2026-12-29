-- Calling goods back (ADR 0162): a recall of a lot or serial unit, and the customers to reach.
CREATE TABLE inventory.recalls (
    id             uuid PRIMARY KEY,
    company_id     uuid NOT NULL REFERENCES core.companies(id),
    number         text NOT NULL,
    lot_id         uuid REFERENCES inventory.lots(id),
    serial_unit_id uuid REFERENCES engineering.serial_units(id),
    reason         text NOT NULL CHECK (btrim(reason) <> ''),
    status         text NOT NULL DEFAULT 'open' CHECK (status IN ('open', 'closed')),
    created_by     uuid NOT NULL REFERENCES core.users(id),
    created_at     timestamptz NOT NULL DEFAULT now(),
    closed_by      uuid REFERENCES core.users(id),
    closed_at      timestamptz,
    UNIQUE (company_id, number),
    CHECK ((lot_id IS NULL) <> (serial_unit_id IS NULL)),
    CHECK ((status = 'closed') = (closed_at IS NOT NULL)),
    CHECK ((closed_at IS NULL) = (closed_by IS NULL))
);
CREATE INDEX recalls_list_idx ON inventory.recalls (company_id, status, created_at DESC);
-- One open recall per lot or unit.
CREATE UNIQUE INDEX recalls_open_lot_idx ON inventory.recalls (lot_id) WHERE status = 'open' AND lot_id IS NOT NULL;
CREATE UNIQUE INDEX recalls_open_serial_idx ON inventory.recalls (serial_unit_id)
    WHERE status = 'open' AND serial_unit_id IS NOT NULL;

-- Nobody leaves this list: a customer who needs nothing is marked as handled, with a note.
CREATE TABLE inventory.recall_customers (
    recall_id   uuid NOT NULL REFERENCES inventory.recalls(id),
    customer_id uuid NOT NULL REFERENCES crm.customers(id),
    company_id  uuid NOT NULL REFERENCES core.companies(id),
    -- found by the trace; otherwise added by hand
    from_trace  boolean NOT NULL,
    -- what the customer received, as the trace last found it
    goods       jsonb NOT NULL DEFAULT '[]',
    note        text NOT NULL DEFAULT '',
    handled_by  uuid REFERENCES core.users(id),
    handled_at  timestamptz,
    PRIMARY KEY (recall_id, customer_id),
    CHECK ((handled_at IS NULL) = (handled_by IS NULL))
);

-- The mail merge (ADR 0098) also writes to the customers of a recall. That mail needs no PDF.
ALTER TABLE crm.mail_merge_drafts
    ALTER COLUMN document_id DROP NOT NULL,
    ALTER COLUMN revision DROP NOT NULL,
    ADD COLUMN recall_id uuid REFERENCES inventory.recalls(id),
    ADD CHECK ((document_id IS NULL) = (revision IS NULL)),
    ADD CHECK (document_id IS NOT NULL OR recall_id IS NOT NULL),
    DROP CONSTRAINT mail_merge_drafts_pkey,
    ADD CONSTRAINT mail_merge_drafts_one UNIQUE NULLS NOT DISTINCT (company_id, user_id, recall_id);
ALTER TABLE crm.mailings
    ALTER COLUMN document_id DROP NOT NULL,
    ALTER COLUMN revision DROP NOT NULL,
    ADD COLUMN recall_id uuid REFERENCES inventory.recalls(id),
    ADD CHECK ((document_id IS NULL) = (revision IS NULL)),
    ADD CHECK (document_id IS NOT NULL OR recall_id IS NOT NULL);
CREATE INDEX mailings_recall_idx ON crm.mailings (recall_id) WHERE recall_id IS NOT NULL;
