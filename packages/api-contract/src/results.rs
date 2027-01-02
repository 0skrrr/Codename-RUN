use crate::{RUNS_PATH, RunId};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub const RUN_RESULT_PATH: &str = "/v1/runs/{run_id}/result";
pub const RUN_STARTS_PATH: &str = "/v1/run-starts";

pub fn run_result_path(run_id: RunId) -> String {
    format!("{RUNS_PATH}/{run_id}/result")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RunStatus {
    Processing,
    Counted,
    Held,
    Rejected,
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RunReason {
    TooShort,
    TooFast,
    TooLate,
    InvalidTimes,
    NoUsablePoints,
    DuplicateTrack,
    OverlapsAnotherRun,
    AccountRequired,
    ActivityNotAllowed,
    NoTradeRoute,
    UnderReview,
    ReviewRejected,
    Revoked,
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RunResult {
    pub status: RunStatus,
    pub reason: Option<RunReason>,
    pub distance_meters: f64,
    pub counted_distance_meters: f64,
    pub claimed_hexes: i32,
    pub loop_hexes: i32,
    pub taken_hexes: i32,
    pub strengthened_hexes: i32,
    pub weakened_hexes: i32,
    pub started_hexes: i32,
    pub visited_points: i32,
    pub trade_route_id: Option<Uuid>,
    pub strengthened_route_hexes: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RunStart {
    pub start_code: Uuid,
}
