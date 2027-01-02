use super::{
    attempts::{self, Limit},
    authentication::AuthenticatedPlayer,
};
use crate::shared::{
    api_error::ApiError, database::Database, json_body::JsonBody, text_codes::to_text,
};
use axum::{extract::State, http::StatusCode};
use codename_run_api_contract::{ErrorCode, ReportPlayer};

const REPORT_LIMIT: Limit = Limit {
    attempts: 10,
    minutes: 24 * 60,
};

const INSERT_REPORT: &str = "
    INSERT INTO player_reports (player_id, reporter_id, reason)
    SELECT id, $2, $3 FROM players WHERE id = $1
    ON CONFLICT DO NOTHING
";

pub async fn report_player(
    State(database): State<Database>,
    AuthenticatedPlayer(reporter_id): AuthenticatedPlayer,
    JsonBody(report): JsonBody<ReportPlayer>,
) -> Result<StatusCode, ApiError> {
    if report.player_id == reporter_id {
        return Err(ApiError(ErrorCode::InvalidRequest));
    }
    let pool = database.pool().await?;
    attempts::use_one(pool, &format!("report:{reporter_id}"), REPORT_LIMIT).await?;
    sqlx::query(INSERT_REPORT)
        .bind(report.player_id)
        .bind(reporter_id)
        .bind(to_text(report.reason)?)
        .execute(pool)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}
