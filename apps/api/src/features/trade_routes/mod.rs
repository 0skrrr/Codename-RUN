mod building;
mod closing;
mod economy;
mod overview;
mod shipping;

pub use building::{TradeOutcome, run_trade_route};
pub use closing::{
    close_route, close_routes_of_base, close_routes_to_player, close_routes_to_point,
};
pub use economy::{deliver_arrived, fade, produce_goods};

use crate::shared::database::Database;
use axum::{
    Router,
    routing::{delete, get, post},
};
use codename_run_api_contract::{SHIPMENTS_PATH, TRADE_PATH, TRADE_ROUTE_PATH};

pub fn routes(database: Database) -> Router {
    Router::new()
        .route(TRADE_PATH, get(overview::read_trade))
        .route(SHIPMENTS_PATH, post(shipping::send_shipment))
        .route(TRADE_ROUTE_PATH, delete(shipping::remove_route))
        .with_state(database)
}
