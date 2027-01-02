use super::{map::box_of, owners::Owner};
use crate::{
    features::players::AuthenticatedPlayer,
    shared::{api_error::ApiError, database::Database, positions::hex_from_number},
};
use axum::{
    Json,
    extract::{Query, State, rejection::QueryRejection},
};
use codename_run_api_contract::{Base, Places, PlacesQuery, PlayerId, StrategicPoint};
use codename_run_game_rules::FULL_STEP_PERCENT;
use sqlx::{FromRow, postgres::types::PgPoint};
use uuid::Uuid;

const MAX_PLACES: i64 = 2000;

const BASES_IN_BOX: &str = "
    SELECT bases.hex, players.id AS owner_id,
        players.number AS owner_number, players.name AS owner_name
    FROM bases JOIN players ON players.id = bases.player_id
    WHERE bases.position <@ $1
    ORDER BY bases.placed_at
    LIMIT $2
";
const POINTS_IN_BOX: &str = "
    SELECT point.id, point.name, point.position, point.strength_percent,
        point.owner_id, players.number AS owner_number, players.name AS owner_name
    FROM strategic_points point LEFT JOIN players ON players.id = point.owner_id
    WHERE point.position <@ $1
    ORDER BY point.name, point.id
    LIMIT $2
";

#[derive(FromRow)]
struct BaseRow {
    hex: i64,
    #[sqlx(flatten)]
    owner: Owner,
}

#[derive(FromRow)]
struct PointRow {
    id: Uuid,
    name: String,
    position: PgPoint,
    strength_percent: i32,
    owner_id: Option<PlayerId>,
    owner_number: Option<i32>,
    owner_name: Option<String>,
}

impl PointRow {
    fn seen_by(self, viewer: PlayerId) -> StrategicPoint {
        let owner = self
            .owner_id
            .zip(self.owner_number)
            .map(|(owner_id, owner_number)| Owner {
                owner_id,
                owner_number,
                owner_name: self.owner_name,
            });
        let level = match owner {
            Some(_) => self
                .strength_percent
                .unsigned_abs()
                .div_ceil(FULL_STEP_PERCENT as u32),
            None => 0,
        };
        StrategicPoint {
            point_id: self.id,
            name: self.name,
            latitude: self.position.y,
            longitude: self.position.x,
            owner: owner.map(|owner| owner.seen_by(viewer)),
            level: level as i32,
        }
    }
}

pub async fn read_places(
    State(database): State<Database>,
    AuthenticatedPlayer(viewer): AuthenticatedPlayer,
    query: Result<Query<PlacesQuery>, QueryRejection>,
) -> Result<Json<Places>, ApiError> {
    let Query(query) = query?;
    let area = box_of(query.west, query.south, query.east, query.north)?;
    let pool = database.pool().await?;
    let bases: Vec<BaseRow> = sqlx::query_as(BASES_IN_BOX)
        .bind(&area)
        .bind(MAX_PLACES)
        .fetch_all(pool)
        .await?;
    let points: Vec<PointRow> = sqlx::query_as(POINTS_IN_BOX)
        .bind(&area)
        .bind(MAX_PLACES)
        .fetch_all(pool)
        .await?;
    let bases = bases
        .into_iter()
        .map(|row| {
            Ok(Base {
                hex: hex_from_number(row.hex)?.to_string(),
                owner: row.owner.seen_by(viewer),
            })
        })
        .collect::<Result<_, ApiError>>()?;
    Ok(Json(Places {
        bases,
        strategic_points: points.into_iter().map(|row| row.seen_by(viewer)).collect(),
    }))
}
