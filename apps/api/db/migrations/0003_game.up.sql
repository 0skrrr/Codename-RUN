CREATE TABLE game_state (
    only_row boolean PRIMARY KEY DEFAULT true CHECK (only_row),
    version bigint NOT NULL DEFAULT 1
);

INSERT INTO game_state DEFAULT VALUES;

CREATE TABLE run_starts (
    code uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    player_id uuid NOT NULL REFERENCES players (id) ON DELETE CASCADE,
    issued_at timestamptz NOT NULL DEFAULT now(),
    used_at timestamptz,
    used_by_run uuid
);

CREATE TABLE run_results (
    player_id uuid NOT NULL,
    run_id uuid NOT NULL,
    upload_number bigint GENERATED ALWAYS AS IDENTITY UNIQUE,
    status text NOT NULL DEFAULT 'processing',
    reason text,
    activity text NOT NULL DEFAULT 'run',
    kind text NOT NULL DEFAULT 'territory',
    is_approved boolean NOT NULL DEFAULT false,
    failed_attempts integer NOT NULL DEFAULT 0,
    distance_meters double precision NOT NULL DEFAULT 0,
    counted_distance_meters double precision NOT NULL DEFAULT 0,
    average_kmh double precision NOT NULL DEFAULT 0,
    claimed_hexes integer NOT NULL DEFAULT 0,
    loop_hexes integer NOT NULL DEFAULT 0,
    taken_hexes integer NOT NULL DEFAULT 0,
    strengthened_hexes integer NOT NULL DEFAULT 0,
    weakened_hexes integer NOT NULL DEFAULT 0,
    started_hexes integer NOT NULL DEFAULT 0,
    visited_points integer NOT NULL DEFAULT 0,
    strengthened_route_hexes integer NOT NULL DEFAULT 0,
    trade_route_id uuid,
    suspicion_points bigint NOT NULL DEFAULT 0,
    signals jsonb NOT NULL DEFAULT '[]',
    rules jsonb,
    start_position point,
    end_position point,
    path_latitudes double precision[] NOT NULL DEFAULT '{}',
    path_longitudes double precision[] NOT NULL DEFAULT '{}',
    scored_at timestamptz,
    PRIMARY KEY (player_id, run_id),
    FOREIGN KEY (player_id, run_id) REFERENCES runs (player_id, run_id) ON DELETE CASCADE
);

INSERT INTO run_results (player_id, run_id)
SELECT player_id, run_id FROM runs ORDER BY uploaded_at;

CREATE INDEX run_results_by_status ON run_results (status, upload_number);
CREATE INDEX run_results_by_start ON run_results USING gist (start_position);

CREATE TABLE accepted_runs (
    player_id uuid NOT NULL REFERENCES players (id) ON DELETE CASCADE,
    run_id uuid NOT NULL,
    fingerprint bytea NOT NULL,
    started_at_ms bigint NOT NULL,
    finished_at_ms bigint NOT NULL,
    PRIMARY KEY (player_id, run_id)
);

CREATE INDEX accepted_runs_by_fingerprint ON accepted_runs (fingerprint);

CREATE TABLE hexes (
    hex bigint PRIMARY KEY,
    owner_id uuid NOT NULL REFERENCES players (id) ON DELETE CASCADE,
    strength_percent integer NOT NULL CHECK (strength_percent > 0),
    fades_at timestamptz NOT NULL,
    center point NOT NULL,
    parent_9 bigint NOT NULL,
    parent_7 bigint NOT NULL,
    change_id bigint
);

CREATE INDEX hexes_by_owner ON hexes (owner_id);
CREATE INDEX hexes_by_center ON hexes USING gist (center);
CREATE INDEX hexes_by_fading ON hexes (fades_at);
CREATE INDEX hexes_by_parent_9 ON hexes (parent_9);
CREATE INDEX hexes_by_parent_7 ON hexes (parent_7);

CREATE TABLE hex_visits (
    hex bigint NOT NULL,
    player_id uuid NOT NULL REFERENCES players (id) ON DELETE CASCADE,
    progress_percent integer NOT NULL DEFAULT 0,
    visited_at timestamptz NOT NULL,
    PRIMARY KEY (hex, player_id)
);

CREATE INDEX hex_visits_by_player ON hex_visits (player_id);

CREATE TABLE hex_changes (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    player_id uuid NOT NULL,
    run_id uuid NOT NULL,
    hex bigint NOT NULL,
    previous_owner_id uuid REFERENCES players (id) ON DELETE SET NULL,
    previous_strength_percent integer,
    FOREIGN KEY (player_id, run_id) REFERENCES run_results (player_id, run_id) ON DELETE CASCADE
);

CREATE INDEX hex_changes_by_run ON hex_changes (player_id, run_id);
CREATE INDEX hex_changes_by_previous_owner ON hex_changes (previous_owner_id);

CREATE TABLE strategic_points (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    name text NOT NULL,
    position point NOT NULL,
    owner_id uuid REFERENCES players (id) ON DELETE SET NULL,
    strength_percent integer NOT NULL DEFAULT 0
);

CREATE INDEX strategic_points_by_position ON strategic_points USING gist (position);
CREATE INDEX strategic_points_by_owner ON strategic_points (owner_id);

CREATE TABLE point_visits (
    point_id uuid NOT NULL REFERENCES strategic_points (id) ON DELETE CASCADE,
    player_id uuid NOT NULL REFERENCES players (id) ON DELETE CASCADE,
    progress_percent integer NOT NULL DEFAULT 0,
    visited_at timestamptz NOT NULL,
    PRIMARY KEY (point_id, player_id)
);

CREATE INDEX point_visits_by_player ON point_visits (player_id);

CREATE TABLE bases (
    player_id uuid PRIMARY KEY REFERENCES players (id) ON DELETE CASCADE,
    hex bigint NOT NULL UNIQUE,
    position point NOT NULL,
    placed_at timestamptz NOT NULL DEFAULT now()
);

CREATE INDEX bases_by_position ON bases USING gist (position);

CREATE TABLE trade_hexes (
    hex bigint PRIMARY KEY,
    capacity bigint NOT NULL CHECK (capacity > 0),
    fades_at timestamptz NOT NULL
);

CREATE TABLE trade_runners (
    hex bigint NOT NULL,
    player_id uuid NOT NULL REFERENCES players (id) ON DELETE CASCADE,
    runs bigint NOT NULL,
    visited_at timestamptz NOT NULL,
    PRIMARY KEY (hex, player_id)
);

CREATE INDEX trade_runners_by_player ON trade_runners (player_id);

CREATE TABLE trade_routes (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    player_id uuid NOT NULL REFERENCES players (id) ON DELETE CASCADE,
    destination_player_id uuid REFERENCES players (id) ON DELETE CASCADE,
    destination_point_id uuid REFERENCES strategic_points (id) ON DELETE CASCADE,
    hexes bigint[] NOT NULL,
    length_meters double precision NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now(),
    CHECK (num_nulls(destination_player_id, destination_point_id) = 1)
);

CREATE INDEX trade_routes_by_player ON trade_routes (player_id);
CREATE INDEX trade_routes_by_destination_player ON trade_routes (destination_player_id);
CREATE INDEX trade_routes_by_destination_point ON trade_routes (destination_point_id);

CREATE TABLE shipments (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    route_id uuid NOT NULL REFERENCES trade_routes (id) ON DELETE CASCADE,
    amount bigint NOT NULL CHECK (amount > 0),
    departed_at timestamptz NOT NULL DEFAULT now(),
    arrives_at timestamptz NOT NULL,
    delivered_at timestamptz
);

CREATE INDEX shipments_by_route ON shipments (route_id, departed_at);
CREATE INDEX shipments_on_the_way ON shipments (arrives_at) WHERE delivered_at IS NULL;

CREATE FUNCTION meters_between(place point, other point) RETURNS double precision
LANGUAGE sql IMMUTABLE PARALLEL SAFE
RETURN 111200 * sqrt(
    power(place[1] - other[1], 2)
    + power((place[0] - other[0]) * cos(radians((place[1] + other[1]) / 2)), 2)
);
