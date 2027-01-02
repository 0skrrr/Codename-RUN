use crate::PublicPlayer;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub const TRADE_PATH: &str = "/v1/trade";
pub const TRADE_ROUTE_PATH: &str = "/v1/trade/routes/{route_id}";
pub const SHIPMENTS_PATH: &str = "/v1/trade/shipments";

pub fn trade_route_path(route_id: Uuid) -> String {
    format!("{TRADE_PATH}/routes/{route_id}")
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Trade {
    pub goods: i64,
    pub goods_per_day: i64,
    pub storage_limit: i64,
    pub base_hex: Option<String>,
    pub can_move_base_at_ms: Option<i64>,
    pub routes: Vec<TradeRoute>,
    pub shipments: Vec<Shipment>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TradeRoute {
    pub route_id: Uuid,
    pub destination: TradeDestination,
    pub length_meters: f64,
    pub hexes: Vec<RouteHex>,
    pub capacity_per_day: i64,
    pub free_capacity_today: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RouteHex(pub String, pub i64);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum TradeDestination {
    Base { owner: PublicPlayer },
    StrategicPoint { point_id: Uuid, name: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Shipment {
    pub shipment_id: Uuid,
    pub route_id: Uuid,
    pub amount: i64,
    pub departed_at_ms: i64,
    pub arrives_at_ms: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SendShipment {
    pub route_id: Uuid,
    pub amount: i64,
}
