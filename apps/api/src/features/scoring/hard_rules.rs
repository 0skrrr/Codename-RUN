use super::{reading::Recording, waiting::WaitingRun};
use crate::shared::api_error::ApiError;
use codename_run_api_contract::{Activity, FinishedRun, PlayerId, RunKind, RunReason};
use codename_run_game_rules::{GameRules, MS_PER_HOUR, MS_PER_SECOND};
use sqlx::PgConnection;

const CLOCK_TOLERANCE_MS: i64 = 5 * 60 * MS_PER_SECOND;

const IS_DUPLICATE: &str = "
    SELECT EXISTS (
        SELECT 1 FROM accepted_runs
        WHERE fingerprint = $3 AND player_id = $1 AND run_id <> $2
    )
";
const OVERLAPS: &str = "
    SELECT EXISTS (
        SELECT 1 FROM accepted_runs
        WHERE player_id = $1 AND run_id <> $2 AND started_at_ms < $4 AND finished_at_ms > $3
    )
";
const HAS_ACCOUNT: &str = "SELECT name IS NOT NULL FROM players WHERE id = $1";

pub async fn broken_rule(
    connection: &mut PgConnection,
    waiting: &WaitingRun,
    recording: &Recording,
    rules: &GameRules,
) -> Result<Option<RunReason>, ApiError> {
    if let Some(reason) = broken_by_recording(waiting, recording, rules) {
        return Ok(Some(reason));
    }
    if rules.runs.is_account_required && !has_account(connection, waiting.player_id).await? {
        return Ok(Some(RunReason::AccountRequired));
    }
    let is_duplicate: bool = sqlx::query_scalar(IS_DUPLICATE)
        .bind(waiting.player_id)
        .bind(waiting.run_id)
        .bind(&recording.fingerprint)
        .fetch_one(&mut *connection)
        .await?;
    if is_duplicate {
        return Ok(Some(RunReason::DuplicateTrack));
    }
    let overlaps: bool = sqlx::query_scalar(OVERLAPS)
        .bind(waiting.player_id)
        .bind(waiting.run_id)
        .bind(recording.run.started_at_ms)
        .bind(recording.run.finished_at_ms)
        .fetch_one(connection)
        .await?;
    Ok(overlaps.then_some(RunReason::OverlapsAnotherRun))
}

async fn has_account(connection: &mut PgConnection, player_id: PlayerId) -> Result<bool, ApiError> {
    Ok(sqlx::query_scalar(HAS_ACCOUNT)
        .bind(player_id)
        .fetch_one(connection)
        .await?)
}

fn broken_by_recording(
    waiting: &WaitingRun,
    recording: &Recording,
    rules: &GameRules,
) -> Option<RunReason> {
    let run = &recording.run;
    let track = &recording.track;
    let is_ride = run.activity.unwrap_or_default() == Activity::Ride;
    let is_trade = run.kind.unwrap_or_default() == RunKind::TradeRoute;
    let window_ms = rules.runs.upload_window_hours * MS_PER_HOUR;
    let is_too_fast = track.too_fast_percent() >= rules.anti_cheat.fast_percent_to_reject;
    let checks = [
        (
            !has_possible_times(run, waiting.uploaded_at_ms),
            RunReason::InvalidTimes,
        ),
        (
            waiting.uploaded_at_ms - run.finished_at_ms > window_ms,
            RunReason::TooLate,
        ),
        (is_ride && !rules.rides.is_on, RunReason::ActivityNotAllowed),
        (
            is_trade && !rules.trade.is_on,
            RunReason::ActivityNotAllowed,
        ),
        (track.stretches.is_empty(), RunReason::NoUsablePoints),
        (is_too_fast, RunReason::TooFast),
        (
            track.counted_distance_meters < rules.runs.min_distance_meters,
            RunReason::TooShort,
        ),
    ];
    checks
        .into_iter()
        .find_map(|(is_broken, reason)| is_broken.then_some(reason))
}

fn has_possible_times(run: &FinishedRun, uploaded_at_ms: i64) -> bool {
    let allowed = run.started_at_ms - CLOCK_TOLERANCE_MS..=run.finished_at_ms + CLOCK_TOLERANCE_MS;
    let points_fit = run
        .segments
        .iter()
        .flat_map(|segment| &segment.points)
        .all(|point| allowed.contains(&point.recorded_at_ms));
    points_fit && run.finished_at_ms <= uploaded_at_ms + CLOCK_TOLERANCE_MS
}
