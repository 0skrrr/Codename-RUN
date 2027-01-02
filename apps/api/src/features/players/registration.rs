use super::token::{self, Device};
use crate::shared::{api_error::ApiError, database::Database};
use axum::{Json, extract::State, http::StatusCode};
use codename_run_api_contract::{PlayerId, RegisteredPlayer};

pub async fn register_player(
    State(database): State<Database>,
) -> Result<(StatusCode, Json<RegisteredPlayer>), ApiError> {
    let mut transaction = database.pool().await?.begin().await?;
    let player_id = PlayerId::new_v4();
    sqlx::query("INSERT INTO players (id) VALUES ($1)")
        .bind(player_id)
        .execute(&mut *transaction)
        .await?;
    let token = token::issue(&mut *transaction, player_id, Device::App).await?;
    transaction.commit().await?;
    let player = RegisteredPlayer {
        player_id,
        token: token.0,
    };
    Ok((StatusCode::CREATED, Json(player)))
}
