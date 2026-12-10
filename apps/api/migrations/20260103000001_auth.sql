-- Accounts. Role is chosen at registration and cannot be set by the client afterwards.
CREATE TYPE user_role AS ENUM ('organizer', 'sponsor', 'admin');
CREATE TYPE account_status AS ENUM ('active', 'suspended', 'erased');

CREATE TABLE users (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    email text NOT NULL UNIQUE CHECK (email = lower(email) AND char_length(email) <= 254),
    password_hash text NOT NULL,
    role user_role NOT NULL,
    status account_status NOT NULL DEFAULT 'active',
    age_confirmed_at timestamptz NOT NULL,
    terms_accepted_at timestamptz NOT NULL,
    erased_at timestamptz,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now()
);

-- Server-side sessions. Only the hash of the token is stored. Used from step 5A-2.
CREATE TABLE sessions (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    token_hash text NOT NULL UNIQUE,
    expires_at timestamptz NOT NULL,
    revoked_at timestamptz,
    created_at timestamptz NOT NULL DEFAULT now()
);

CREATE INDEX sessions_user_idx ON sessions (user_id);
CREATE INDEX sessions_expires_idx ON sessions (expires_at);
