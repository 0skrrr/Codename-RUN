mod features;
mod shared;

use axum::{Router, middleware, routing::get};
use codename_run_api_contract::COMPATIBILITY_PATH;
pub use features::moderation;
use features::{
    admin, bases,
    compatibility::{MinimumVersions, check_compatibility, for_supported_clients},
    game, live_settings, map, players, runs, territory, trade_routes, watch_runs, website,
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
        .with_state(minimum_versions.clone())
        .merge(map::routes())
        .merge(players::registration_routes(database.clone()))
        .merge(runs::routes(database.clone()))
        .merge(watch_runs::routes(database.clone()))
        .merge(for_supported_clients(
            game_routes(&database),
            minimum_versions,
        ))
        .merge(live_settings::routes(database.clone()))
        .merge(website::routes(website_api(&database), base_path))
        .merge(admin::routes(database, base_path));
    Ok(base_path
        .mount(routes)
        .layer(middleware::map_response(add_security_headers)))
}

fn website_api(database: &Database) -> Router {
    game_routes(database)
        .merge(map::routes())
        .merge(players::registration_routes(database.clone()))
        .merge(runs::routes(database.clone()))
        .merge(live_settings::routes(database.clone()))
}

fn game_routes(database: &Database) -> Router {
    players::routes(database.clone())
        .merge(runs::game_routes(database.clone()))
        .merge(territory::routes(database.clone()))
        .merge(bases::routes(database.clone()))
        .merge(trade_routes::routes(database.clone()))
}

pub async fn advance_game(database: &Database) -> Result<(), String> {
    game::advance(database)
        .await
        .map_err(|error| format!("the game did not advance: {error:?}"))
}

async fn health() -> &'static str {
    RUNNING_COMMIT
}

pub async fn invite_owner(database: &Database, name: &str) -> Result<String, String> {
    let create = async {
        let mut transaction = database.pool().await?.begin().await?;
        let token = admin::invite_owner(&mut transaction, name).await?;
        transaction.commit().await?;
        Ok(token)
    };
    create
        .await
        .map_err(|error: admin::AdminError| format!("no invite was made: {error:?}"))
}
