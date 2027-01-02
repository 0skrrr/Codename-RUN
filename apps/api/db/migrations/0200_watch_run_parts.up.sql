CREATE TABLE watch_run_parts (
    player_id uuid NOT NULL REFERENCES players (id) ON DELETE CASCADE,
    run_id uuid NOT NULL,
    part_index smallint NOT NULL CHECK (part_index >= 0),
    track bytea NOT NULL,
    received_at timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (player_id, run_id, part_index)
);
