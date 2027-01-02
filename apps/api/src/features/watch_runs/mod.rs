mod assembly;
mod handlers;
mod storage;
mod track_part;

use crate::shared::database::Database;
use axum::{Router, extract::DefaultBodyLimit, routing::put};
use codename_run_api_contract::{WATCH_RUN_PART_PATH, WATCH_RUN_PATH};
use tower::limit::GlobalConcurrencyLimitLayer;

const MAX_BODY_BYTES: usize = 16 * 1024;
const MAX_RUNS_IN_MEMORY: usize = 2;

pub fn routes(database: Database) -> Router {
    Router::new()
        .route(WATCH_RUN_PATH, put(handlers::finish_run))
        .layer(GlobalConcurrencyLimitLayer::new(MAX_RUNS_IN_MEMORY))
        .route(WATCH_RUN_PART_PATH, put(handlers::receive_part))
        .layer(DefaultBodyLimit::max(MAX_BODY_BYTES))
        .with_state(database)
}
