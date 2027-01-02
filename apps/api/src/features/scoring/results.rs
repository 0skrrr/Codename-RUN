use super::{reading::Recording, waiting::WaitingRun};
use crate::{
    features::territory::HexCounts,
    shared::{
        api_error::ApiError,
        positions::to_point,
        text_codes::{from_text, to_text},
    },
};
use codename_run_api_contract::{
    ErrorCode, PlayerId, RunId, RunReason, RunResult, RunStatus, Signal,
};
use codename_run_game_rules::{GameRules, total_points};
use sqlx::{FromRow, PgConnection, PgPool, types::Json};
use uuid::Uuid;

const REMEMBER_ACCEPTED: &str = "
    INSERT INTO accepted_runs (player_id, run_id, fingerprint, started_at_ms, finished_at_ms)
    VALUES ($1, $2, $3, $4, $5)
    ON CONFLICT DO NOTHING
";
const SAVE_RESULT: &str = "
    UPDATE run_results SET
        status = $3, reason = $4, activity = $5, kind = $6,
        distance_meters = $7, counted_distance_meters = $8, average_kmh = $9,
        claimed_hexes = $10, loop_hexes = $11, taken_hexes = $12,
        strengthened_hexes = $13, weakened_hexes = $14, started_hexes = $15,
        visited_points = $16, strengthened_route_hexes = $17, trade_route_id = $18,
        suspicion_points = $19, signals = $20, rules = $21,
        start_position = $22, end_position = $23,
        path_latitudes = $24, path_longitudes = $25, scored_at = now()
    WHERE player_id = $1 AND run_id = $2
";
const READ_RESULT: &str = "SELECT * FROM run_results WHERE player_id = $1 AND run_id = $2";

#[derive(Default)]
pub struct Rewards {
    pub hexes: HexCounts,
    pub visited_points: i32,
    pub trade_route_id: Option<Uuid>,
    pub strengthened_route_hexes: i32,
}

#[derive(Debug, FromRow)]
pub struct ResultRow {
    status: String,
    reason: Option<String>,
    distance_meters: f64,
    counted_distance_meters: f64,
    claimed_hexes: i32,
    loop_hexes: i32,
    taken_hexes: i32,
    strengthened_hexes: i32,
    weakened_hexes: i32,
    started_hexes: i32,
    visited_points: i32,
    trade_route_id: Option<Uuid>,
    strengthened_route_hexes: i32,
}

#[derive(Debug, FromRow)]
pub struct SignalRow {
    pub signals: Json<Vec<Signal>>,
    pub suspicion_points: i64,
}

impl TryFrom<ResultRow> for RunResult {
    type Error = ApiError;

    fn try_from(row: ResultRow) -> Result<Self, Self::Error> {
        Ok(Self {
            status: from_text(row.status)?,
            reason: row.reason.map(from_text).transpose()?,
            distance_meters: row.distance_meters,
            counted_distance_meters: row.counted_distance_meters,
            claimed_hexes: row.claimed_hexes,
            loop_hexes: row.loop_hexes,
            taken_hexes: row.taken_hexes,
            strengthened_hexes: row.strengthened_hexes,
            weakened_hexes: row.weakened_hexes,
            started_hexes: row.started_hexes,
            visited_points: row.visited_points,
            trade_route_id: row.trade_route_id,
            strengthened_route_hexes: row.strengthened_route_hexes,
        })
    }
}

pub async fn read_result(
    pool: &PgPool,
    player_id: PlayerId,
    run_id: RunId,
) -> Result<RunResult, ApiError> {
    let row: ResultRow = sqlx::query_as(READ_RESULT)
        .bind(player_id)
        .bind(run_id)
        .fetch_optional(pool)
        .await?
        .ok_or(ApiError(ErrorCode::RunNotFound))?;
    row.try_into()
}

pub async fn remember_accepted(
    connection: &mut PgConnection,
    waiting: &WaitingRun,
    recording: &Recording,
) -> Result<(), ApiError> {
    sqlx::query(REMEMBER_ACCEPTED)
        .bind(waiting.player_id)
        .bind(waiting.run_id)
        .bind(&recording.fingerprint)
        .bind(recording.run.started_at_ms)
        .bind(recording.run.finished_at_ms)
        .execute(connection)
        .await?;
    Ok(())
}

pub async fn save(
    connection: &mut PgConnection,
    waiting: &WaitingRun,
    recording: &Recording,
    rules: &GameRules,
    signals: &[Signal],
    outcome: Result<Rewards, (RunStatus, RunReason)>,
) -> Result<(), ApiError> {
    let (status, reason, rewards) = match outcome {
        Ok(rewards) => (RunStatus::Counted, None, rewards),
        Err((status, reason)) => (status, Some(reason), Rewards::default()),
    };
    let track = &recording.track;
    let (latitudes, longitudes): (Vec<f64>, Vec<f64>) = recording
        .timed_path
        .0
        .iter()
        .map(|position| (position.lat(), position.lng()))
        .unzip();
    sqlx::query(SAVE_RESULT)
        .bind(waiting.player_id)
        .bind(waiting.run_id)
        .bind(to_text(status)?)
        .bind(reason.map(to_text).transpose()?)
        .bind(to_text(recording.run.activity.unwrap_or_default())?)
        .bind(to_text(recording.run.kind.unwrap_or_default())?)
        .bind(track.distance_meters)
        .bind(track.counted_distance_meters)
        .bind(track.average_kmh())
        .bind(rewards.hexes.claimed)
        .bind(rewards.hexes.inside_loops)
        .bind(rewards.hexes.taken)
        .bind(rewards.hexes.strengthened)
        .bind(rewards.hexes.weakened)
        .bind(rewards.hexes.started)
        .bind(rewards.visited_points)
        .bind(rewards.strengthened_route_hexes)
        .bind(rewards.trade_route_id)
        .bind(total_points(signals))
        .bind(Json(signals))
        .bind(Json(rules))
        .bind(track.first().map(|fix| to_point(fix.position)))
        .bind(track.last().map(|fix| to_point(fix.position)))
        .bind(latitudes)
        .bind(longitudes)
        .execute(connection)
        .await?;
    Ok(())
}
