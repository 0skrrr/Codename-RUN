use super::owners::Owner;
use crate::shared::api_error::ApiError;
use codename_run_api_contract::{PlayerId, Standing, Standings};
use codename_run_game_rules::ScoreRules;
use sqlx::{FromRow, PgConnection};

const SHOWN_PLAYERS: i64 = 50;

const READ_STANDINGS: &str = "
    WITH held_hexes AS (
        SELECT owner_id, count(*) AS hexes FROM hexes GROUP BY owner_id
    ), held_points AS (
        SELECT owner_id, count(*) AS points FROM strategic_points
        WHERE owner_id IS NOT NULL GROUP BY owner_id
    ), scores AS (
        SELECT players.id AS owner_id, number AS owner_number, name AS owner_name,
            coalesce(hexes, 0) AS hexes, coalesce(points, 0) AS strategic_points, delivered_goods,
            coalesce(hexes, 0) * $2 + coalesce(points, 0) * $3
                + delivered_goods / 100 * $4 AS score
        FROM players
        LEFT JOIN held_hexes ON held_hexes.owner_id = players.id
        LEFT JOIN held_points ON held_points.owner_id = players.id
        WHERE players.suspended_at IS NULL
            AND (hexes IS NOT NULL OR points IS NOT NULL OR delivered_goods > 0)
    ), ranked AS (
        SELECT *, row_number() OVER (ORDER BY score DESC, owner_number) AS place FROM scores
    )
    SELECT * FROM ranked WHERE place <= $5 OR owner_id = $1 ORDER BY place
";

#[derive(FromRow)]
struct StandingRow {
    place: i64,
    hexes: i64,
    strategic_points: i64,
    delivered_goods: i64,
    score: i64,
    #[sqlx(flatten)]
    owner: Owner,
}

pub async fn read(
    connection: &mut PgConnection,
    viewer: PlayerId,
    rules: &ScoreRules,
) -> Result<Standings, ApiError> {
    let standings = ranked(connection, viewer, rules, SHOWN_PLAYERS).await?;
    let me = standings
        .iter()
        .find(|standing| standing.player.is_me)
        .cloned();
    let top = standings
        .into_iter()
        .filter(|standing| standing.rank <= SHOWN_PLAYERS)
        .collect();
    Ok(Standings { top, me })
}

pub async fn standing_of(
    connection: &mut PgConnection,
    player_id: PlayerId,
    rules: &ScoreRules,
) -> Result<Option<Standing>, ApiError> {
    let only_this_player = 0;
    let standings = ranked(connection, player_id, rules, only_this_player).await?;
    Ok(standings.into_iter().next())
}

async fn ranked(
    connection: &mut PgConnection,
    viewer: PlayerId,
    rules: &ScoreRules,
    shown: i64,
) -> Result<Vec<Standing>, ApiError> {
    let rows: Vec<StandingRow> = sqlx::query_as(READ_STANDINGS)
        .bind(viewer)
        .bind(rules.per_hex)
        .bind(rules.per_point)
        .bind(rules.per_hundred_goods)
        .bind(shown)
        .fetch_all(connection)
        .await?;
    Ok(rows
        .into_iter()
        .map(|row| Standing {
            rank: row.place,
            player: row.owner.seen_by(viewer),
            hexes: row.hexes,
            strategic_points: row.strategic_points,
            delivered_goods: row.delivered_goods,
            score: row.score,
        })
        .collect())
}
