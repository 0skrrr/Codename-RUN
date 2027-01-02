CREATE TABLE players (
    id uuid PRIMARY KEY,
    token_hash bytea NOT NULL UNIQUE CHECK (octet_length(token_hash) = 32),
    created_at timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE runs (
    player_id uuid NOT NULL REFERENCES players (id) ON DELETE CASCADE,
    run_id uuid NOT NULL,
    platform text NOT NULL,
    app_version text NOT NULL,
    started_at_ms bigint NOT NULL,
    finished_at_ms bigint NOT NULL CHECK (finished_at_ms >= started_at_ms),
    point_count integer NOT NULL CHECK (point_count >= 0),
    original_recording bytea NOT NULL,
    uploaded_at timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (player_id, run_id)
);

CREATE INDEX runs_newest_first ON runs (player_id, started_at_ms DESC, run_id DESC);

CREATE TABLE deleted_runs (
    player_id uuid NOT NULL REFERENCES players (id) ON DELETE CASCADE,
    run_id uuid NOT NULL,
    deleted_at timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (player_id, run_id)
);
