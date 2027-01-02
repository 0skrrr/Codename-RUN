CREATE TABLE player_tokens (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    token_hash bytea NOT NULL UNIQUE CHECK (octet_length(token_hash) = 32),
    player_id uuid NOT NULL REFERENCES players (id) ON DELETE CASCADE,
    device text NOT NULL CHECK (device IN ('app', 'watch')),
    created_at timestamptz NOT NULL DEFAULT now(),
    last_used_at timestamptz NOT NULL DEFAULT now()
);

CREATE INDEX player_tokens_of_player ON player_tokens (player_id);

INSERT INTO player_tokens (token_hash, player_id, device, created_at)
SELECT token_hash, id, 'app', created_at FROM players;

ALTER TABLE players
    DROP COLUMN token_hash,
    ADD COLUMN number integer GENERATED ALWAYS AS IDENTITY UNIQUE,
    ADD COLUMN name text,
    ADD COLUMN name_key text UNIQUE,
    ADD COLUMN password_hash text,
    ADD COLUMN recovery_hash bytea,
    ADD COLUMN suspended_at timestamptz,
    ADD COLUMN zone_center point,
    ADD COLUMN zone_radius_meters double precision,
    ADD COLUMN goods double precision NOT NULL DEFAULT 0 CHECK (goods >= 0),
    ADD COLUMN goods_counted_at timestamptz NOT NULL DEFAULT now(),
    ADD COLUMN delivered_goods bigint NOT NULL DEFAULT 0,
    ADD CONSTRAINT account_is_complete
        CHECK (num_nulls(name, name_key, password_hash, recovery_hash) IN (0, 4)),
    ADD CONSTRAINT zone_is_complete CHECK (num_nulls(zone_center, zone_radius_meters) IN (0, 2));

CREATE TABLE attempts (
    subject text NOT NULL,
    attempted_at timestamptz NOT NULL DEFAULT now()
);

CREATE INDEX attempts_of_subject ON attempts (subject, attempted_at);

CREATE TABLE watch_links (
    secret_hash bytea PRIMARY KEY CHECK (octet_length(secret_hash) = 32),
    code text NOT NULL UNIQUE,
    player_id uuid REFERENCES players (id) ON DELETE CASCADE,
    expires_at timestamptz NOT NULL
);

CREATE TABLE holidays (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    player_id uuid NOT NULL REFERENCES players (id) ON DELETE CASCADE,
    starts_at timestamptz NOT NULL DEFAULT now(),
    ends_at timestamptz NOT NULL,
    is_settled boolean NOT NULL DEFAULT false,
    CHECK (ends_at >= starts_at)
);

CREATE INDEX holidays_of_player ON holidays (player_id, ends_at);

CREATE TABLE player_reports (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    player_id uuid NOT NULL REFERENCES players (id) ON DELETE CASCADE,
    reporter_id uuid NOT NULL REFERENCES players (id) ON DELETE CASCADE,
    reason text NOT NULL,
    reported_at timestamptz NOT NULL DEFAULT now(),
    closed_at timestamptz
);

CREATE UNIQUE INDEX one_open_report ON player_reports (player_id, reporter_id, reason)
WHERE closed_at IS NULL;
