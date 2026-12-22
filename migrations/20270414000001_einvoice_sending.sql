-- Sending electronic invoices through a Peppol access point (ADR 0134). Nothing is sent before a
-- company has an active connection.

-- The company's account at the provider. No secret is stored here: `secret_ref` names the worker
-- variables MAILBOX_SECRET_<ref> (`<key>:<secret>`) and MAILBOX_BIND_<ref>.
CREATE TABLE finance.einvoice_connections (
    company_id           uuid PRIMARY KEY REFERENCES core.companies(id),
    provider             text NOT NULL DEFAULT 'recommand' CHECK (provider IN ('recommand')),
    -- The provider's own id of the company; part of a web address.
    provider_company_id  text NOT NULL CHECK (provider_company_id ~ '^[A-Za-z0-9_-]{1,100}$'),
    secret_ref           text NOT NULL CHECK (secret_ref ~ '^[A-Z][A-Z0-9_]{0,39}$'),
    -- A test account of the provider. Used outside a live environment only, and nothing else is.
    test_account         boolean NOT NULL DEFAULT false,
    active               boolean NOT NULL DEFAULT false,
    -- Queues an invoice as soon as it is posted.
    auto_send            boolean NOT NULL DEFAULT false,
    -- Invoices posted before this are not reported as not sent.
    active_since         timestamptz,
    -- The worker's last check of the account; cleared by every change.
    checked_at           timestamptz,
    last_ok_at           timestamptz,
    last_error           text,
    updated_by_user_id   uuid REFERENCES core.users(id),
    updated_at           timestamptz NOT NULL DEFAULT now()
);

-- One row per time an invoice is handed over. Its id is the provider's idempotency key, and every
-- attempt sends the bytes of `einvoice_id`.
CREATE TABLE finance.einvoice_transmissions (
    id                    uuid PRIMARY KEY,
    company_id            uuid NOT NULL REFERENCES core.companies(id),
    document_id           uuid NOT NULL REFERENCES finance.customer_documents(id),
    einvoice_id           uuid NOT NULL REFERENCES finance.einvoices(id),
    status                text NOT NULL DEFAULT 'queued' CHECK (status IN
                              ('queued', 'sending', 'accepted', 'delivered', 'rejected', 'failed', 'unknown')),
    provider              text NOT NULL,
    provider_document_id  text,
    attempts              integer NOT NULL DEFAULT 0,
    first_attempt_at      timestamptz,
    -- When the worker takes it up again; null waits for a person or is finished.
    next_try_at           timestamptz DEFAULT now(),
    -- A worker has it in hand until then. Passed while `sending`: that worker died.
    busy_until            timestamptz,
    error_code            text,
    last_error            text,
    -- When the administrators were mailed about it.
    notified_at           timestamptz,
    requested_by          uuid NOT NULL REFERENCES core.users(id),
    created_at            timestamptz NOT NULL DEFAULT now(),
    updated_at            timestamptz NOT NULL DEFAULT now()
);
-- An invoice is on its way at most once.
CREATE UNIQUE INDEX einvoice_transmissions_one_idx ON finance.einvoice_transmissions (document_id)
    WHERE status NOT IN ('failed', 'rejected');
CREATE INDEX einvoice_transmissions_document_idx
    ON finance.einvoice_transmissions (document_id, created_at DESC, id DESC);
CREATE INDEX einvoice_transmissions_due_idx ON finance.einvoice_transmissions (company_id, next_try_at)
    WHERE status IN ('queued', 'sending', 'accepted', 'unknown');

-- What happened to a transmission. Rows are only added.
CREATE TABLE finance.einvoice_events (
    id               uuid PRIMARY KEY,
    company_id       uuid NOT NULL REFERENCES core.companies(id),
    transmission_id  uuid NOT NULL REFERENCES finance.einvoice_transmissions(id),
    status           text NOT NULL,
    message          text NOT NULL DEFAULT '',
    -- Null: the worker.
    user_id          uuid REFERENCES core.users(id),
    created_at       timestamptz NOT NULL DEFAULT clock_timestamp()
);
CREATE INDEX einvoice_events_transmission_idx ON finance.einvoice_events (transmission_id, created_at, id);

-- How an invoice reached a customer that is not on Peppol.
CREATE TABLE finance.einvoice_other_deliveries (
    document_id   uuid PRIMARY KEY REFERENCES finance.customer_documents(id),
    company_id    uuid NOT NULL REFERENCES core.companies(id),
    method        text NOT NULL CHECK (method IN ('email', 'post', 'portal', 'other')),
    delivered_on  date NOT NULL,
    note          text NOT NULL DEFAULT '' CHECK (char_length(note) <= 500),
    recorded_by   uuid NOT NULL REFERENCES core.users(id),
    recorded_at   timestamptz NOT NULL DEFAULT now()
);
