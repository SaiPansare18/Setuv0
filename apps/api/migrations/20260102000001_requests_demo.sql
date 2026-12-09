-- Requests created by organizers. The initiator is always an organizer.
CREATE TYPE request_status AS ENUM (
    'submitted', 'changes_requested', 'revised', 'accepted', 'rejected', 'confirmed'
);

CREATE TABLE sponsorship_requests (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    event_id uuid NOT NULL,
    package_id uuid NOT NULL,
    sponsor_id uuid NOT NULL,
    organizer_id uuid NOT NULL,
    message text NOT NULL CHECK (char_length(message) BETWEEN 20 AND 4000),
    status request_status NOT NULL DEFAULT 'submitted',
    expires_at timestamptz NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now()
);

-- Append-only history. Rows are never updated or deleted.
CREATE TABLE request_history (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    request_id uuid NOT NULL REFERENCES sponsorship_requests(id) ON DELETE RESTRICT,
    actor text NOT NULL CHECK (actor IN ('organizer', 'sponsor', 'system')),
    event text NOT NULL,
    note text,
    created_at timestamptz NOT NULL DEFAULT now()
);

CREATE INDEX request_history_request_idx ON request_history (request_id, created_at);
