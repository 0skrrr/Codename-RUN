use super::{
    device::{NotificationTexts, RecorderDevice, RunPlan},
    error::RunError,
    uploads::Outbox,
};
use codename_run_api_contract::{RunId, TrackSegment};
use codename_run_recorder::{
    JournalReader, Recording, RecordingState, RunStats, RunStore, StoreError,
};
use serde::Serialize;
use std::{
    collections::HashMap,
    sync::Arc,
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use uuid::Uuid;

const RECORDER_TIMEOUT: Duration = Duration::from_secs(5);
const RECORDER_CHECK_INTERVAL: Duration = Duration::from_millis(50);
const FRESH_POSITION_MS: i64 = 10_000;
const MAX_SHOWN_ACCURACY_METERS: f64 = 50.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum RunPhase {
    Unsupported,
    Idle,
    Recording,
    Paused,
    Interrupted,
}

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RunStatus {
    pub phase: RunPhase,
    pub has_position: bool,
    pub stats: Option<RunStats>,
    pub plan: Option<RunPlan>,
}

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PastRun {
    pub id: RunId,
    pub started_at_ms: i64,
    pub stats: RunStats,
    pub plan: RunPlan,
    pub upload: UploadState,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum UploadState {
    Waiting,
    Uploaded,
    Refused,
}

pub type Track = Vec<Vec<[f64; 2]>>;

struct OpenRun {
    id: RunId,
    reader: JournalReader,
    recording: Recording,
}

pub struct RunTracker {
    device: Box<dyn RecorderDevice>,
    store: RunStore,
    outbox: Arc<Outbox>,
    open_run: Option<OpenRun>,
    past_runs: HashMap<RunId, PastRun>,
}

impl RunStatus {
    pub fn without_run(phase: RunPhase) -> Self {
        Self {
            phase,
            has_position: false,
            stats: None,
            plan: None,
        }
    }
}

impl OpenRun {
    fn load(store: &RunStore, id: RunId) -> Result<Option<Self>, RunError> {
        let mut reader = JournalReader::new(&store.journal_path(id));
        let entries = reader.read_new_entries().map_err(StoreError::from)?;
        Ok(Recording::from_entries(entries).map(|recording| Self {
            id,
            reader,
            recording,
        }))
    }

    fn refresh(&mut self) -> Result<(), RunError> {
        let entries = self.reader.read_new_entries().map_err(StoreError::from)?;
        entries
            .into_iter()
            .for_each(|entry| self.recording.apply(entry));
        Ok(())
    }
}

impl RunTracker {
    pub fn open(device: Box<dyn RecorderDevice>) -> Result<Self, RunError> {
        let runs_directory = device.runs_directory()?;
        let mut tracker = Self {
            device,
            store: RunStore::open(&runs_directory)?,
            outbox: Arc::new(Outbox::open(&runs_directory)?),
            open_run: None,
            past_runs: HashMap::new(),
        };
        tracker.load_saved_runs()?;
        Ok(tracker)
    }

    pub fn status(&mut self) -> Result<RunStatus, RunError> {
        self.refresh()?;
        let Some(run) = &self.open_run else {
            return Ok(RunStatus::without_run(RunPhase::Idle));
        };
        let phase = match run.recording.state() {
            RecordingState::Paused => RunPhase::Paused,
            _ if self.device.status()?.is_running => RunPhase::Recording,
            _ => RunPhase::Interrupted,
        };
        let now_ms = now_ms();
        let is_recording = phase == RunPhase::Recording;
        Ok(RunStatus {
            phase,
            has_position: is_recording
                && run
                    .recording
                    .last_point()
                    .is_some_and(|point| now_ms - point.recorded_at_ms <= FRESH_POSITION_MS),
            stats: Some(if is_recording {
                run.recording.live_stats(now_ms)
            } else {
                run.recording.stats()
            }),
            plan: Some(plan_of(&run.recording)),
        })
    }

    pub fn record(
        &mut self,
        plan: RunPlan,
        texts: NotificationTexts,
    ) -> Result<RunStatus, RunError> {
        if !self.device.status()?.is_location_on {
            return Err(RunError::LocationOff);
        }
        self.refresh()?;
        let id = self
            .open_run
            .as_ref()
            .map_or_else(Uuid::new_v4, |run| run.id);
        self.device
            .record(&self.store.journal_path(id), plan, texts)?;
        self.wait_until(|tracker| {
            if tracker.open_run.is_none() && tracker.store.journal_path(id).exists() {
                tracker.open_run = OpenRun::load(&tracker.store, id)?;
            }
            Ok(tracker.status()?.phase == RunPhase::Recording)
        })?;
        self.status()
    }

    pub fn pause(&mut self) -> Result<RunStatus, RunError> {
        self.device.pause()?;
        self.wait_until(|tracker| Ok(tracker.status()?.phase == RunPhase::Paused))?;
        self.status()
    }

    pub fn finish(&mut self) -> Result<RunStatus, RunError> {
        let Some(id) = self.open_run.as_ref().map(|run| run.id) else {
            return self.status();
        };
        if self.device.status()?.is_running {
            self.device.finish()?;
            self.wait_until(|tracker| Ok(!tracker.device.status()?.is_running))?;
        }
        self.store.finish_interrupted(id)?;
        self.status()
    }

    pub fn past_runs(&mut self) -> Result<Vec<PastRun>, RunError> {
        self.refresh()?;
        let mut runs: Vec<PastRun> = self
            .past_runs
            .values()
            .map(|run| PastRun {
                upload: self.upload_state(run.id),
                ..*run
            })
            .collect();
        runs.sort_by_key(|run| std::cmp::Reverse(run.started_at_ms));
        Ok(runs)
    }

    pub fn delete(&mut self, id: RunId, is_known_to_server: bool) -> Result<(), RunError> {
        self.outbox.delete_run(id, is_known_to_server)?;
        self.past_runs.remove(&id);
        Ok(())
    }

    pub fn outbox(&self) -> Arc<Outbox> {
        self.outbox.clone()
    }

    pub fn open_run_id(&self) -> Option<RunId> {
        self.open_run.as_ref().map(|run| run.id)
    }

    pub fn live_track(&mut self) -> Result<Track, RunError> {
        self.refresh()?;
        Ok(self
            .open_run
            .as_ref()
            .map(|run| track_of(run.recording.segments()))
            .unwrap_or_default())
    }

    pub fn saved_track(&self, id: RunId) -> Result<Option<Track>, RunError> {
        if !self.past_runs.contains_key(&id) {
            return Ok(None);
        }
        Ok(Some(track_of(self.store.load(id)?.segments())))
    }

    fn upload_state(&self, id: RunId) -> UploadState {
        if self.outbox.is_uploaded(id) {
            UploadState::Uploaded
        } else if self.outbox.is_refused(id) {
            UploadState::Refused
        } else {
            UploadState::Waiting
        }
    }

    fn load_saved_runs(&mut self) -> Result<(), RunError> {
        for run in self.store.newest_first()? {
            if run.recording.state() == RecordingState::Finished {
                self.remember(run.id, &run.recording);
            } else if self.open_run.is_none() {
                self.open_run = OpenRun::load(&self.store, run.id)?;
            }
        }
        Ok(())
    }

    fn refresh(&mut self) -> Result<(), RunError> {
        let Some(run) = &mut self.open_run else {
            return Ok(());
        };
        run.refresh()?;
        if run.recording.state() == RecordingState::Finished
            && let Some(finished) = self.open_run.take()
        {
            self.remember(finished.id, &finished.recording);
        }
        Ok(())
    }

    fn remember(&mut self, id: RunId, recording: &Recording) {
        self.past_runs.insert(
            id,
            PastRun {
                id,
                started_at_ms: recording.started_at_ms(),
                stats: recording.stats(),
                plan: plan_of(recording),
                upload: UploadState::Waiting,
            },
        );
    }

    fn wait_until(
        &mut self,
        is_done: impl Fn(&mut Self) -> Result<bool, RunError>,
    ) -> Result<(), RunError> {
        let deadline = Instant::now() + RECORDER_TIMEOUT;
        while !is_done(self)? {
            if Instant::now() >= deadline {
                return Err(RunError::RecorderFailed);
            }
            thread::sleep(RECORDER_CHECK_INTERVAL);
        }
        Ok(())
    }
}

pub fn track_of(segments: &[TrackSegment]) -> Track {
    segments
        .iter()
        .map(|segment| {
            segment
                .points
                .iter()
                .filter(|point| {
                    point
                        .accuracy_meters
                        .is_none_or(|accuracy| accuracy <= MAX_SHOWN_ACCURACY_METERS)
                })
                .map(|point| [point.longitude, point.latitude])
                .collect()
        })
        .filter(|segment: &Vec<_>| segment.len() > 1)
        .collect()
}

fn plan_of(recording: &Recording) -> RunPlan {
    RunPlan {
        activity: recording.activity().unwrap_or_default(),
        kind: recording.kind().unwrap_or_default(),
    }
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|elapsed| elapsed.as_millis().try_into().ok())
        .unwrap_or_default()
}
