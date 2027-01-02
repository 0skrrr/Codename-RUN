use crate::{
    distance::{DistanceMeter, pace_seconds_per_km},
    journal::{JournalEntry, StartedEntry},
};
use codename_run_api_contract::{Activity, FinishedRun, RunKind, TrackPoint, TrackSegment};
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum RecordingState {
    Recording,
    Paused,
    Finished,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RunStats {
    pub distance_meters: f64,
    pub duration_ms: i64,
    pub average_pace_seconds_per_km: Option<f64>,
    pub current_pace_seconds_per_km: Option<f64>,
}

#[derive(Debug, Clone)]
pub struct Recording {
    started: StartedEntry,
    state: RecordingState,
    last_saved_ms: i64,
    segments: Vec<TrackSegment>,
    distance: DistanceMeter,
}

impl Recording {
    pub fn new(started: StartedEntry) -> Self {
        let mut recording = Self {
            state: RecordingState::Recording,
            last_saved_ms: started.at_ms,
            segments: Vec::new(),
            distance: DistanceMeter::default(),
            started,
        };
        recording.start_segment();
        recording
    }

    pub fn from_entries(entries: impl IntoIterator<Item = JournalEntry>) -> Option<Self> {
        let mut entries = entries.into_iter();
        let JournalEntry::Started(started) = entries.next()? else {
            return None;
        };
        let mut recording = Self::new(started);
        entries.for_each(|entry| recording.apply(entry));
        Some(recording)
    }

    pub fn apply(&mut self, entry: JournalEntry) {
        if self.state == RecordingState::Finished {
            return;
        }
        match entry {
            JournalEntry::Started(_) => {}
            JournalEntry::Point(point) => self.add_point(point),
            JournalEntry::Paused { at_ms } => {
                if self.state == RecordingState::Recording {
                    self.move_time_to(at_ms);
                }
                self.state = RecordingState::Paused;
            }
            JournalEntry::Resumed { at_ms } => {
                self.last_saved_ms = self.last_saved_ms.max(at_ms);
                self.state = RecordingState::Recording;
                self.start_segment();
            }
            JournalEntry::Finished { at_ms } => {
                if self.state == RecordingState::Recording {
                    self.move_time_to(at_ms);
                }
                self.last_saved_ms = self.last_saved_ms.max(at_ms);
                self.state = RecordingState::Finished;
            }
        }
    }

    pub fn state(&self) -> RecordingState {
        self.state
    }

    pub fn started_at_ms(&self) -> i64 {
        self.started.at_ms
    }

    pub fn last_saved_ms(&self) -> i64 {
        self.last_saved_ms
    }

    pub fn activity(&self) -> Option<Activity> {
        self.started.activity
    }

    pub fn kind(&self) -> Option<RunKind> {
        self.started.kind
    }

    pub fn segments(&self) -> &[TrackSegment] {
        &self.segments
    }

    pub fn last_point(&self) -> Option<&TrackPoint> {
        self.segments.last()?.points.last()
    }

    pub fn stats(&self) -> RunStats {
        self.stats_at(self.last_saved_ms)
    }

    pub fn live_stats(&self, now_ms: i64) -> RunStats {
        match self.state {
            RecordingState::Recording => self.stats_at(now_ms.max(self.last_saved_ms)),
            RecordingState::Paused | RecordingState::Finished => self.stats(),
        }
    }

    pub fn into_finished_run(self) -> Option<FinishedRun> {
        (self.state == RecordingState::Finished).then_some(FinishedRun {
            format_version: self.started.format_version,
            platform: self.started.platform,
            app_version: self.started.app_version,
            started_at_ms: self.started.at_ms,
            finished_at_ms: self.last_saved_ms,
            activity: self.started.activity,
            kind: self.started.kind,
            start_code: None,
            segments: self.segments,
        })
    }

    fn stats_at(&self, now_ms: i64) -> RunStats {
        let saved_ms: i64 = self
            .segments
            .iter()
            .map(|segment| segment.ended_at_ms - segment.started_at_ms)
            .sum();
        let is_recording = self.state == RecordingState::Recording;
        let unsaved_ms = if is_recording {
            now_ms - self.last_saved_ms
        } else {
            0
        };
        let duration_ms = saved_ms + unsaved_ms;
        let distance_meters = self.distance.total_meters();
        RunStats {
            distance_meters,
            duration_ms,
            average_pace_seconds_per_km: pace_seconds_per_km(distance_meters, duration_ms),
            current_pace_seconds_per_km: is_recording
                .then(|| self.distance.current_pace_seconds_per_km(now_ms))
                .flatten(),
        }
    }

    fn add_point(&mut self, point: TrackPoint) {
        let is_stale = point.recorded_at_ms < self.last_saved_ms;
        if is_stale || self.state != RecordingState::Recording {
            return;
        }
        self.distance.add(&point);
        self.move_time_to(point.recorded_at_ms);
        if let Some(segment) = self.segments.last_mut() {
            segment.points.push(point);
        }
    }

    fn start_segment(&mut self) {
        self.distance.start_segment();
        self.segments.push(TrackSegment {
            started_at_ms: self.last_saved_ms,
            ended_at_ms: self.last_saved_ms,
            points: Vec::new(),
        });
    }

    fn move_time_to(&mut self, at_ms: i64) {
        self.last_saved_ms = self.last_saved_ms.max(at_ms);
        if let Some(segment) = self.segments.last_mut() {
            segment.ended_at_ms = self.last_saved_ms;
        }
    }
}
