mod capturing;
mod fading;
mod handlers;
mod map;
mod owners;
mod places;
mod release;
mod saving;
mod standings;

pub use capturing::{HexCounts, capture};
pub use fading::fade;
pub use owners::{Owner, count_hexes};
pub use release::{release_hexes_in, restore_before};
pub use standings::standing_of;

use crate::shared::database::Database;
use axum::{Router, routing::get};
use codename_run_api_contract::{HEX_PATH, PLACES_PATH, STANDINGS_PATH, TERRITORY_PATH};

pub fn routes(database: Database) -> Router {
    Router::new()
        .route(TERRITORY_PATH, get(handlers::read_territory))
        .route(HEX_PATH, get(handlers::read_hex))
        .route(PLACES_PATH, get(places::read_places))
        .route(STANDINGS_PATH, get(handlers::read_standings))
        .with_state(database)
}
