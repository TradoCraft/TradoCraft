-- Rooms and resources (ADR 0137): things that can be booked with a meeting, such as a meeting
-- room, a car or a projector. A resource is booked by at most one meeting at a time; its
-- bookings count as busy in the free/busy answer and in suggested free times.

CREATE TABLE calendar.resources (
    id          uuid PRIMARY KEY,
    company_id  uuid NOT NULL REFERENCES core.companies(id),
    name        text NOT NULL CHECK (btrim(name) <> '' AND char_length(name) <= 100),
    kind        text NOT NULL DEFAULT 'room' CHECK (kind IN ('room', 'vehicle', 'equipment')),
    -- how many people a room seats; informative only
    capacity    integer CHECK (capacity IS NULL OR capacity BETWEEN 1 AND 10000),
    description text NOT NULL DEFAULT '' CHECK (char_length(description) <= 1000),
    -- an inactive resource keeps its bookings but cannot be booked again
    active      boolean NOT NULL DEFAULT true,
    created_at  timestamptz NOT NULL DEFAULT now(),
    updated_at  timestamptz NOT NULL DEFAULT now()
);
-- Two active resources of a company do not share a name.
CREATE UNIQUE INDEX calendar_resources_name_idx
    ON calendar.resources (company_id, lower(btrim(name))) WHERE active;

-- The resources a meeting books, for all its occurrences.
CREATE TABLE calendar.event_resources (
    event_id    uuid NOT NULL REFERENCES calendar.events(id) ON DELETE CASCADE,
    resource_id uuid NOT NULL REFERENCES calendar.resources(id),
    company_id  uuid NOT NULL REFERENCES core.companies(id),
    PRIMARY KEY (event_id, resource_id)
);
CREATE INDEX calendar_event_resources_resource_idx
    ON calendar.event_resources (company_id, resource_id);
