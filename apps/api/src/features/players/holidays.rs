use super::authentication::AuthenticatedPlayer;
use crate::{
    features::game,
    shared::{api_error::ApiError, database::Database, json_body::JsonBody},
};
use axum::{Json, extract::State, http::StatusCode};
use codename_run_api_contract::{ErrorCode, Holiday, PlayerId, StartHoliday};
use sqlx::PgConnection;

const DAYS_USED_THIS_YEAR: &str = "
    SELECT coalesce(sum(ceil(extract(epoch FROM
        least(ends_at, date_trunc('year', now()) + interval '1 year')
        - greatest(starts_at, date_trunc('year', now()))) / 86400)), 0)::bigint
    FROM holidays
    WHERE player_id = $1 AND ends_at > date_trunc('year', now())
";
const CURRENT_HOLIDAY: &str = "
    SELECT (extract(epoch FROM max(ends_at)) * 1000)::bigint
    FROM holidays WHERE player_id = $1 AND ends_at > now()
";
const START_HOLIDAY: &str =
    "INSERT INTO holidays (player_id, ends_at) VALUES ($1, now() + make_interval(days => $2))";
const END_HOLIDAY: &str =
    "UPDATE holidays SET ends_at = now() WHERE player_id = $1 AND ends_at > now()";
const PUSH_BACK_FADING: &str = "
    UPDATE hexes
    SET fades_at = least(
        hexes.fades_at + (ended.ends_at - ended.starts_at),
        now() + make_interval(days => $1)
    )
    FROM holidays ended
    WHERE ended.player_id = hexes.owner_id AND NOT ended.is_settled AND ended.ends_at <= now()
";
const MARK_SETTLED: &str =
    "UPDATE holidays SET is_settled = true WHERE NOT is_settled AND ends_at <= now()";

pub async fn read_holiday(
    connection: &mut PgConnection,
    player_id: PlayerId,
    days_per_year: i64,
) -> Result<Holiday, ApiError> {
    let used: i64 = sqlx::query_scalar(DAYS_USED_THIS_YEAR)
        .bind(player_id)
        .fetch_one(&mut *connection)
        .await?;
    let ends_at_ms: Option<i64> = sqlx::query_scalar(CURRENT_HOLIDAY)
        .bind(player_id)
        .fetch_one(connection)
        .await?;
    Ok(Holiday {
        ends_at_ms,
        days_left_this_year: (days_per_year - used).max(0),
    })
}

pub async fn start_holiday(
    State(database): State<Database>,
    AuthenticatedPlayer(player_id): AuthenticatedPlayer,
    JsonBody(wanted): JsonBody<StartHoliday>,
) -> Result<Json<Holiday>, ApiError> {
    let mut transaction = database.pool().await?.begin().await?;
    let rules = game::rules(&mut transaction).await?.holidays;
    if !rules.is_on {
        return Err(ApiError(ErrorCode::FeatureDisabled));
    }
    game::lock(&mut transaction).await?;
    let now = read_holiday(&mut transaction, player_id, rules.days_per_year).await?;
    if now.ends_at_ms.is_some() {
        return Err(ApiError(ErrorCode::TooEarly));
    }
    if wanted.days > now.days_left_this_year {
        return Err(ApiError(ErrorCode::NoHolidayLeft));
    }
    let days = i32::try_from(wanted.days)
        .ok()
        .filter(|days| *days > 0)
        .ok_or(ApiError(ErrorCode::InvalidRequest))?;
    sqlx::query(START_HOLIDAY)
        .bind(player_id)
        .bind(days)
        .execute(&mut *transaction)
        .await?;
    let started = read_holiday(&mut transaction, player_id, rules.days_per_year).await?;
    transaction.commit().await?;
    Ok(Json(started))
}

pub async fn end_holiday(
    State(database): State<Database>,
    AuthenticatedPlayer(player_id): AuthenticatedPlayer,
) -> Result<StatusCode, ApiError> {
    let mut transaction = database.pool().await?.begin().await?;
    let rules = game::rules(&mut transaction).await?;
    game::lock(&mut transaction).await?;
    sqlx::query(END_HOLIDAY)
        .bind(player_id)
        .execute(&mut *transaction)
        .await?;
    settle_ended(&mut transaction, rules.fading.days).await?;
    transaction.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn settle_ended(connection: &mut PgConnection, fade_days: i64) -> Result<(), ApiError> {
    let fade_days = i32::try_from(fade_days).map_err(ApiError::unavailable)?;
    sqlx::query(PUSH_BACK_FADING)
        .bind(fade_days)
        .execute(&mut *connection)
        .await?;
    sqlx::query(MARK_SETTLED).execute(connection).await?;
    Ok(())
}
