use crate::{
    features::{bases, game, players::AuthenticatedPlayer, territory, territory::Owner},
    shared::{api_error::ApiError, database::Database, positions::hex_from_number},
};
use axum::{Json, extract::State};
use codename_run_api_contract::{
    PlayerId, RouteHex, Shipment, Trade, TradeDestination, TradeRoute,
};
use codename_run_game_rules::{MS_PER_DAY, narrowest};
use sqlx::{FromRow, PgConnection};
use std::collections::HashMap;
use uuid::Uuid;

const READ_GOODS: &str = "SELECT floor(goods)::bigint FROM players WHERE id = $1";
const READ_ROUTES: &str = "
    SELECT route.id, route.hexes, route.length_meters,
        route.destination_player_id, route.destination_point_id,
        players.number AS player_number, players.name AS player_name, point.name AS point_name,
        (
            SELECT coalesce(sum(amount), 0)::bigint FROM shipments
            WHERE shipments.route_id = route.id
                AND shipments.departed_at > now() - interval '1 day'
        ) AS used_today
    FROM trade_routes route
    LEFT JOIN players ON players.id = route.destination_player_id
    LEFT JOIN strategic_points point ON point.id = route.destination_point_id
    WHERE route.player_id = $1 AND ($2::uuid IS NULL OR route.id = $2)
    ORDER BY route.created_at, route.id
";
const READ_CAPACITIES: &str = "SELECT hex, capacity FROM trade_hexes WHERE hex = ANY($1)";
const READ_SHIPMENTS: &str = "
    SELECT shipments.id, shipments.route_id, shipments.amount,
        (extract(epoch FROM shipments.departed_at) * 1000)::bigint AS departed_at_ms,
        (extract(epoch FROM shipments.arrives_at) * 1000)::bigint AS arrives_at_ms
    FROM shipments JOIN trade_routes ON trade_routes.id = shipments.route_id
    WHERE trade_routes.player_id = $1 AND shipments.delivered_at IS NULL
    ORDER BY shipments.arrives_at, shipments.id
";

#[derive(FromRow)]
struct RouteRow {
    id: Uuid,
    hexes: Vec<i64>,
    length_meters: f64,
    destination_player_id: Option<PlayerId>,
    destination_point_id: Option<Uuid>,
    player_number: Option<i32>,
    player_name: Option<String>,
    point_name: Option<String>,
    used_today: i64,
}

#[derive(FromRow)]
struct ShipmentRow {
    id: Uuid,
    route_id: Uuid,
    amount: i64,
    departed_at_ms: i64,
    arrives_at_ms: i64,
}

impl RouteRow {
    fn destination(&self, viewer: PlayerId) -> Result<TradeDestination, ApiError> {
        if let Some((point_id, name)) = self.destination_point_id.zip(self.point_name.clone()) {
            return Ok(TradeDestination::StrategicPoint { point_id, name });
        }
        let (owner_id, owner_number) = self
            .destination_player_id
            .zip(self.player_number)
            .ok_or_else(|| ApiError::unavailable("a trade route leads nowhere"))?;
        let owner = Owner {
            owner_id,
            owner_number,
            owner_name: self.player_name.clone(),
        };
        Ok(TradeDestination::Base {
            owner: owner.seen_by(viewer),
        })
    }

    fn describe(
        self,
        viewer: PlayerId,
        capacities: &HashMap<i64, i64>,
    ) -> Result<TradeRoute, ApiError> {
        let capacity_at = |hex: &i64| capacities.get(hex).copied().unwrap_or(0);
        let capacity_per_day = narrowest(self.hexes.iter().map(capacity_at));
        let hexes = self
            .hexes
            .iter()
            .map(|hex| {
                Ok(RouteHex(
                    hex_from_number(*hex)?.to_string(),
                    capacity_at(hex),
                ))
            })
            .collect::<Result<_, ApiError>>()?;
        Ok(TradeRoute {
            route_id: self.id,
            destination: self.destination(viewer)?,
            length_meters: self.length_meters,
            hexes,
            capacity_per_day,
            free_capacity_today: (capacity_per_day - self.used_today).max(0),
        })
    }
}

pub async fn read_trade(
    State(database): State<Database>,
    AuthenticatedPlayer(player_id): AuthenticatedPlayer,
) -> Result<Json<Trade>, ApiError> {
    let mut connection = database.pool().await?.acquire().await?;
    let rules = game::rules(&mut connection).await?;
    let goods = read_goods(&mut connection, player_id).await?;
    let hexes = territory::count_hexes(&mut *connection, player_id).await?;
    let base = bases::read_base(&mut connection, player_id, rules.bases.move_days).await?;
    let is_producing = base.is_some() && rules.trade.is_on;
    let goods_per_day = if is_producing {
        (hexes as f64 * rules.trade.goods_per_hex_per_day).round() as i64
    } else {
        0
    };
    let can_move_base_at_ms = base
        .as_ref()
        .map(|base| base.placed_at_ms + rules.bases.move_days * MS_PER_DAY);
    let base_hex = base
        .map(|base| hex_from_number(base.hex).map(|hex| hex.to_string()))
        .transpose()?;
    Ok(Json(Trade {
        goods,
        goods_per_day,
        storage_limit: rules.trade.storage_limit,
        base_hex,
        can_move_base_at_ms,
        routes: read_routes(&mut connection, player_id, None).await?,
        shipments: read_shipments(&mut connection, player_id).await?,
    }))
}

pub async fn read_goods(
    connection: &mut PgConnection,
    player_id: PlayerId,
) -> Result<i64, ApiError> {
    Ok(sqlx::query_scalar(READ_GOODS)
        .bind(player_id)
        .fetch_one(connection)
        .await?)
}

pub async fn read_routes(
    connection: &mut PgConnection,
    player_id: PlayerId,
    only: Option<Uuid>,
) -> Result<Vec<TradeRoute>, ApiError> {
    let routes: Vec<RouteRow> = sqlx::query_as(READ_ROUTES)
        .bind(player_id)
        .bind(only)
        .fetch_all(&mut *connection)
        .await?;
    let hexes: Vec<i64> = routes
        .iter()
        .flat_map(|route| route.hexes.iter().copied())
        .collect();
    let capacities: Vec<(i64, i64)> = sqlx::query_as(READ_CAPACITIES)
        .bind(hexes)
        .fetch_all(connection)
        .await?;
    let capacities = capacities.into_iter().collect();
    routes
        .into_iter()
        .map(|route| route.describe(player_id, &capacities))
        .collect()
}

async fn read_shipments(
    connection: &mut PgConnection,
    player_id: PlayerId,
) -> Result<Vec<Shipment>, ApiError> {
    let rows: Vec<ShipmentRow> = sqlx::query_as(READ_SHIPMENTS)
        .bind(player_id)
        .fetch_all(connection)
        .await?;
    Ok(rows
        .into_iter()
        .map(|row| Shipment {
            shipment_id: row.id,
            route_id: row.route_id,
            amount: row.amount,
            departed_at_ms: row.departed_at_ms,
            arrives_at_ms: row.arrives_at_ms,
        })
        .collect())
}
