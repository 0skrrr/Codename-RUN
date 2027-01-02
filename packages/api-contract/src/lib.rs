mod errors;
mod map;
mod players;
mod runs;

pub use errors::{ErrorCode, ErrorResponse};
pub use map::{
    MAP_AREA_PATH, MAP_AREAS_PATH, MapArea, MapAreaList, MapBounds, MapPosition, map_area_path,
};
pub use players::{PLAYERS_PATH, PlayerId, RegisteredPlayer};
pub use runs::{
    FinishedRun, ListRunsQuery, MAX_RUN_BYTES, MAX_RUN_POINTS, RUN_FORMAT_VERSION, RUN_PATH,
    RUNS_PATH, RunCursor, RunId, RunList, RunProblem, RunSummary, TrackPoint, TrackSegment,
    run_path,
};
use semver::Version;
use serde::{Deserialize, Serialize};

pub const COMPATIBILITY_PATH: &str = "/v1/compatibility";

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Platform {
    Android,
    Macos,
    Windows,
    Linux,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CompatibilityQuery {
    pub platform: Platform,
    pub version: Version,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CompatibilityStatus {
    Supported,
    UpdateRequired,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CompatibilityResponse {
    pub status: CompatibilityStatus,
    pub minimum_version: Version,
    pub server_version: Version,
}
