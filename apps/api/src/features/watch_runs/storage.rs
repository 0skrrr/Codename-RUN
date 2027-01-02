use crate::shared::api_error::ApiError;
use codename_run_api_contract::{ErrorCode, PlayerId, RunId};
use sqlx::PgPool;

const MAX_WAITING_PARTS_PER_PLAYER: i64 = 3000;

const DELETE_ABANDONED_PARTS: &str = "
    DELETE FROM watch_run_parts
    WHERE player_id = $1 AND received_at < now() - interval '7 days'
";
const COUNT_PARTS: &str = "SELECT count(*) FROM watch_run_parts WHERE player_id = $1";
const SAVE_PART: &str = "
    INSERT INTO watch_run_parts (player_id, run_id, part_index, track)
    VALUES ($1, $2, $3, $4)
    ON CONFLICT (player_id, run_id, part_index)
    DO UPDATE SET track = excluded.track, received_at = now()
";
const READ_PARTS: &str = "
    SELECT track FROM watch_run_parts
    WHERE player_id = $1 AND run_id = $2 AND part_index < $3
    ORDER BY part_index
";
const DELETE_PARTS: &str = "DELETE FROM watch_run_parts WHERE player_id = $1 AND run_id = $2";
const IS_STORED: &str = "SELECT EXISTS (SELECT 1 FROM runs WHERE player_id = $1 AND run_id = $2)";

pub async fn save_part(
    pool: &PgPool,
    player_id: PlayerId,
    run_id: RunId,
    part_index: i16,
    track: &[u8],
) -> Result<(), ApiError> {
    sqlx::query(DELETE_ABANDONED_PARTS)
        .bind(player_id)
        .execute(pool)
        .await?;
    let waiting_parts: i64 = sqlx::query_scalar(COUNT_PARTS)
        .bind(player_id)
        .fetch_one(pool)
        .await?;
    if waiting_parts >= MAX_WAITING_PARTS_PER_PLAYER {
        return Err(ApiError(ErrorCode::PlayerStorageFull));
    }
    sqlx::query(SAVE_PART)
        .bind(player_id)
        .bind(run_id)
        .bind(part_index)
        .bind(track)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn read_parts(
    pool: &PgPool,
    player_id: PlayerId,
    run_id: RunId,
    part_count: i16,
) -> Result<Vec<Vec<u8>>, ApiError> {
    let parts: Vec<Vec<u8>> = sqlx::query_scalar(READ_PARTS)
        .bind(player_id)
        .bind(run_id)
        .bind(part_count)
        .fetch_all(pool)
        .await?;
    if i16::try_from(parts.len()).is_ok_and(|found| found == part_count) {
        Ok(parts)
    } else {
        Err(ApiError(ErrorCode::RunPartsMissing))
    }
}

pub async fn delete_parts(
    pool: &PgPool,
    player_id: PlayerId,
    run_id: RunId,
) -> Result<(), ApiError> {
    sqlx::query(DELETE_PARTS)
        .bind(player_id)
        .bind(run_id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn is_run_stored(
    pool: &PgPool,
    player_id: PlayerId,
    run_id: RunId,
) -> Result<bool, ApiError> {
    Ok(sqlx::query_scalar(IS_STORED)
        .bind(player_id)
        .bind(run_id)
        .fetch_one(pool)
        .await?)
}
