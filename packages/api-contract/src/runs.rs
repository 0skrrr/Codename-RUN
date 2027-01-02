use crate::{Platform, RunResult};
use semver::Version;
use serde::{Deserialize, Serialize};
use std::{fmt, ops::RangeInclusive};
use uuid::Uuid;

pub const RUNS_PATH: &str = "/v1/runs";
pub const RUN_PATH: &str = "/v1/runs/{run_id}";
pub const RUN_FORMAT_VERSION: u32 = 1;
pub const MAX_RUN_BYTES: usize = 32 * 1024 * 1024;
pub const MAX_RUN_POINTS: usize = 100_000;

const CURSOR_SEPARATOR: char = '_';
const LATITUDES: RangeInclusive<f64> = -90.0..=90.0;
const LONGITUDES: RangeInclusive<f64> = -180.0..=180.0;
const YEAR_2100_MS: i64 = 4_102_444_800_000;
const TIMES_MS: RangeInclusive<i64> = 0..=YEAR_2100_MS;

pub type RunId = Uuid;

pub fn run_path(run_id: RunId) -> String {
    format!("{RUNS_PATH}/{run_id}")
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct FinishedRun {
    pub format_version: u32,
    pub platform: Platform,
    pub app_version: Version,
    pub started_at_ms: i64,
    pub finished_at_ms: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub activity: Option<Activity>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<RunKind>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_code: Option<Uuid>,
    pub segments: Vec<TrackSegment>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Activity {
    #[default]
    Run,
    Ride,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RunKind {
    #[default]
    Territory,
    TradeRoute,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TrackSegment {
    pub started_at_ms: i64,
    pub ended_at_ms: i64,
    pub points: Vec<TrackPoint>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TrackPoint {
    pub recorded_at_ms: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gps_time_ms: Option<i64>,
    pub latitude: f64,
    pub longitude: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub accuracy_meters: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub altitude_meters: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub altitude_accuracy_meters: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speed_meters_per_second: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bearing_degrees: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub steps_per_minute: Option<f64>,
    pub is_mock: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunProblem {
    UnsupportedFormatVersion,
    TimeOutOfRange,
    EndsBeforeItStarts,
    TooManyPoints,
    PositionOutOfRange,
}

impl fmt::Display for RunProblem {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::UnsupportedFormatVersion => "the run format version is not supported",
            Self::TimeOutOfRange => "a time is outside 1970 to 2100",
            Self::EndsBeforeItStarts => "the run or a segment ends before it starts",
            Self::TooManyPoints => "the run has too many points",
            Self::PositionOutOfRange => "a point is not on Earth",
        })
    }
}

impl std::error::Error for RunProblem {}

impl FinishedRun {
    pub fn check(&self) -> Result<(), RunProblem> {
        if self.format_version != RUN_FORMAT_VERSION {
            return Err(RunProblem::UnsupportedFormatVersion);
        }
        if self.point_count() > MAX_RUN_POINTS {
            return Err(RunProblem::TooManyPoints);
        }
        check_period(self.started_at_ms, self.finished_at_ms)?;
        self.segments.iter().try_for_each(TrackSegment::check)
    }

    pub fn point_count(&self) -> usize {
        self.segments
            .iter()
            .map(|segment| segment.points.len())
            .sum()
    }
}

impl TrackSegment {
    fn check(&self) -> Result<(), RunProblem> {
        check_period(self.started_at_ms, self.ended_at_ms)?;
        self.points.iter().try_for_each(TrackPoint::check)
    }
}

impl TrackPoint {
    fn check(&self) -> Result<(), RunProblem> {
        if !LATITUDES.contains(&self.latitude) || !LONGITUDES.contains(&self.longitude) {
            return Err(RunProblem::PositionOutOfRange);
        }
        if !TIMES_MS.contains(&self.recorded_at_ms) {
            return Err(RunProblem::TimeOutOfRange);
        }
        Ok(())
    }
}

fn check_period(start_ms: i64, end_ms: i64) -> Result<(), RunProblem> {
    if !TIMES_MS.contains(&start_ms) || !TIMES_MS.contains(&end_ms) {
        return Err(RunProblem::TimeOutOfRange);
    }
    if end_ms < start_ms {
        return Err(RunProblem::EndsBeforeItStarts);
    }
    Ok(())
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RunSummary {
    pub run_id: RunId,
    pub platform: Platform,
    pub app_version: Version,
    pub started_at_ms: i64,
    pub finished_at_ms: i64,
    pub point_count: u32,
    pub uploaded_at_ms: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result: Option<RunResult>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct RunCursor {
    pub started_at_ms: i64,
    pub run_id: RunId,
}

impl From<RunCursor> for String {
    fn from(cursor: RunCursor) -> Self {
        format!(
            "{}{CURSOR_SEPARATOR}{}",
            cursor.started_at_ms, cursor.run_id
        )
    }
}

impl TryFrom<String> for RunCursor {
    type Error = &'static str;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        value
            .split_once(CURSOR_SEPARATOR)
            .and_then(|(started_at_ms, run_id)| {
                Some(Self {
                    started_at_ms: started_at_ms.parse().ok()?,
                    run_id: run_id.parse().ok()?,
                })
            })
            .ok_or("not a run cursor")
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ListRunsQuery {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub before: Option<RunCursor>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RunList {
    pub runs: Vec<RunSummary>,
    pub next: Option<RunCursor>,
}
