mod accounts;
mod client;
mod errors;
mod map;
mod moderation;
mod players;
mod results;
mod runs;
mod territory;
mod trade;
mod watch_runs;
mod watches;

pub use accounts::*;
pub use client::{CLIENT_HEADER, Client};
pub use errors::{ErrorCode, ErrorResponse};
pub use map::{
    MAP_AREA_PATH, MAP_AREAS_PATH, MapArea, MapAreaList, MapBounds, MapPosition, map_area_path,
};
pub use moderation::*;
pub use players::{PLAYERS_PATH, PlayerId, RegisteredPlayer};
pub use results::*;
pub use runs::{
    Activity, FinishedRun, ListRunsQuery, MAX_RUN_BYTES, MAX_RUN_POINTS, RUN_FORMAT_VERSION,
    RUN_PATH, RUNS_PATH, RunCursor, RunId, RunKind, RunList, RunProblem, RunSummary, TrackPoint,
    TrackSegment, run_path,
};
pub use territory::*;
pub use trade::*;
pub use watch_runs::*;
pub use watches::*;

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
    Garmin,
}

impl Platform {
    pub const ALL: [Self; 5] = [
        Self::Android,
        Self::Macos,
        Self::Windows,
        Self::Linux,
        Self::Garmin,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Android => "android",
            Self::Macos => "macos",
            Self::Windows => "windows",
            Self::Linux => "linux",
            Self::Garmin => "garmin",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|platform| platform.name() == name)
    }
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
