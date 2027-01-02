use super::{
    device::{NotificationTexts, RecorderDevice},
    error::RunError,
    uploads::Outbox,
};
use codename_run_api_contract::RunId;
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
}

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PastRun {
    pub id: RunId,
    pub started_at_ms: i64,
    pub stats: RunStats,
}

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
        })
    }

    pub fn record(&mut self, texts: NotificationTexts) -> Result<RunStatus, RunError> {
        if !self.device.status()?.is_location_on {
            return Err(RunError::LocationOff);
        }
        self.refresh()?;
        let id = self
            .open_run
            .as_ref()
            .map_or_else(Uuid::new_v4, |run| run.id);
        self.device.record(&self.store.journal_path(id), texts)?;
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
        let mut runs: Vec<PastRun> = self.past_runs.values().copied().collect();
        runs.sort_by_key(|run| std::cmp::Reverse(run.started_at_ms));
        Ok(runs)
    }

    pub fn delete(&mut self, id: RunId) -> Result<(), RunError> {
        self.outbox.delete_run(id)?;
        self.past_runs.remove(&id);
        Ok(())
    }

    pub fn outbox(&self) -> Arc<Outbox> {
        self.outbox.clone()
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

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|elapsed| elapsed.as_millis().try_into().ok())
        .unwrap_or_default()
}
