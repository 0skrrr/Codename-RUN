mod authentication;
mod registration;
mod token;

pub use authentication::AuthenticatedPlayer;
pub use token::PlayerToken;

use crate::shared::database::Database;
use axum::{Router, routing::post};
use codename_run_api_contract::PLAYERS_PATH;

pub fn routes(database: Database) -> Router {
    Router::new()
        .route(PLAYERS_PATH, post(registration::register_player))
        .with_state(database)
}
