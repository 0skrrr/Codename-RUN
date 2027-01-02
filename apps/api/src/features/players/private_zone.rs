use super::{
    attempts::{self, Limit},
    authentication::AuthenticatedPlayer,
};
use crate::{
    features::{bases, game, territory},
    shared::{
        api_error::ApiError,
        database::Database,
        json_body::JsonBody,
        positions::{from_point, moved, position_at, to_point},
    },
};
use axum::{Json, extract::State, http::StatusCode};
use codename_run_api_contract::{ErrorCode, PlayerId, PrivateZone};
use h3o::LatLng;
use sqlx::{FromRow, PgConnection, postgres::types::PgPoint};
use std::f64::consts::TAU;

const MIN_RADIUS_METERS: f64 = 200.0;
const LARGEST_SHIFT: f64 = 0.6;
const CHANGE_LIMIT: Limit = Limit {
    attempts: 3,
    minutes: 24 * 60,
};

const SAVE_ZONE: &str =
    "UPDATE players SET zone_center = $2, zone_radius_meters = $3 WHERE id = $1";
const REMOVE_ZONE: &str =
    "UPDATE players SET zone_center = NULL, zone_radius_meters = NULL WHERE id = $1";
const READ_ZONE: &str = "
    SELECT zone_center, zone_radius_meters FROM players
    WHERE id = $1 AND zone_center IS NOT NULL
";

#[derive(Debug, Clone, Copy)]
pub struct Zone {
    pub center: LatLng,
    pub radius_meters: f64,
}

impl Zone {
    pub fn contains(&self, position: LatLng) -> bool {
        self.center.distance_m(position) <= self.radius_meters
    }
}

impl From<Zone> for PrivateZone {
    fn from(zone: Zone) -> Self {
        Self {
            latitude: zone.center.lat(),
            longitude: zone.center.lng(),
            radius_meters: zone.radius_meters,
        }
    }
}

#[derive(FromRow)]
struct ZoneRow {
    zone_center: PgPoint,
    zone_radius_meters: f64,
}

pub async fn read_zone(
    connection: &mut PgConnection,
    player_id: PlayerId,
) -> Result<Option<Zone>, ApiError> {
    let row: Option<ZoneRow> = sqlx::query_as(READ_ZONE)
        .bind(player_id)
        .fetch_optional(connection)
        .await?;
    row.map(|row| {
        Ok(Zone {
            center: from_point(&row.zone_center)?,
            radius_meters: row.zone_radius_meters,
        })
    })
    .transpose()
}

pub async fn set_private_zone(
    State(database): State<Database>,
    AuthenticatedPlayer(player_id): AuthenticatedPlayer,
    JsonBody(wanted): JsonBody<PrivateZone>,
) -> Result<Json<PrivateZone>, ApiError> {
    let mut transaction = database.pool().await?.begin().await?;
    let rules = game::rules(&mut transaction).await?;
    let radii = MIN_RADIUS_METERS..=rules.privacy.max_zone_meters;
    if !radii.contains(&wanted.radius_meters) {
        return Err(ApiError(ErrorCode::InvalidRequest));
    }
    let zone = Zone {
        center: shifted(
            position_at(wanted.latitude, wanted.longitude)?,
            wanted.radius_meters,
        )?,
        radius_meters: wanted.radius_meters,
    };
    attempts::use_one(
        &mut *transaction,
        &format!("private-zone:{player_id}"),
        CHANGE_LIMIT,
    )
    .await?;
    game::lock(&mut transaction).await?;
    let base = bases::position_of(&mut transaction, player_id).await?;
    if base.is_some_and(|base| zone.contains(base)) {
        return Err(ApiError(ErrorCode::InPrivateZone));
    }
    sqlx::query(SAVE_ZONE)
        .bind(player_id)
        .bind(to_point(zone.center))
        .bind(zone.radius_meters)
        .execute(&mut *transaction)
        .await?;
    territory::release_hexes_in(&mut transaction, player_id, &zone).await?;
    game::mark_changed(&mut transaction).await?;
    transaction.commit().await?;
    Ok(Json(zone.into()))
}

pub async fn remove_private_zone(
    State(database): State<Database>,
    AuthenticatedPlayer(player_id): AuthenticatedPlayer,
) -> Result<StatusCode, ApiError> {
    sqlx::query(REMOVE_ZONE)
        .bind(player_id)
        .execute(database.pool().await?)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

fn shifted(home: LatLng, radius_meters: f64) -> Result<LatLng, ApiError> {
    let distance = random_share()?.sqrt() * radius_meters * LARGEST_SHIFT;
    let angle = random_share()? * TAU;
    moved(home, distance * angle.cos(), distance * angle.sin())
}

fn random_share() -> Result<f64, ApiError> {
    let random = getrandom::u32().map_err(ApiError::unavailable)?;
    Ok(f64::from(random) / f64::from(u32::MAX))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shifted_zone_still_hides_home() {
        let home = LatLng::new(49.2264, 17.6671).unwrap();
        for _ in 0..200 {
            let zone = Zone {
                center: shifted(home, 300.0).unwrap(),
                radius_meters: 300.0,
            };
            assert!(zone.contains(home));
        }
    }
}
