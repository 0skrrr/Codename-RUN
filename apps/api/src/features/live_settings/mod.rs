mod app_config;
mod catalogs;
mod revisions;

pub use catalogs::{looks, setting_catalog, text_catalog};
pub use revisions::{NewRevision, PublishError, Revision, current_document, publish, read, recent};

use crate::shared::{api_error::ApiError, database::Database};
use axum::{Router, routing::get};
use codename_run_live_settings::{APP_CONFIG_PATH, LiveSettings, WATCH_CONFIG_PATH};
use sqlx::PgExecutor;

pub fn routes(database: Database) -> Router {
    Router::new()
        .route(APP_CONFIG_PATH, get(app_config::read_app_config))
        .route(WATCH_CONFIG_PATH, get(app_config::read_watch_config))
        .with_state(database)
}

pub async fn current(executor: impl PgExecutor<'_>) -> Result<LiveSettings, ApiError> {
    let (_, document) = current_document(executor).await?;
    Ok(LiveSettings::new(setting_catalog()?, &document))
}
