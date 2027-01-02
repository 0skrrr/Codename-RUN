use crate::{Activity, RunKind};
use semver::Version;
use serde::{Deserialize, Serialize};

pub const WATCH_RUN_PATH: &str = "/v1/watch/runs/{run_id}";
pub const WATCH_RUN_PART_PATH: &str = "/v1/watch/runs/{run_id}/parts/{part_index}";
pub const MAX_WATCH_RUN_PARTS: u16 = 1000;
pub const MAX_WATCH_RUN_SEGMENTS: usize = 256;
pub const MAX_WATCH_PART_POINTS: usize = 240;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct WatchRunPart {
    pub track: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct FinishedWatchRun {
    pub app_version: Version,
    pub started_at_seconds: i64,
    pub finished_at_seconds: i64,
    pub activity: Activity,
    pub kind: RunKind,
    pub segments: Vec<WatchSegmentTimes>,
    pub part_count: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct WatchSegmentTimes(pub i64, pub i64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Received {}
