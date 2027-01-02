use crate::{
    features::scoring::ResultRow,
    shared::{
        api_error::ApiError,
        text_codes::{from_text, to_text},
    },
};
use axum::body::Bytes;
use codename_run_api_contract::{
    ErrorCode, FinishedRun, PlayerId, RunCursor, RunId, RunList, RunSummary,
};
use sqlx::{FromRow, PgPool, PgTransaction};

const RUNS_PER_PAGE: usize = 50;
const MAX_STORED_BYTES_PER_PLAYER: i64 = 1024 * 1024 * 1024;

const LOCK_PLAYER: &str = "SELECT id FROM players WHERE id = $1 FOR UPDATE";
const IS_DELETED: &str =
    "SELECT EXISTS (SELECT 1 FROM deleted_runs WHERE player_id = $1 AND run_id = $2)";
const READ_RECORDING: &str =
    "SELECT original_recording FROM runs WHERE player_id = $1 AND run_id = $2";
const STORED_BYTES: &str = "
    SELECT coalesce(sum(octet_length(original_recording)), 0)::bigint
    FROM runs WHERE player_id = $1
";
const INSERT_RUN: &str = "
    INSERT INTO runs (
        player_id, run_id, platform, app_version,
        started_at_ms, finished_at_ms, point_count, original_recording
    ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
";
const EXPECT_RESULT: &str = "INSERT INTO run_results (player_id, run_id) VALUES ($1, $2)";
const LIST_RUNS: &str = "
    SELECT runs.run_id, platform, app_version, started_at_ms, finished_at_ms, point_count,
        (extract(epoch FROM uploaded_at) * 1000)::bigint AS uploaded_at_ms, run_results.*
    FROM runs JOIN run_results USING (player_id, run_id)
    WHERE player_id = $1
        AND ($2::bigint IS NULL OR (runs.started_at_ms, runs.run_id) < ($2, $3))
    ORDER BY runs.started_at_ms DESC, runs.run_id DESC
    LIMIT $4
";
const DELETE_RUN: &str = "DELETE FROM runs WHERE player_id = $1 AND run_id = $2";
const REMEMBER_DELETION: &str = "INSERT INTO deleted_runs (player_id, run_id) VALUES ($1, $2)";

pub struct NewRun {
    pub run: FinishedRun,
    pub recording: Bytes,
}

pub enum Upload {
    Stored,
    AlreadyStored,
}

pub async fn save(
    pool: &PgPool,
    player_id: PlayerId,
    run_id: RunId,
    new_run: &NewRun,
) -> Result<Upload, ApiError> {
    let mut transaction = begin_for_player(pool, player_id).await?;
    if is_deleted(&mut transaction, player_id, run_id).await? {
        return Err(ApiError(ErrorCode::RunDeleted));
    }
    let stored: Option<Vec<u8>> = sqlx::query_scalar(READ_RECORDING)
        .bind(player_id)
        .bind(run_id)
        .fetch_optional(&mut *transaction)
        .await?;
    if let Some(stored) = stored {
        return if new_run.is_same_as(&stored) {
            Ok(Upload::AlreadyStored)
        } else {
            Err(ApiError(ErrorCode::RunConflict))
        };
    }
    check_free_space(&mut transaction, player_id, new_run.recording.len()).await?;
    insert(&mut transaction, player_id, run_id, new_run).await?;
    transaction.commit().await?;
    Ok(Upload::Stored)
}

impl NewRun {
    fn is_same_as(&self, stored: &[u8]) -> bool {
        stored == self.recording
            || serde_json::from_slice::<FinishedRun>(stored).is_ok_and(|run| run == self.run)
    }
}

async fn begin_for_player(
    pool: &PgPool,
    player_id: PlayerId,
) -> Result<PgTransaction<'static>, ApiError> {
    let mut transaction = pool.begin().await?;
    sqlx::query(LOCK_PLAYER)
        .bind(player_id)
        .execute(&mut *transaction)
        .await?;
    Ok(transaction)
}

async fn is_deleted(
    transaction: &mut PgTransaction<'_>,
    player_id: PlayerId,
    run_id: RunId,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(IS_DELETED)
        .bind(player_id)
        .bind(run_id)
        .fetch_one(&mut **transaction)
        .await
}

async fn check_free_space(
    transaction: &mut PgTransaction<'_>,
    player_id: PlayerId,
    new_bytes: usize,
) -> Result<(), ApiError> {
    let stored_bytes: i64 = sqlx::query_scalar(STORED_BYTES)
        .bind(player_id)
        .fetch_one(&mut **transaction)
        .await?;
    let free_bytes = MAX_STORED_BYTES_PER_PLAYER - stored_bytes;
    if i64::try_from(new_bytes).is_ok_and(|new_bytes| new_bytes <= free_bytes) {
        Ok(())
    } else {
        Err(ApiError(ErrorCode::PlayerStorageFull))
    }
}

async fn insert(
    transaction: &mut PgTransaction<'_>,
    player_id: PlayerId,
    run_id: RunId,
    NewRun { run, recording }: &NewRun,
) -> Result<(), ApiError> {
    let point_count = i32::try_from(run.point_count()).map_err(ApiError::unavailable)?;
    sqlx::query(INSERT_RUN)
        .bind(player_id)
        .bind(run_id)
        .bind(to_text(run.platform)?)
        .bind(run.app_version.to_string())
        .bind(run.started_at_ms)
        .bind(run.finished_at_ms)
        .bind(point_count)
        .bind(recording.as_ref())
        .execute(&mut **transaction)
        .await?;
    sqlx::query(EXPECT_RESULT)
        .bind(player_id)
        .bind(run_id)
        .execute(&mut **transaction)
        .await?;
    Ok(())
}

pub async fn read(pool: &PgPool, player_id: PlayerId, run_id: RunId) -> Result<Vec<u8>, ApiError> {
    sqlx::query_scalar(READ_RECORDING)
        .bind(player_id)
        .bind(run_id)
        .fetch_optional(pool)
        .await?
        .ok_or(ApiError(ErrorCode::RunNotFound))
}

pub async fn delete(pool: &PgPool, player_id: PlayerId, run_id: RunId) -> Result<(), ApiError> {
    let mut transaction = begin_for_player(pool, player_id).await?;
    if is_deleted(&mut transaction, player_id, run_id).await? {
        return Ok(());
    }
    let deleted = sqlx::query(DELETE_RUN)
        .bind(player_id)
        .bind(run_id)
        .execute(&mut *transaction)
        .await?;
    if deleted.rows_affected() == 0 {
        return Err(ApiError(ErrorCode::RunNotFound));
    }
    sqlx::query(REMEMBER_DELETION)
        .bind(player_id)
        .bind(run_id)
        .execute(&mut *transaction)
        .await?;
    transaction.commit().await?;
    Ok(())
}

pub async fn list(
    pool: &PgPool,
    player_id: PlayerId,
    before: Option<RunCursor>,
) -> Result<RunList, ApiError> {
    let mut rows: Vec<RunRow> = sqlx::query_as(LIST_RUNS)
        .bind(player_id)
        .bind(before.map(|cursor| cursor.started_at_ms))
        .bind(before.map(|cursor| cursor.run_id))
        .bind(i64::try_from(RUNS_PER_PAGE + 1).map_err(ApiError::unavailable)?)
        .fetch_all(pool)
        .await?;
    let has_more = rows.len() > RUNS_PER_PAGE;
    rows.truncate(RUNS_PER_PAGE);
    let next = rows.last().filter(|_| has_more).map(|last_run| RunCursor {
        started_at_ms: last_run.started_at_ms,
        run_id: last_run.run_id,
    });
    let runs = rows
        .into_iter()
        .map(RunSummary::try_from)
        .collect::<Result<_, _>>()?;
    Ok(RunList { runs, next })
}

#[derive(FromRow)]
struct RunRow {
    run_id: RunId,
    platform: String,
    app_version: String,
    started_at_ms: i64,
    finished_at_ms: i64,
    point_count: i32,
    uploaded_at_ms: i64,
    #[sqlx(flatten)]
    result: ResultRow,
}

impl TryFrom<RunRow> for RunSummary {
    type Error = ApiError;

    fn try_from(row: RunRow) -> Result<Self, Self::Error> {
        Ok(Self {
            run_id: row.run_id,
            platform: from_text(row.platform)?,
            app_version: from_text(row.app_version)?,
            started_at_ms: row.started_at_ms,
            finished_at_ms: row.finished_at_ms,
            point_count: row.point_count.try_into().map_err(ApiError::unavailable)?,
            uploaded_at_ms: row.uploaded_at_ms,
            result: Some(row.result.try_into()?),
        })
    }
}
