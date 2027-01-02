use crate::{Activity, PlayerId, ReportReason, RunId, RunKind, RunResult, Secret};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SignalCode {
    MockedLocation,
    FastStretches,
    MissingSteps,
    UnlikelyPace,
    VehicleAcceleration,
    TooRegular,
    ClockMismatch,
    ImpossibleTravel,
    SuddenImprovement,
    SimilarTrack,
    MovedTogether,
    MissingStartCode,
    RepeatedRejections,
    PlayerSuspended,
    ScoringFailed,
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Signal {
    pub code: SignalCode,
    pub points: i64,
    pub value: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub other_player_id: Option<PlayerId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub other_run_id: Option<RunId>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HeldRun {
    pub player_id: PlayerId,
    pub player_number: i32,
    pub player_name: Option<String>,
    pub run_id: RunId,
    pub activity: Activity,
    pub kind: RunKind,
    pub started_at_ms: i64,
    pub finished_at_ms: i64,
    pub uploaded_at_ms: i64,
    pub distance_meters: f64,
    pub suspicion_points: i64,
    pub signals: Vec<Signal>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HeldRunList {
    pub runs: Vec<HeldRun>,
    pub total: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HeldRunDetail {
    pub run: HeldRun,
    pub points: Vec<ReviewPoint>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReviewPoint {
    pub at_ms: i64,
    pub latitude: f64,
    pub longitude: f64,
    pub starts_segment: bool,
    pub is_mock: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ReviewDecision {
    Approve,
    Reject,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerOverview {
    pub player_id: PlayerId,
    pub number: i32,
    pub name: Option<String>,
    pub created_at_ms: i64,
    pub suspended_since_ms: Option<i64>,
    pub hexes: i64,
    pub counted_runs: i64,
    pub held_runs: i64,
    pub rejected_runs: i64,
    pub open_reports: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerDetail {
    pub player: PlayerOverview,
    pub newest_runs: Vec<PlayerRun>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerRun {
    pub run_id: RunId,
    pub started_at_ms: i64,
    pub finished_at_ms: i64,
    pub result: RunResult,
    pub signals: Vec<Signal>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResetPassword {
    pub recovery_code: Secret,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerReport {
    pub report_id: Uuid,
    pub player_id: PlayerId,
    pub player_name: Option<String>,
    pub reporter_id: PlayerId,
    pub reason: ReportReason,
    pub reported_at_ms: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct StrategicPointChange {
    pub name: String,
    pub latitude: f64,
    pub longitude: f64,
}
