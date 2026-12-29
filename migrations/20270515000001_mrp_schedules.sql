-- Automatic planning runs (ADR 0108): when the worker plans the requirements of a company.
CREATE TABLE mrp.schedules (
    company_id    uuid PRIMARY KEY REFERENCES core.companies(id) ON DELETE CASCADE,
    active        boolean NOT NULL,
    -- 1 = Monday to 7 = Sunday
    weekdays      smallint[] NOT NULL
                  CHECK (cardinality(weekdays) BETWEEN 1 AND 7 AND weekdays <@ ARRAY[1,2,3,4,5,6,7]::smallint[]),
    -- on the clock of the company (`core.companies.time_zone`)
    times         time[] NOT NULL CHECK (cardinality(times) BETWEEN 1 AND 24),
    horizon_days  integer NOT NULL CHECK (horizon_days BETWEEN 1 AND 730),
    -- when the worker runs next; none while it is switched off
    next_run_at   timestamptz,
    -- a worker is at it; a mark that is left behind when the worker stops loses its effect after a while
    started_at    timestamptz,
    last_run_at   timestamptz,
    -- why the last automatic run failed; none when it went well
    last_error    text,
    updated_at    timestamptz NOT NULL DEFAULT now(),
    updated_by    uuid NOT NULL REFERENCES core.users(id),
    CHECK (active = (next_run_at IS NOT NULL))
);
CREATE INDEX mrp_schedules_due_idx ON mrp.schedules (next_run_at) WHERE active;
