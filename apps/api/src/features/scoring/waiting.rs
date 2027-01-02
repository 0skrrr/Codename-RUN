use super::{
    ScoredRun, reading,
    reading::Recording,
    results::{self, Rewards},
    verdict::{self, Decision},
};
use crate::{
    features::{game, players::read_zone, strategic_points, territory, trade_routes},
    shared::api_error::ApiError,
};
use codename_run_api_contract::{Activity, PlayerId, RunId, RunKind, RunReason, RunStatus};
use codename_run_game_rules::{FULL_STEP_PERCENT, GameRules};
use sqlx::{FromRow, PgConnection, PgPool};

const MAX_FAILED_ATTEMPTS: i32 = 3;

const NEXT_WAITING: &str = "
    SELECT player_id, run_id FROM run_results
    WHERE status = 'processing' AND failed_attempts < $1
    ORDER BY upload_number LIMIT 1
";
const READ_WAITING: &str = "
    SELECT result.player_id, result.run_id, result.is_approved, runs.original_recording,
        players.suspended_at IS NOT NULL AS is_suspended,
        (extract(epoch FROM runs.uploaded_at) * 1000)::bigint AS uploaded_at_ms
    FROM run_results result
    JOIN runs USING (player_id, run_id)
    JOIN players ON players.id = result.player_id
    WHERE result.player_id = $1 AND result.run_id = $2 AND result.status = 'processing'
";
const COUNT_FAILURE: &str = "
    UPDATE run_results SET failed_attempts = failed_attempts + 1,
        status = CASE WHEN failed_attempts + 1 >= $3 THEN 'held' ELSE status END,
        reason = CASE WHEN failed_attempts + 1 >= $3 THEN 'underReview' ELSE reason END,
        signals = CASE WHEN failed_attempts + 1 >= $3
            THEN '[{\"code\": \"scoringFailed\", \"points\": 0, \"value\": 0}]'::jsonb
            ELSE signals END
    WHERE player_id = $1 AND run_id = $2 AND status = 'processing'
";

#[derive(FromRow)]
pub struct WaitingRun {
    pub player_id: PlayerId,
    pub run_id: RunId,
    pub is_approved: bool,
    pub is_suspended: bool,
    pub uploaded_at_ms: i64,
    original_recording: Vec<u8>,
}

pub async fn score_waiting(pool: &PgPool) -> Result<(), ApiError> {
    loop {
        let mut transaction = pool.begin().await?;
        game::lock(&mut transaction).await?;
        let next: Option<(PlayerId, RunId)> = sqlx::query_as(NEXT_WAITING)
            .bind(MAX_FAILED_ATTEMPTS)
            .fetch_optional(&mut *transaction)
            .await?;
        let Some((player_id, run_id)) = next else {
            return Ok(());
        };
        if let Err(error) = score_waiting_run(&mut transaction, player_id, run_id).await {
            transaction.rollback().await?;
            sqlx::query(COUNT_FAILURE)
                .bind(player_id)
                .bind(run_id)
                .bind(MAX_FAILED_ATTEMPTS)
                .execute(pool)
                .await?;
            return Err(error);
        }
        transaction.commit().await?;
    }
}

pub async fn score_waiting_run(
    connection: &mut PgConnection,
    player_id: PlayerId,
    run_id: RunId,
) -> Result<(), ApiError> {
    let waiting: Option<WaitingRun> = sqlx::query_as(READ_WAITING)
        .bind(player_id)
        .bind(run_id)
        .fetch_optional(&mut *connection)
        .await?;
    let Some(mut waiting) = waiting else {
        return Ok(());
    };
    let rules = game::rules(connection).await?;
    let stored = std::mem::take(&mut waiting.original_recording);
    let recording = reading::read(stored, rules.clone()).await?;
    let verdict = verdict::judge(connection, &waiting, &recording, &rules).await?;
    let outcome = match verdict.decision {
        Decision::Reject(reason) => Err((RunStatus::Rejected, reason)),
        Decision::Hold => Err((RunStatus::Held, RunReason::UnderReview)),
        Decision::Count => reward(connection, &waiting, &recording, &rules).await?,
    };
    if !matches!(outcome, Err((RunStatus::Rejected, _))) {
        results::remember_accepted(connection, &waiting, &recording).await?;
    }
    results::save(
        connection,
        &waiting,
        &recording,
        &rules,
        &verdict.signals,
        outcome,
    )
    .await
}

async fn reward(
    connection: &mut PgConnection,
    waiting: &WaitingRun,
    recording: &Recording,
    rules: &GameRules,
) -> Result<Result<Rewards, (RunStatus, RunReason)>, ApiError> {
    let kind = recording.run.kind.unwrap_or_default();
    let scored = ScoredRun {
        player_id: waiting.player_id,
        run_id: waiting.run_id,
        finished_at_ms: recording.run.finished_at_ms,
        power_percent: power_percent(recording, rules, kind),
        rules,
        track: &recording.track,
        path: &recording.path,
        inside: &recording.inside,
    };
    let zone = read_zone(connection, waiting.player_id).await?;
    let mut rewards = Rewards::default();
    match kind {
        RunKind::Territory => {
            rewards.hexes = territory::capture(connection, &scored, zone.as_ref()).await?;
            game::mark_changed(connection).await?;
        }
        RunKind::TradeRoute => {
            let trade = trade_routes::run_trade_route(connection, &scored, zone.as_ref()).await?;
            let Some(trade) = trade else {
                return Ok(Err((RunStatus::Rejected, RunReason::NoTradeRoute)));
            };
            rewards.trade_route_id = trade.route_id;
            rewards.strengthened_route_hexes = trade.strengthened_hexes;
        }
    }
    rewards.visited_points =
        strategic_points::visit_points(connection, &scored, zone.as_ref()).await?;
    Ok(Ok(rewards))
}

fn power_percent(recording: &Recording, rules: &GameRules, kind: RunKind) -> i32 {
    let is_doubtful = rules.anti_cheat.is_on && recording.suspicion.is_activity_doubtful;
    let is_run = recording.run.activity.unwrap_or_default() == Activity::Run;
    match kind {
        _ if is_run && !is_doubtful => FULL_STEP_PERCENT,
        RunKind::Territory => rules.rides.strength_percent,
        RunKind::TradeRoute => rules.rides.trade_percent,
    }
}
