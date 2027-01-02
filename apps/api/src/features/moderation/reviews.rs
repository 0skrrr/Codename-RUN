use crate::{
    features::{game, scoring, scoring::SignalRow, territory, trade_routes},
    shared::{
        api_error::ApiError,
        text_codes::{from_text, to_text},
    },
};
use codename_run_api_contract::{
    ErrorCode, FinishedRun, HeldRun, HeldRunDetail, HeldRunList, PlayerId, ReviewDecision,
    ReviewPoint, RunId, RunReason,
};
use sqlx::{FromRow, PgConnection};
use uuid::Uuid;

pub const HELD_RUNS_PER_PAGE: i64 = 30;

const MAX_REVIEW_POINTS: usize = 1000;

const READ_HELD: &str = "
    SELECT result.player_id, result.run_id, result.activity, result.kind,
        result.distance_meters, result.suspicion_points, result.signals,
        players.number AS player_number, players.name AS player_name,
        runs.started_at_ms, runs.finished_at_ms,
        (extract(epoch FROM runs.uploaded_at) * 1000)::bigint AS uploaded_at_ms
    FROM run_results result
    JOIN runs USING (player_id, run_id)
    JOIN players ON players.id = result.player_id
    WHERE result.status = 'held'
        AND ($1::uuid IS NULL OR (result.player_id = $1 AND result.run_id = $2))
    ORDER BY result.upload_number
    LIMIT $3 OFFSET $4
";
const COUNT_HELD: &str = "SELECT count(*) FROM run_results WHERE status = 'held'";
const READ_RECORDING: &str =
    "SELECT original_recording FROM runs WHERE player_id = $1 AND run_id = $2";
const READ_STATUS: &str = "SELECT status FROM run_results WHERE player_id = $1 AND run_id = $2";
const APPROVE: &str = "
    UPDATE run_results SET status = 'processing', is_approved = true, failed_attempts = 0
    WHERE player_id = $1 AND run_id = $2
";
const REJECT: &str = "
    UPDATE run_results SET status = 'rejected', reason = $3, scored_at = now()
    WHERE player_id = $1 AND run_id = $2
    RETURNING trade_route_id
";

#[derive(FromRow)]
struct HeldRow {
    player_id: PlayerId,
    player_number: i32,
    player_name: Option<String>,
    run_id: RunId,
    activity: String,
    kind: String,
    started_at_ms: i64,
    finished_at_ms: i64,
    uploaded_at_ms: i64,
    distance_meters: f64,
    #[sqlx(flatten)]
    suspicion: SignalRow,
}

impl TryFrom<HeldRow> for HeldRun {
    type Error = ApiError;

    fn try_from(row: HeldRow) -> Result<Self, Self::Error> {
        Ok(Self {
            player_id: row.player_id,
            player_number: row.player_number,
            player_name: row.player_name,
            run_id: row.run_id,
            activity: from_text(row.activity)?,
            kind: from_text(row.kind)?,
            started_at_ms: row.started_at_ms,
            finished_at_ms: row.finished_at_ms,
            uploaded_at_ms: row.uploaded_at_ms,
            distance_meters: row.distance_meters,
            suspicion_points: row.suspicion.suspicion_points,
            signals: row.suspicion.signals.0,
        })
    }
}

pub async fn list_held_runs(
    connection: &mut PgConnection,
    offset: i64,
) -> Result<HeldRunList, ApiError> {
    let total = sqlx::query_scalar(COUNT_HELD)
        .fetch_one(&mut *connection)
        .await?;
    let runs = read_held(connection, None, offset).await?;
    Ok(HeldRunList { runs, total })
}

pub async fn read_held_run(
    connection: &mut PgConnection,
    player_id: PlayerId,
    run_id: RunId,
) -> Result<HeldRunDetail, ApiError> {
    let run = read_held(connection, Some((player_id, run_id)), 0)
        .await?
        .pop()
        .ok_or(ApiError(ErrorCode::RunNotFound))?;
    let recording: Vec<u8> = sqlx::query_scalar(READ_RECORDING)
        .bind(player_id)
        .bind(run_id)
        .fetch_one(connection)
        .await?;
    let recording = serde_json::from_slice(&recording).map_err(ApiError::unavailable)?;
    Ok(HeldRunDetail {
        run,
        points: points_for_map(&recording),
    })
}

async fn read_held(
    connection: &mut PgConnection,
    only: Option<(PlayerId, RunId)>,
    offset: i64,
) -> Result<Vec<HeldRun>, ApiError> {
    let rows: Vec<HeldRow> = sqlx::query_as(READ_HELD)
        .bind(only.map(|(player_id, _)| player_id))
        .bind(only.map(|(_, run_id)| run_id))
        .bind(HELD_RUNS_PER_PAGE)
        .bind(offset.max(0))
        .fetch_all(connection)
        .await?;
    rows.into_iter().map(HeldRun::try_from).collect()
}

fn points_for_map(run: &FinishedRun) -> Vec<ReviewPoint> {
    let step = run.point_count().div_ceil(MAX_REVIEW_POINTS).max(1);
    run.segments
        .iter()
        .flat_map(|segment| segment.points.iter().step_by(step).enumerate())
        .map(|(index, point)| ReviewPoint {
            at_ms: point.recorded_at_ms,
            latitude: point.latitude,
            longitude: point.longitude,
            starts_segment: index == 0,
            is_mock: point.is_mock,
        })
        .collect()
}

pub async fn decide_held_run(
    connection: &mut PgConnection,
    player_id: PlayerId,
    run_id: RunId,
    decision: ReviewDecision,
) -> Result<(), ApiError> {
    game::lock(connection).await?;
    must_have_status(connection, player_id, run_id, "held").await?;
    match decision {
        ReviewDecision::Approve => {
            sqlx::query(APPROVE)
                .bind(player_id)
                .bind(run_id)
                .execute(&mut *connection)
                .await?;
            scoring::score_waiting_run(connection, player_id, run_id).await
        }
        ReviewDecision::Reject => {
            reject(connection, player_id, run_id, RunReason::ReviewRejected).await?;
            Ok(())
        }
    }
}

pub async fn revoke_run(
    connection: &mut PgConnection,
    player_id: PlayerId,
    run_id: RunId,
) -> Result<(), ApiError> {
    game::lock(connection).await?;
    must_have_status(connection, player_id, run_id, "counted").await?;
    territory::restore_before(connection, player_id, run_id).await?;
    let route_id = reject(connection, player_id, run_id, RunReason::Revoked).await?;
    if let Some(route_id) = route_id {
        trade_routes::close_route(connection, route_id).await?;
    }
    game::mark_changed(connection).await
}

async fn must_have_status(
    connection: &mut PgConnection,
    player_id: PlayerId,
    run_id: RunId,
    expected: &str,
) -> Result<(), ApiError> {
    let status: String = sqlx::query_scalar(READ_STATUS)
        .bind(player_id)
        .bind(run_id)
        .fetch_optional(connection)
        .await?
        .ok_or(ApiError(ErrorCode::RunNotFound))?;
    if status != expected {
        return Err(ApiError(ErrorCode::AlreadyDecided));
    }
    Ok(())
}

async fn reject(
    connection: &mut PgConnection,
    player_id: PlayerId,
    run_id: RunId,
    reason: RunReason,
) -> Result<Option<Uuid>, ApiError> {
    Ok(sqlx::query_scalar(REJECT)
        .bind(player_id)
        .bind(run_id)
        .bind(to_text(reason)?)
        .fetch_one(connection)
        .await?)
}
