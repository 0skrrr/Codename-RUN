CREATE TABLE admins (
    id uuid PRIMARY KEY,
    name text NOT NULL UNIQUE,
    role text NOT NULL CHECK (role IN ('owner', 'admin')),
    password_hash text,
    code_secret bytea,
    last_code_step bigint,
    created_at timestamptz NOT NULL DEFAULT now(),
    CHECK ((password_hash IS NULL) = (code_secret IS NULL))
);

CREATE TABLE admin_invites (
    admin_id uuid PRIMARY KEY REFERENCES admins (id) ON DELETE CASCADE,
    token_hash bytea NOT NULL UNIQUE,
    code_secret bytea NOT NULL,
    expires_at timestamptz NOT NULL
);

CREATE TABLE admin_sessions (
    token_hash bytea PRIMARY KEY,
    admin_id uuid NOT NULL REFERENCES admins (id) ON DELETE CASCADE,
    last_used_at timestamptz NOT NULL DEFAULT now(),
    expires_at timestamptz NOT NULL
);

CREATE INDEX admin_sessions_by_admin ON admin_sessions (admin_id);

CREATE TABLE admin_sign_in_attempts (
    admin_id uuid NOT NULL REFERENCES admins (id) ON DELETE CASCADE,
    attempted_at timestamptz NOT NULL DEFAULT now()
);

CREATE INDEX admin_sign_in_attempts_newest_first ON admin_sign_in_attempts (admin_id, attempted_at DESC);

CREATE TABLE admin_log (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    happened_at timestamptz NOT NULL DEFAULT now(),
    admin_name text NOT NULL,
    action text NOT NULL,
    target text NOT NULL,
    note text NOT NULL
);

CREATE TABLE settings_revisions (
    revision bigint PRIMARY KEY CHECK (revision > 0),
    document jsonb NOT NULL,
    admin_name text NOT NULL,
    note text NOT NULL,
    restored_revision bigint REFERENCES settings_revisions (revision),
    published_at timestamptz NOT NULL DEFAULT now()
);
