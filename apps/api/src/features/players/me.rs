use super::{authentication::AuthenticatedPlayer, holidays::read_holiday, private_zone::read_zone};
use crate::{
    features::{game, territory},
    shared::{api_error::ApiError, database::Database},
};
use axum::{Json, extract::State};
use codename_run_api_contract::{Me, PlayerId, PrivateZone};
use sqlx::{FromRow, PgConnection};

const READ_PLAYER: &str = "
    SELECT number, name, floor(goods)::bigint AS goods, suspended_at IS NOT NULL AS is_limited
    FROM players WHERE id = $1
";

#[derive(FromRow)]
struct PlayerRow {
    number: i32,
    name: Option<String>,
    goods: i64,
    is_limited: bool,
}

pub async fn read_me(
    State(database): State<Database>,
    AuthenticatedPlayer(player_id): AuthenticatedPlayer,
) -> Result<Json<Me>, ApiError> {
    let mut connection = database.pool().await?.acquire().await?;
    Ok(Json(describe(&mut connection, player_id).await?))
}

async fn describe(connection: &mut PgConnection, player_id: PlayerId) -> Result<Me, ApiError> {
    let rules = game::rules(connection).await?;
    let player: PlayerRow = sqlx::query_as(READ_PLAYER)
        .bind(player_id)
        .fetch_one(&mut *connection)
        .await?;
    let standing = territory::standing_of(connection, player_id, &rules.score).await?;
    let zone = read_zone(connection, player_id).await?;
    let holiday = read_holiday(connection, player_id, rules.holidays.days_per_year).await?;
    Ok(Me {
        player_id,
        number: player.number,
        name: player.name,
        hexes: standing.as_ref().map_or(0, |standing| standing.hexes),
        strategic_points: standing
            .as_ref()
            .map_or(0, |standing| standing.strategic_points),
        score: standing.as_ref().map_or(0, |standing| standing.score),
        rank: standing.map(|standing| standing.rank),
        goods: player.goods,
        is_limited: player.is_limited,
        private_zone: zone.map(PrivateZone::from),
        holiday,
    })
}
