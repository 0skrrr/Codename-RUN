use crate::{
    features::players::AuthenticatedPlayer,
    shared::{api_error::ApiError, database::Database},
};
use axum::{Json, extract::State, http::StatusCode};
use codename_run_api_contract::RunStart;

const FORGET_OLD_STARTS: &str = "
    DELETE FROM run_starts
    WHERE player_id = $1 AND issued_at < now() - interval '60 days'
";
const INSERT_START: &str = "INSERT INTO run_starts (player_id) VALUES ($1) RETURNING code";

pub async fn start_run(
    State(database): State<Database>,
    AuthenticatedPlayer(player_id): AuthenticatedPlayer,
) -> Result<(StatusCode, Json<RunStart>), ApiError> {
    let pool = database.pool().await?;
    sqlx::query(FORGET_OLD_STARTS)
        .bind(player_id)
        .execute(pool)
        .await?;
    let start_code = sqlx::query_scalar(INSERT_START)
        .bind(player_id)
        .fetch_one(pool)
        .await?;
    Ok((StatusCode::CREATED, Json(RunStart { start_code })))
}
