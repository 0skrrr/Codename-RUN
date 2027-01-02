mod handlers;
mod starts;
mod storage;

pub use handlers::store_and_score;
pub use storage::{NewRun, Upload};

use crate::shared::database::Database;
use axum::{
    Router,
    extract::DefaultBodyLimit,
    routing::{get, post, put},
};
use codename_run_api_contract::{
    MAX_RUN_BYTES, RUN_PATH, RUN_RESULT_PATH, RUN_STARTS_PATH, RUNS_PATH,
};
use tower::limit::GlobalConcurrencyLimitLayer;

const MAX_RECORDINGS_IN_MEMORY: usize = 2;

pub fn routes(database: Database) -> Router {
    let one_run = put(handlers::upload_run)
        .get(handlers::read_run)
        .delete(handlers::delete_run);
    Router::new()
        .route(RUN_PATH, one_run)
        .layer(DefaultBodyLimit::max(MAX_RUN_BYTES))
        .layer(GlobalConcurrencyLimitLayer::new(MAX_RECORDINGS_IN_MEMORY))
        .route(RUNS_PATH, get(handlers::list_runs))
        .with_state(database)
}

pub fn game_routes(database: Database) -> Router {
    Router::new()
        .route(RUN_RESULT_PATH, get(handlers::read_run_result))
        .route(RUN_STARTS_PATH, post(starts::start_run))
        .with_state(database)
}
