#[cfg(target_os = "android")]
mod android;
#[cfg(not(target_os = "android"))]
mod desktop;
mod device;
mod error;
mod tracker;
#[cfg(test)]
mod tracker_tests;
mod uploads;

#[cfg(target_os = "android")]
use android as recorder;
#[cfg(not(target_os = "android"))]
use desktop as recorder;

use crate::shared::server::configured_url;
use codename_run_api_contract::RunId;
use device::NotificationTexts;
use error::RunError;
use std::sync::{Mutex, PoisonError};
use tauri::{AppHandle, State};
use tracker::{PastRun, RunPhase, RunStatus, RunTracker};
use uploads::{RunServer, UploadSummary, upload_waiting};

#[derive(Default)]
pub struct RunTrackerState(Mutex<Option<RunTracker>>);

#[derive(Default)]
pub struct UploadState(Mutex<()>);

impl RunTrackerState {
    fn with_tracker<T>(
        &self,
        app: &AppHandle,
        action: impl FnOnce(&mut RunTracker) -> Result<T, RunError>,
    ) -> Result<T, RunError> {
        let mut slot = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let mut tracker = match slot.take() {
            Some(tracker) => tracker,
            None => RunTracker::open(recorder::connect(app).ok_or(RunError::NotSupported)?)?,
        };
        let result = action(&mut tracker);
        *slot = Some(tracker);
        result
    }
}

#[tauri::command(async)]
pub fn run_status(
    app: AppHandle,
    state: State<'_, RunTrackerState>,
) -> Result<RunStatus, RunError> {
    match state.with_tracker(&app, RunTracker::status) {
        Err(RunError::NotSupported) => Ok(RunStatus::without_run(RunPhase::Unsupported)),
        result => result,
    }
}

#[tauri::command(async)]
pub fn record_run(
    app: AppHandle,
    state: State<'_, RunTrackerState>,
    texts: NotificationTexts,
) -> Result<RunStatus, RunError> {
    let device = recorder::connect(&app).ok_or(RunError::NotSupported)?;
    if !device.request_precise_location()? {
        return Err(RunError::LocationDenied);
    }
    state.with_tracker(&app, |tracker| tracker.record(texts))
}

#[tauri::command(async)]
pub fn pause_run(app: AppHandle, state: State<'_, RunTrackerState>) -> Result<RunStatus, RunError> {
    state.with_tracker(&app, RunTracker::pause)
}

#[tauri::command(async)]
pub fn finish_run(
    app: AppHandle,
    state: State<'_, RunTrackerState>,
) -> Result<RunStatus, RunError> {
    state.with_tracker(&app, RunTracker::finish)
}

#[tauri::command(async)]
pub fn past_runs(
    app: AppHandle,
    state: State<'_, RunTrackerState>,
) -> Result<Vec<PastRun>, RunError> {
    state.with_tracker(&app, RunTracker::past_runs)
}

#[tauri::command(async)]
pub fn delete_run(
    app: AppHandle,
    state: State<'_, RunTrackerState>,
    id: RunId,
) -> Result<(), RunError> {
    state.with_tracker(&app, |tracker| tracker.delete(id))
}

#[tauri::command(async)]
pub fn open_battery_settings(app: AppHandle) -> Result<(), RunError> {
    recorder::connect(&app)
        .ok_or(RunError::NotSupported)?
        .open_battery_settings()
}

#[tauri::command(async)]
pub fn upload_runs(
    app: AppHandle,
    state: State<'_, RunTrackerState>,
    uploads: State<'_, UploadState>,
) -> Result<Option<UploadSummary>, RunError> {
    let Some(server_url) = configured_url() else {
        return Ok(None);
    };
    let outbox = state.with_tracker(&app, |tracker| Ok(tracker.outbox()))?;
    let _only_upload = uploads.0.lock().unwrap_or_else(PoisonError::into_inner);
    upload_waiting(&outbox, &RunServer::new(server_url)).map(Some)
}
