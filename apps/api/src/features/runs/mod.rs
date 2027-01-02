mod handlers;
mod storage;
pub use storage::NewRun;

use crate::shared::database::Database;
use axum::{
    Router,
    extract::DefaultBodyLimit,
    routing::{get, put},
};
use codename_run_api_contract::{MAX_RUN_BYTES, RUN_PATH, RUNS_PATH};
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

pub async fn store_and_score(
    database: &Database,
    player_id: codename_run_api_contract::PlayerId,
    run_id: codename_run_api_contract::RunId,
    new_run: NewRun,
) -> Result<(), crate::shared::api_error::ApiError> {
    storage::save(database.pool().await?, player_id, run_id, &new_run).await?;
    Ok(())
}
