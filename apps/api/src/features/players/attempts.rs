use crate::shared::api_error::ApiError;
use codename_run_api_contract::ErrorCode;
use sqlx::PgExecutor;

const USE_ATTEMPT: &str = "
    INSERT INTO attempts (subject)
    SELECT $1
    WHERE (
        SELECT count(*) FROM attempts
        WHERE subject = $1 AND attempted_at > now() - make_interval(mins => $3)
    ) < $2
";
const FORGET_ATTEMPTS: &str = "DELETE FROM attempts WHERE subject = $1";
const FORGET_OLD_ATTEMPTS: &str =
    "DELETE FROM attempts WHERE attempted_at < now() - interval '2 days'";

#[derive(Clone, Copy)]
pub struct Limit {
    pub attempts: i64,
    pub minutes: i32,
}

pub async fn use_one(
    executor: impl PgExecutor<'_>,
    subject: &str,
    limit: Limit,
) -> Result<(), ApiError> {
    let used = sqlx::query(USE_ATTEMPT)
        .bind(subject)
        .bind(limit.attempts)
        .bind(limit.minutes)
        .execute(executor)
        .await?;
    if used.rows_affected() == 0 {
        return Err(ApiError(ErrorCode::TooManyAttempts));
    }
    Ok(())
}

pub async fn forget(executor: impl PgExecutor<'_>, subject: &str) -> Result<(), ApiError> {
    sqlx::query(FORGET_ATTEMPTS)
        .bind(subject)
        .execute(executor)
        .await?;
    Ok(())
}

pub async fn forget_old(executor: impl PgExecutor<'_>) -> Result<(), ApiError> {
    sqlx::query(FORGET_OLD_ATTEMPTS).execute(executor).await?;
    Ok(())
}
