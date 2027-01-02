mod features;
mod shared;

use axum::{Router, middleware, routing::get};
use codename_run_api_contract::COMPATIBILITY_PATH;
use features::{
    compatibility::{MinimumVersions, check_compatibility},
    players, runs, watch_runs,
};
use shared::security_headers::add_security_headers;
pub use shared::{base_path::BasePath, database::Database};
use std::sync::Arc;

const HEALTH_PATH: &str = "/health";
const RUNNING_COMMIT: &str = match option_env!("CODENAME_RUN_COMMIT") {
    Some(commit) => commit,
    None => "development",
};

pub fn build_router(base_path: &BasePath, database: Database) -> Result<Router, serde_json::Error> {
    let minimum_versions = Arc::new(MinimumVersions::load()?);
    let routes = Router::new()
        .route(HEALTH_PATH, get(health))
        .route(COMPATIBILITY_PATH, get(check_compatibility))
        .with_state(minimum_versions)
        .merge(players::routes(database.clone()))
        .merge(runs::routes(database.clone()))
        .merge(watch_runs::routes(database));
    Ok(base_path
        .mount(routes)
        .layer(middleware::map_response(add_security_headers)))
}

async fn health() -> &'static str {
    RUNNING_COMMIT
}
