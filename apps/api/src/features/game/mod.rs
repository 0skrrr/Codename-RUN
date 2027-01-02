mod clock;

pub use clock::advance;

use crate::{features::live_settings, shared::api_error::ApiError};
use codename_run_game_rules::{GameRules, RULES_SECTION};
use sqlx::PgConnection;

const LOCK_GAME: &str = "SELECT version FROM game_state FOR UPDATE";
const READ_VERSION: &str = "SELECT version FROM game_state";
const MARK_CHANGED: &str = "UPDATE game_state SET version = version + 1";

pub async fn rules(connection: &mut PgConnection) -> Result<GameRules, ApiError> {
    live_settings::current(connection)
        .await?
        .section(RULES_SECTION)
        .map_err(ApiError::unavailable)
}

pub async fn lock(connection: &mut PgConnection) -> Result<(), ApiError> {
    sqlx::query(LOCK_GAME).execute(connection).await?;
    Ok(())
}

pub async fn version(connection: &mut PgConnection) -> Result<i64, ApiError> {
    Ok(sqlx::query_scalar(READ_VERSION)
        .fetch_one(connection)
        .await?)
}

pub async fn mark_changed(connection: &mut PgConnection) -> Result<(), ApiError> {
    sqlx::query(MARK_CHANGED).execute(connection).await?;
    Ok(())
}
