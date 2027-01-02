use super::{map, owners::Owner, standings};
use crate::{
    features::{game, players::AuthenticatedPlayer},
    shared::{
        api_error::ApiError,
        changed_answer::{has_same_version, not_modified, versioned},
        database::Database,
        positions::{hex_from_text, hex_to_number},
    },
};
use axum::{
    Json,
    extract::{
        Path, Query, State,
        rejection::{PathRejection, QueryRejection},
    },
    http::HeaderMap,
    response::Response,
};
use codename_run_api_contract::{HexDetail, PlayerId, Standings, TerritoryQuery};
use sqlx::FromRow;

const READ_HEX: &str = "
    SELECT hexes.strength_percent, hexes.owner_id,
        players.number AS owner_number, players.name AS owner_name,
        (extract(epoch FROM hexes.fades_at) * 1000)::bigint AS fades_at_ms,
        bases.hex IS NOT NULL AND bases.hex = hexes.hex AS is_base,
        bases.hex IS NOT NULL AND meters_between(bases.position, hexes.center) <= $2
            AS is_protected
    FROM hexes
    JOIN players ON players.id = hexes.owner_id
    LEFT JOIN bases ON bases.player_id = hexes.owner_id
    WHERE hexes.hex = $1
";
const READ_PROGRESS: &str =
    "SELECT progress_percent FROM hex_visits WHERE hex = $1 AND player_id = $2";

#[derive(FromRow)]
struct HexRow {
    strength_percent: i32,
    fades_at_ms: i64,
    is_base: bool,
    is_protected: bool,
    #[sqlx(flatten)]
    owner: Owner,
}

pub async fn read_territory(
    State(database): State<Database>,
    AuthenticatedPlayer(viewer): AuthenticatedPlayer,
    headers: HeaderMap,
    query: Result<Query<TerritoryQuery>, QueryRejection>,
) -> Result<Response, ApiError> {
    let Query(query) = query?;
    let area = map::checked_box(&query)?;
    let mut connection = database.pool().await?.acquire().await?;
    let version = format!("{}-{viewer}", game::version(&mut connection).await?);
    if has_same_version(&headers, &version) {
        return Ok(not_modified(&version));
    }
    let territory = map::read(&mut connection, viewer, area, query.resolution).await?;
    versioned(&version, &territory)
}

pub async fn read_hex(
    State(database): State<Database>,
    AuthenticatedPlayer(viewer): AuthenticatedPlayer,
    hex: Result<Path<String>, PathRejection>,
) -> Result<Json<HexDetail>, ApiError> {
    let Path(text) = hex?;
    let hex = hex_to_number(hex_from_text(&text)?)?;
    let mut connection = database.pool().await?.acquire().await?;
    let rules = game::rules(&mut connection).await?;
    let row: Option<HexRow> = sqlx::query_as(READ_HEX)
        .bind(hex)
        .bind(rules.bases.protection_meters)
        .fetch_optional(&mut *connection)
        .await?;
    let progress: Option<i32> = sqlx::query_scalar(READ_PROGRESS)
        .bind(hex)
        .bind(viewer)
        .fetch_optional(&mut *connection)
        .await?;
    let fades = rules.fading.is_on;
    Ok(Json(describe(text, viewer, row, progress, fades)))
}

fn describe(
    hex: String,
    viewer: PlayerId,
    row: Option<HexRow>,
    progress: Option<i32>,
    can_fade: bool,
) -> HexDetail {
    let fades_at_ms = row
        .as_ref()
        .filter(|row| can_fade && row.owner.owner_id == viewer && !row.is_protected)
        .map(|row| row.fades_at_ms);
    HexDetail {
        hex,
        fades_at_ms,
        my_progress_percent: progress.unwrap_or(0),
        strength_percent: row.as_ref().map_or(0, |row| row.strength_percent),
        is_base: row.as_ref().is_some_and(|row| row.is_base),
        owner: row.map(|row| row.owner.seen_by(viewer)),
    }
}

pub async fn read_standings(
    State(database): State<Database>,
    AuthenticatedPlayer(viewer): AuthenticatedPlayer,
) -> Result<Json<Standings>, ApiError> {
    let mut connection = database.pool().await?.acquire().await?;
    let rules = game::rules(&mut connection).await?;
    Ok(Json(
        standings::read(&mut connection, viewer, &rules.score).await?,
    ))
}
