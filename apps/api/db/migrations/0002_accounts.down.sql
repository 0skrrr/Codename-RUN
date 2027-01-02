DROP TABLE player_reports;
DROP TABLE holidays;
DROP TABLE watch_links;
DROP TABLE attempts;

ALTER TABLE players
    DROP CONSTRAINT zone_is_complete,
    DROP CONSTRAINT account_is_complete,
    DROP COLUMN delivered_goods,
    DROP COLUMN goods_counted_at,
    DROP COLUMN goods,
    DROP COLUMN zone_radius_meters,
    DROP COLUMN zone_center,
    DROP COLUMN suspended_at,
    DROP COLUMN recovery_hash,
    DROP COLUMN password_hash,
    DROP COLUMN name_key,
    DROP COLUMN name,
    DROP COLUMN number,
    ADD COLUMN token_hash bytea;

UPDATE players
SET token_hash = coalesce(
    (
        SELECT player_tokens.token_hash FROM player_tokens
        WHERE player_tokens.player_id = players.id AND player_tokens.device = 'app'
        ORDER BY player_tokens.last_used_at DESC
        LIMIT 1
    ),
    sha256(convert_to(gen_random_uuid()::text, 'UTF8'))
);

ALTER TABLE players
    ALTER COLUMN token_hash SET NOT NULL,
    ADD CONSTRAINT players_token_hash_key UNIQUE (token_hash),
    ADD CONSTRAINT players_token_hash_check CHECK (octet_length(token_hash) = 32);

DROP TABLE player_tokens;
