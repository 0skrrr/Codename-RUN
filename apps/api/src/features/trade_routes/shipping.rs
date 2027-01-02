use super::{
    closing::close_route,
    overview::{read_goods, read_routes},
};
use crate::{
    features::{bases, game, players::AuthenticatedPlayer},
    shared::{api_error::ApiError, database::Database, json_body::JsonBody},
};
use axum::{
    Json,
    extract::{Path, State, rejection::PathRejection},
    http::StatusCode,
};
use codename_run_api_contract::{ErrorCode, PlayerId, SendShipment, Shipment, TradeRoute};
use sqlx::{FromRow, PgConnection};
use uuid::Uuid;

const METERS_PER_KM: f64 = 1000.0;
const SECONDS_PER_HOUR: f64 = 3600.0;

const PAY: &str = "UPDATE players SET goods = goods - $2 WHERE id = $1";
const INSERT_SHIPMENT: &str = "
    INSERT INTO shipments (route_id, amount, arrives_at)
    VALUES ($1, $2, now() + make_interval(secs => $3))
    RETURNING id,
        (extract(epoch FROM departed_at) * 1000)::bigint AS departed_at_ms,
        (extract(epoch FROM arrives_at) * 1000)::bigint AS arrives_at_ms
";

#[derive(FromRow)]
struct Departure {
    id: Uuid,
    departed_at_ms: i64,
    arrives_at_ms: i64,
}

pub async fn send_shipment(
    State(database): State<Database>,
    AuthenticatedPlayer(player_id): AuthenticatedPlayer,
    JsonBody(wanted): JsonBody<SendShipment>,
) -> Result<(StatusCode, Json<Shipment>), ApiError> {
    let mut transaction = database.pool().await?.begin().await?;
    let rules = game::rules(&mut transaction).await?.trade;
    if !rules.is_on {
        return Err(ApiError(ErrorCode::FeatureDisabled));
    }
    if wanted.amount < rules.min_shipment {
        return Err(ApiError(ErrorCode::ShipmentTooSmall));
    }
    game::lock(&mut transaction).await?;
    bases::position_of(&mut transaction, player_id)
        .await?
        .ok_or(ApiError(ErrorCode::BaseNeeded))?;
    let route = route_of(&mut transaction, player_id, wanted.route_id).await?;
    if wanted.amount > route.free_capacity_today {
        return Err(ApiError(ErrorCode::OverCapacity));
    }
    if wanted.amount > read_goods(&mut transaction, player_id).await? {
        return Err(ApiError(ErrorCode::NotEnoughGoods));
    }
    sqlx::query(PAY)
        .bind(player_id)
        .bind(wanted.amount as f64)
        .execute(&mut *transaction)
        .await?;
    let seconds = route.length_meters / METERS_PER_KM / rules.speed_kmh * SECONDS_PER_HOUR;
    let departure: Departure = sqlx::query_as(INSERT_SHIPMENT)
        .bind(route.route_id)
        .bind(wanted.amount)
        .bind(seconds)
        .fetch_one(&mut *transaction)
        .await?;
    transaction.commit().await?;
    let shipment = Shipment {
        shipment_id: departure.id,
        route_id: route.route_id,
        amount: wanted.amount,
        departed_at_ms: departure.departed_at_ms,
        arrives_at_ms: departure.arrives_at_ms,
    };
    Ok((StatusCode::CREATED, Json(shipment)))
}

pub async fn remove_route(
    State(database): State<Database>,
    AuthenticatedPlayer(player_id): AuthenticatedPlayer,
    route_id: Result<Path<Uuid>, PathRejection>,
) -> Result<StatusCode, ApiError> {
    let Path(route_id) = route_id?;
    let mut transaction = database.pool().await?.begin().await?;
    game::lock(&mut transaction).await?;
    let route = route_of(&mut transaction, player_id, route_id).await?;
    close_route(&mut transaction, route.route_id).await?;
    transaction.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn route_of(
    connection: &mut PgConnection,
    player_id: PlayerId,
    route_id: Uuid,
) -> Result<TradeRoute, ApiError> {
    read_routes(connection, player_id, Some(route_id))
        .await?
        .pop()
        .ok_or(ApiError(ErrorCode::RouteNotFound))
}
