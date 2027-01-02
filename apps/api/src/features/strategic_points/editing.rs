use crate::{
    features::{game, trade_routes},
    shared::{
        api_error::ApiError,
        positions::{position_at, to_point},
    },
};
use codename_run_api_contract::{ErrorCode, PlayerId, StrategicPointChange};
use serde::Serialize;
use sqlx::{FromRow, PgConnection};
use uuid::Uuid;

const MAX_NAME_CHARACTERS: usize = 60;

const LIST_POINTS: &str = "
    SELECT id, name, position[1] AS latitude, position[0] AS longitude, owner_id,
        strength_percent
    FROM strategic_points ORDER BY name, id
";
const ADD_POINT: &str =
    "INSERT INTO strategic_points (name, position) VALUES ($1, $2) RETURNING id";
const CHANGE_POINT: &str = "UPDATE strategic_points SET name = $2, position = $3 WHERE id = $1";
const REMOVE_POINT: &str = "DELETE FROM strategic_points WHERE id = $1";

#[derive(Debug, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct PointRecord {
    pub id: Uuid,
    pub name: String,
    pub latitude: f64,
    pub longitude: f64,
    pub owner_id: Option<PlayerId>,
    pub strength_percent: i32,
}

pub async fn list_points(connection: &mut PgConnection) -> Result<Vec<PointRecord>, ApiError> {
    Ok(sqlx::query_as(LIST_POINTS).fetch_all(connection).await?)
}

pub async fn add_point(
    connection: &mut PgConnection,
    point: &StrategicPointChange,
) -> Result<Uuid, ApiError> {
    let name = checked_name(&point.name)?;
    let position = position_at(point.latitude, point.longitude)?;
    Ok(sqlx::query_scalar(ADD_POINT)
        .bind(name)
        .bind(to_point(position))
        .fetch_one(connection)
        .await?)
}

pub async fn change_point(
    connection: &mut PgConnection,
    point_id: Uuid,
    point: &StrategicPointChange,
) -> Result<(), ApiError> {
    let name = checked_name(&point.name)?;
    let position = position_at(point.latitude, point.longitude)?;
    game::lock(connection).await?;
    let changed = sqlx::query(CHANGE_POINT)
        .bind(point_id)
        .bind(name)
        .bind(to_point(position))
        .execute(connection)
        .await?;
    must_exist(changed.rows_affected())
}

pub async fn remove_point(connection: &mut PgConnection, point_id: Uuid) -> Result<(), ApiError> {
    game::lock(connection).await?;
    trade_routes::close_routes_to_point(connection, point_id).await?;
    let removed = sqlx::query(REMOVE_POINT)
        .bind(point_id)
        .execute(connection)
        .await?;
    must_exist(removed.rows_affected())
}

fn checked_name(name: &str) -> Result<&str, ApiError> {
    let name = name.trim();
    let has_good_length = (1..=MAX_NAME_CHARACTERS).contains(&name.chars().count());
    if !has_good_length || name.chars().any(char::is_control) {
        return Err(ApiError(ErrorCode::InvalidName));
    }
    Ok(name)
}

fn must_exist(rows: u64) -> Result<(), ApiError> {
    if rows == 0 {
        return Err(ApiError(ErrorCode::PointNotFound));
    }
    Ok(())
}
