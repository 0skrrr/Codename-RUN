use super::{
    device::{NotificationTexts, RecorderDevice, RecorderStatus, RunPlan},
    error::RunError,
    tracker::{RunPhase, RunTracker},
};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};
use tempfile::TempDir;

const STARTED: &str =
    r#"{"type":"started","atMs":1000,"formatVersion":1,"platform":"android","appVersion":"0.0.1"}"#;
const POINT: &str =
    r#"{"type":"point","recordedAtMs":61000,"latitude":49.2,"longitude":17.6,"isMock":false}"#;

const LATER_POINT: &str =
    r#"{"type":"point","recordedAtMs":61000,"latitude":49.2,"longitude":17.61,"isMock":false}"#;

#[derive(Default)]
struct Phone {
    directory: PathBuf,
    journal: Option<PathBuf>,
    is_running: bool,
    is_location_off: bool,
    is_broken: bool,
}

#[derive(Clone)]
struct FakeRecorder(Arc<Mutex<Phone>>);

impl FakeRecorder {
    fn new(directory: &TempDir) -> Self {
        Self(Arc::new(Mutex::new(Phone {
            directory: directory.path().join("runs"),
            ..Phone::default()
        })))
    }

    fn open_tracker(&self) -> RunTracker {
        RunTracker::open(Box::new(self.clone())).unwrap()
    }

    fn kill(&self) {
        self.0.lock().unwrap().is_running = false;
    }

    fn write(&self, line: &str) {
        let journal = self.0.lock().unwrap().journal.clone().unwrap();
        let mut file = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(journal)
            .unwrap();
        writeln!(file, "{line}").unwrap();
    }
}

impl RecorderDevice for FakeRecorder {
    fn runs_directory(&self) -> Result<PathBuf, RunError> {
        Ok(self.0.lock().unwrap().directory.clone())
    }

    fn status(&self) -> Result<RecorderStatus, RunError> {
        let phone = self.0.lock().unwrap();
        Ok(RecorderStatus {
            is_running: phone.is_running,
            is_location_on: !phone.is_location_off,
        })
    }

    fn request_precise_location(&self) -> Result<bool, RunError> {
        Ok(true)
    }

    fn record(
        &self,
        journal_path: &Path,
        _plan: RunPlan,
        _texts: NotificationTexts,
    ) -> Result<(), RunError> {
        let is_new = !journal_path.exists();
        {
            let mut phone = self.0.lock().unwrap();
            if phone.is_broken {
                return Err(RunError::RecorderFailed);
            }
            phone.journal = Some(journal_path.to_owned());
            phone.is_running = true;
        }
        self.write(if is_new {
            STARTED
        } else {
            r#"{"type":"resumed","atMs":100000}"#
        });
        Ok(())
    }

    fn pause(&self) -> Result<(), RunError> {
        self.write(r#"{"type":"paused","atMs":61000}"#);
        Ok(())
    }

    fn finish(&self) -> Result<(), RunError> {
        self.write(r#"{"type":"finished","atMs":70000}"#);
        self.kill();
        Ok(())
    }

    fn open_battery_settings(&self) -> Result<(), RunError> {
        Ok(())
    }
}

fn texts() -> NotificationTexts {
    NotificationTexts {
        channel_name: String::new(),
        recording: String::new(),
        paused: String::new(),
        pause_action: String::new(),
        resume_action: String::new(),
    }
}

#[test]
fn a_run_goes_from_start_through_pause_to_the_list() {
    let directory = TempDir::new().unwrap();
    let phone = FakeRecorder::new(&directory);
    let mut tracker = phone.open_tracker();
    assert_eq!(tracker.status().unwrap().phase, RunPhase::Idle);

    assert_eq!(
        tracker.record(RunPlan::default(), texts()).unwrap().phase,
        RunPhase::Recording
    );
    phone.write(POINT);
    phone.write(LATER_POINT);
    assert_eq!(
        tracker.live_track().unwrap(),
        [vec![[17.6, 49.2], [17.61, 49.2]]]
    );
    assert_eq!(tracker.pause().unwrap().phase, RunPhase::Paused);
    assert_eq!(
        tracker.record(RunPlan::default(), texts()).unwrap().phase,
        RunPhase::Recording
    );
    tracker.pause().unwrap();
    assert_eq!(tracker.finish().unwrap().phase, RunPhase::Idle);

    let runs = tracker.past_runs().unwrap();
    assert_eq!(runs.len(), 1);
    assert_eq!(runs[0].stats.duration_ms, 60_000);
}

#[test]
fn a_run_killed_by_the_phone_can_be_continued_after_reopening_the_app() {
    let directory = TempDir::new().unwrap();
    let phone = FakeRecorder::new(&directory);
    phone
        .open_tracker()
        .record(RunPlan::default(), texts())
        .unwrap();
    phone.write(POINT);
    phone.kill();

    let mut reopened = phone.open_tracker();

    let status = reopened.status().unwrap();
    assert_eq!(status.phase, RunPhase::Interrupted);
    assert_eq!(status.stats.unwrap().duration_ms, 60_000);
    assert_eq!(
        reopened.record(RunPlan::default(), texts()).unwrap().phase,
        RunPhase::Recording
    );
    reopened.finish().unwrap();
    assert_eq!(reopened.past_runs().unwrap().len(), 1);
}

#[test]
fn a_run_killed_by_the_phone_can_be_finished_without_the_recorder() {
    let directory = TempDir::new().unwrap();
    let phone = FakeRecorder::new(&directory);
    let mut tracker = phone.open_tracker();
    tracker.record(RunPlan::default(), texts()).unwrap();
    phone.write(POINT);
    phone.kill();

    assert_eq!(tracker.finish().unwrap().phase, RunPhase::Idle);

    let runs = tracker.past_runs().unwrap();
    assert_eq!(runs[0].stats.duration_ms, 60_000);
    tracker.delete(runs[0].id, false).unwrap();
    assert!(tracker.past_runs().unwrap().is_empty());
}

#[test]
fn nothing_starts_when_location_is_off_or_the_recorder_fails() {
    let directory = TempDir::new().unwrap();
    let phone = FakeRecorder::new(&directory);
    let mut tracker = phone.open_tracker();

    phone.0.lock().unwrap().is_location_off = true;
    assert_eq!(
        tracker.record(RunPlan::default(), texts()).unwrap_err(),
        RunError::LocationOff
    );

    phone.0.lock().unwrap().is_location_off = false;
    phone.0.lock().unwrap().is_broken = true;
    assert_eq!(
        tracker.record(RunPlan::default(), texts()).unwrap_err(),
        RunError::RecorderFailed
    );
    assert_eq!(tracker.status().unwrap().phase, RunPhase::Idle);
}
