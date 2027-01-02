use crate::{
    features::{
        game,
        players::{AuthenticatedPlayer, read_zone},
        territory, trade_routes,
    },
    shared::{
        api_error::ApiError,
        database::Database,
        json_body::JsonBody,
        positions::{box_around, center_of, from_point, hex_from_text, hex_to_number, to_point},
    },
};
use axum::{Router, extract::State, http::StatusCode, routing::put};
use codename_run_api_contract::{BASE_PATH, ErrorCode, PlaceBase, PlayerId};
use codename_run_game_rules::BaseRules;
use h3o::LatLng;
use sqlx::{FromRow, PgConnection, postgres::types::PgPoint};

const READ_BASE: &str = "
    SELECT hex, position, (extract(epoch FROM placed_at) * 1000)::bigint AS placed_at_ms,
        placed_at > now() - make_interval(days => $2) AS moved_recently
    FROM bases WHERE player_id = $1
";
const OWNS_HEX: &str = "SELECT EXISTS (SELECT 1 FROM hexes WHERE hex = $1 AND owner_id = $2)";
const SAVE_BASE: &str = "
    INSERT INTO bases (player_id, hex, position) VALUES ($1, $2, $3)
    ON CONFLICT (player_id) DO UPDATE
    SET hex = excluded.hex, position = excluded.position, placed_at = now()
";
const START_COUNTING_GOODS: &str = "UPDATE players SET goods_counted_at = now() WHERE id = $1";
const BASES_IN_BOX: &str =
    "SELECT player_id, position FROM bases WHERE position <@ $1 AND player_id <> $2";

#[derive(FromRow)]
pub struct BaseRow {
    pub hex: i64,
    pub position: PgPoint,
    pub placed_at_ms: i64,
    pub moved_recently: bool,
}

pub fn routes(database: Database) -> Router {
    Router::new()
        .route(BASE_PATH, put(place_base))
        .with_state(database)
}

pub async fn read_base(
    connection: &mut PgConnection,
    player_id: PlayerId,
    move_days: i64,
) -> Result<Option<BaseRow>, ApiError> {
    Ok(sqlx::query_as(READ_BASE)
        .bind(player_id)
        .bind(i32::try_from(move_days).map_err(ApiError::unavailable)?)
        .fetch_optional(connection)
        .await?)
}

pub async fn position_of(
    connection: &mut PgConnection,
    player_id: PlayerId,
) -> Result<Option<LatLng>, ApiError> {
    let base = read_base(connection, player_id, 0).await?;
    base.map(|base| from_point(&base.position)).transpose()
}

pub async fn nearest_rival_base(
    connection: &mut PgConnection,
    player_id: PlayerId,
    position: LatLng,
    max_meters: f64,
) -> Result<Option<(PlayerId, f64)>, ApiError> {
    let bases: Vec<(PlayerId, PgPoint)> = sqlx::query_as(BASES_IN_BOX)
        .bind(box_around(position, max_meters))
        .bind(player_id)
        .fetch_all(connection)
        .await?;
    let mut nearest: Option<(PlayerId, f64)> = None;
    for (owner_id, point) in bases {
        let meters = from_point(&point)?.distance_m(position);
        if meters <= max_meters && nearest.is_none_or(|(_, known)| meters < known) {
            nearest = Some((owner_id, meters));
        }
    }
    Ok(nearest)
}

async fn place_base(
    State(database): State<Database>,
    AuthenticatedPlayer(player_id): AuthenticatedPlayer,
    JsonBody(wanted): JsonBody<PlaceBase>,
) -> Result<StatusCode, ApiError> {
    let hex = hex_from_text(&wanted.hex)?;
    let number = hex_to_number(hex)?;
    let position = center_of(hex);
    let mut transaction = database.pool().await?.begin().await?;
    let rules = game::rules(&mut transaction).await?.bases;
    game::lock(&mut transaction).await?;
    check_hex(&mut transaction, player_id, number, position).await?;
    let base = read_base(&mut transaction, player_id, rules.move_days).await?;
    if base.as_ref().is_some_and(|base| base.hex == number) {
        return Ok(StatusCode::NO_CONTENT);
    }
    check_rules(&mut transaction, player_id, base.as_ref(), &rules).await?;
    trade_routes::close_routes_of_base(&mut transaction, player_id).await?;
    if base.is_none() {
        sqlx::query(START_COUNTING_GOODS)
            .bind(player_id)
            .execute(&mut *transaction)
            .await?;
    }
    sqlx::query(SAVE_BASE)
        .bind(player_id)
        .bind(number)
        .bind(to_point(position))
        .execute(&mut *transaction)
        .await?;
    transaction.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn check_hex(
    connection: &mut PgConnection,
    player_id: PlayerId,
    hex: i64,
    position: LatLng,
) -> Result<(), ApiError> {
    let is_mine: bool = sqlx::query_scalar(OWNS_HEX)
        .bind(hex)
        .bind(player_id)
        .fetch_one(&mut *connection)
        .await?;
    if !is_mine {
        return Err(ApiError(ErrorCode::NotYourHex));
    }
    let zone = read_zone(connection, player_id).await?;
    if zone.is_some_and(|zone| zone.contains(position)) {
        return Err(ApiError(ErrorCode::InPrivateZone));
    }
    Ok(())
}

async fn check_rules(
    connection: &mut PgConnection,
    player_id: PlayerId,
    base: Option<&BaseRow>,
    rules: &BaseRules,
) -> Result<(), ApiError> {
    if !rules.is_on {
        return Err(ApiError(ErrorCode::FeatureDisabled));
    }
    match base {
        Some(base) if base.moved_recently => Err(ApiError(ErrorCode::TooEarly)),
        Some(_) => Ok(()),
        None if territory::count_hexes(connection, player_id).await? < rules.required_hexes => {
            Err(ApiError(ErrorCode::TooFewHexes))
        }
        None => Ok(()),
    }
}
