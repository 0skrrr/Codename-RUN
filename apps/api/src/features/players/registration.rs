use super::token::PlayerToken;
use crate::shared::{api_error::ApiError, database::Database};
use axum::{Json, extract::State, http::StatusCode};
use codename_run_api_contract::{PlayerId, RegisteredPlayer};

pub async fn register_player(
    State(database): State<Database>,
) -> Result<(StatusCode, Json<RegisteredPlayer>), ApiError> {
    let pool = database.pool().await?;
    let player_id = PlayerId::new_v4();
    let token = PlayerToken::generate().map_err(ApiError::unavailable)?;
    sqlx::query("INSERT INTO players (id, token_hash) VALUES ($1, $2)")
        .bind(player_id)
        .bind(token.hash())
        .execute(pool)
        .await?;
    let player = RegisteredPlayer {
        player_id,
        token: token.into_text(),
    };
    Ok((StatusCode::CREATED, Json(player)))
}
