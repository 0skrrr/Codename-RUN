use super::{
    evidence::signals_from_history, hard_rules::broken_rule, reading::Recording,
    waiting::WaitingRun,
};
use crate::shared::api_error::ApiError;
use codename_run_api_contract::{RunReason, Signal, SignalCode};
use codename_run_game_rules::{GameRules, total_points};
use sqlx::PgConnection;

pub struct Verdict {
    pub decision: Decision,
    pub signals: Vec<Signal>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision {
    Count,
    Hold,
    Reject(RunReason),
}

pub async fn judge(
    connection: &mut PgConnection,
    waiting: &WaitingRun,
    recording: &Recording,
    rules: &GameRules,
) -> Result<Verdict, ApiError> {
    let mut signals = Vec::new();
    if rules.anti_cheat.is_on {
        signals.clone_from(&recording.suspicion.signals);
        signals.extend(signals_from_history(connection, waiting, recording, rules).await?);
    }
    if waiting.is_suspended {
        signals.push(Signal {
            code: SignalCode::PlayerSuspended,
            points: rules.anti_cheat.hold_at_points,
            value: 0.0,
            other_player_id: None,
            other_run_id: None,
        });
    }
    let is_suspicious = total_points(&signals) >= rules.anti_cheat.hold_at_points;
    let decision = match broken_rule(connection, waiting, recording, rules).await? {
        Some(reason) => Decision::Reject(reason),
        None if is_suspicious && !waiting.is_approved => Decision::Hold,
        None => Decision::Count,
    };
    Ok(Verdict { decision, signals })
}
