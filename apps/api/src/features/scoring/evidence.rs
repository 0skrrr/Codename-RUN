use super::{reading::Recording, waiting::WaitingRun};
use crate::shared::{
    api_error::ApiError,
    positions::{box_around, from_point},
    text_codes::to_text,
};
use codename_run_api_contract::{Platform, PlayerId, RunId, Signal, SignalCode};
use codename_run_game_rules::{
    GameRules, MS_PER_SECOND, SignalPoints, TimedPath, Travel, is_possible_travel,
    is_same_recording,
};
use h3o::LatLng;
use sqlx::{FromRow, PgConnection, postgres::types::PgPoint};
use uuid::Uuid;

const SIMILAR_START_METERS: f64 = 1000.0;
const SAME_TIME_MS: i64 = 10 * 60 * MS_PER_SECOND;
const MIN_RUNS_TO_COMPARE: i64 = 5;
const SUDDEN_IMPROVEMENT: f64 = 1.5;
const MIN_IMPROVEMENT_METERS: f64 = 3000.0;
const REPEATED_REJECTIONS: i64 = 3;

const RUN_BEFORE: &str = "
    SELECT result.run_id, result.end_position AS position, accepted.finished_at_ms AS at_ms
    FROM accepted_runs accepted JOIN run_results result USING (player_id, run_id)
    WHERE accepted.player_id = $1 AND accepted.run_id <> $2 AND accepted.finished_at_ms <= $3
        AND result.end_position IS NOT NULL
    ORDER BY accepted.finished_at_ms DESC LIMIT 1
";
const RUN_AFTER: &str = "
    SELECT result.run_id, result.start_position AS position, accepted.started_at_ms AS at_ms
    FROM accepted_runs accepted JOIN run_results result USING (player_id, run_id)
    WHERE accepted.player_id = $1 AND accepted.run_id <> $2 AND accepted.started_at_ms >= $3
        AND result.start_position IS NOT NULL
    ORDER BY accepted.started_at_ms LIMIT 1
";
const RUNS_FROM_NEARBY: &str = "
    SELECT result.player_id, result.run_id, runs.started_at_ms,
        result.path_latitudes, result.path_longitudes
    FROM run_results result JOIN runs USING (player_id, run_id)
    WHERE result.start_position <@ $3 AND (result.player_id, result.run_id) <> ($1, $2)
    ORDER BY result.upload_number DESC LIMIT 200
";
const COPY_OF_OTHERS: &str = "
    SELECT player_id, run_id FROM accepted_runs
    WHERE fingerprint = $2 AND player_id <> $1
    ORDER BY started_at_ms LIMIT 1
";
const PACE_HISTORY: &str = "
    SELECT count(*), coalesce(max(average_kmh), 0) FROM run_results
    WHERE player_id = $1 AND run_id <> $2 AND activity = $3 AND status = 'counted'
        AND counted_distance_meters >= $4
";
const COUNT_REJECTIONS: &str = "
    SELECT count(*) FROM run_results
    WHERE player_id = $1 AND run_id <> $2 AND scored_at > now() - interval '30 days'
        AND reason IN ('reviewRejected', 'revoked', 'duplicateTrack', 'tooFast')
";
const USE_START_CODE: &str = "
    UPDATE run_starts SET used_at = coalesce(used_at, now()), used_by_run = $2
    WHERE code = $3 AND player_id = $1 AND (used_by_run IS NULL OR used_by_run = $2)
        AND issued_at <= to_timestamp($4 / 1000.0)
    RETURNING code
";

#[derive(FromRow)]
struct OtherRun {
    run_id: RunId,
    position: PgPoint,
    at_ms: i64,
}

#[derive(FromRow)]
struct NearbyRun {
    player_id: PlayerId,
    run_id: RunId,
    started_at_ms: i64,
    path_latitudes: Vec<f64>,
    path_longitudes: Vec<f64>,
}

impl NearbyRun {
    fn timed_path(&self) -> TimedPath {
        TimedPath(
            self.path_latitudes
                .iter()
                .zip(&self.path_longitudes)
                .filter_map(|(latitude, longitude)| LatLng::new(*latitude, *longitude).ok())
                .collect(),
        )
    }
}

pub async fn signals_from_history(
    connection: &mut PgConnection,
    waiting: &WaitingRun,
    recording: &Recording,
    rules: &GameRules,
) -> Result<Vec<Signal>, ApiError> {
    let mut signals = impossible_travels(connection, waiting, recording, rules).await?;
    let points = &rules.anti_cheat.points;
    let copied = copied_run(connection, waiting, recording, points).await?;
    let has_copied = copied.is_some();
    signals.extend(copied);
    if !has_copied {
        signals.extend(similar_runs(connection, waiting, recording, points).await?);
    }
    signals.extend(sudden_improvement(connection, waiting, recording, points).await?);
    signals.extend(repeated_rejections(connection, waiting, points).await?);
    signals.extend(missing_start_code(connection, waiting, recording, points).await?);
    Ok(signals)
}

fn signal(code: SignalCode, points: i64, value: f64) -> Signal {
    Signal {
        code,
        points,
        value,
        other_player_id: None,
        other_run_id: None,
    }
}

async fn impossible_travels(
    connection: &mut PgConnection,
    waiting: &WaitingRun,
    recording: &Recording,
    rules: &GameRules,
) -> Result<Vec<Signal>, ApiError> {
    let (Some(first), Some(last)) = (recording.track.first(), recording.track.last()) else {
        return Ok(Vec::new());
    };
    let mut signals = Vec::new();
    let directions = [
        (RUN_BEFORE, recording.run.started_at_ms, first.position),
        (RUN_AFTER, recording.run.finished_at_ms, last.position),
    ];
    for (search, at_ms, position) in directions {
        let other: Option<OtherRun> = sqlx::query_as(search)
            .bind(waiting.player_id)
            .bind(waiting.run_id)
            .bind(at_ms)
            .fetch_optional(&mut *connection)
            .await?;
        let Some(other) = other else { continue };
        let travel = Travel {
            from: from_point(&other.position)?,
            to: position,
            duration_ms: (at_ms - other.at_ms).abs(),
        };
        if !is_possible_travel(&travel, &rules.anti_cheat) {
            let points = rules.anti_cheat.points.impossible_travel;
            signals.push(Signal {
                other_player_id: Some(waiting.player_id),
                other_run_id: Some(other.run_id),
                ..signal(SignalCode::ImpossibleTravel, points, travel.kmh())
            });
        }
    }
    Ok(signals)
}

async fn copied_run(
    connection: &mut PgConnection,
    waiting: &WaitingRun,
    recording: &Recording,
    points: &SignalPoints,
) -> Result<Option<Signal>, ApiError> {
    let original: Option<(PlayerId, RunId)> = sqlx::query_as(COPY_OF_OTHERS)
        .bind(waiting.player_id)
        .bind(&recording.fingerprint)
        .fetch_optional(connection)
        .await?;
    Ok(original.map(|(player_id, run_id)| Signal {
        other_player_id: Some(player_id),
        other_run_id: Some(run_id),
        ..signal(SignalCode::SimilarTrack, points.similar_track, 0.0)
    }))
}

async fn similar_runs(
    connection: &mut PgConnection,
    waiting: &WaitingRun,
    recording: &Recording,
    points: &SignalPoints,
) -> Result<Vec<Signal>, ApiError> {
    let Some(first) = recording.track.first() else {
        return Ok(Vec::new());
    };
    let nearby: Vec<NearbyRun> = sqlx::query_as(RUNS_FROM_NEARBY)
        .bind(waiting.player_id)
        .bind(waiting.run_id)
        .bind(box_around(first.position, SIMILAR_START_METERS))
        .fetch_all(connection)
        .await?;
    Ok(nearby
        .iter()
        .filter(|other| is_same_recording(&recording.timed_path, &other.timed_path()))
        .map(|other| {
            let apart_ms = (other.started_at_ms - recording.run.started_at_ms).abs();
            let (code, points) = if apart_ms <= SAME_TIME_MS {
                (SignalCode::MovedTogether, points.moved_together)
            } else {
                (SignalCode::SimilarTrack, points.similar_track)
            };
            Signal {
                other_player_id: Some(other.player_id),
                other_run_id: Some(other.run_id),
                ..signal(code, points, (apart_ms / MS_PER_SECOND) as f64)
            }
        })
        .collect())
}

async fn sudden_improvement(
    connection: &mut PgConnection,
    waiting: &WaitingRun,
    recording: &Recording,
    points: &SignalPoints,
) -> Result<Option<Signal>, ApiError> {
    if recording.track.distance_meters < MIN_IMPROVEMENT_METERS {
        return Ok(None);
    }
    let (runs, best_kmh): (i64, f64) = sqlx::query_as(PACE_HISTORY)
        .bind(waiting.player_id)
        .bind(waiting.run_id)
        .bind(to_text(recording.run.activity.unwrap_or_default())?)
        .bind(MIN_IMPROVEMENT_METERS)
        .fetch_one(connection)
        .await?;
    let gain = recording.track.average_kmh() / best_kmh.max(1.0);
    let is_sudden = runs >= MIN_RUNS_TO_COMPARE && gain >= SUDDEN_IMPROVEMENT;
    Ok(is_sudden.then(|| {
        signal(
            SignalCode::SuddenImprovement,
            points.sudden_improvement,
            gain,
        )
    }))
}

async fn repeated_rejections(
    connection: &mut PgConnection,
    waiting: &WaitingRun,
    points: &SignalPoints,
) -> Result<Option<Signal>, ApiError> {
    let rejections: i64 = sqlx::query_scalar(COUNT_REJECTIONS)
        .bind(waiting.player_id)
        .bind(waiting.run_id)
        .fetch_one(connection)
        .await?;
    let points = points.repeated_rejections;
    Ok((rejections >= REPEATED_REJECTIONS)
        .then(|| signal(SignalCode::RepeatedRejections, points, rejections as f64)))
}

async fn missing_start_code(
    connection: &mut PgConnection,
    waiting: &WaitingRun,
    recording: &Recording,
    points: &SignalPoints,
) -> Result<Option<Signal>, ApiError> {
    if recording.run.platform == Platform::Garmin {
        return Ok(None);
    }
    let used: Option<Uuid> = sqlx::query_scalar(USE_START_CODE)
        .bind(waiting.player_id)
        .bind(waiting.run_id)
        .bind(recording.run.start_code)
        .bind(recording.run.finished_at_ms)
        .fetch_optional(connection)
        .await?;
    Ok(used
        .is_none()
        .then(|| signal(SignalCode::MissingStartCode, points.missing_start_code, 0.0)))
}
