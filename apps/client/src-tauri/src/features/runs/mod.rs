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

use crate::{
    features::game::SAVED_RUNS,
    shared::{
        last_known::Fetched,
        problem::Problem,
        services::{Services, services},
    },
};
use codename_run_api_contract::{
    FinishedRun, RUN_STARTS_PATH, RUNS_PATH, RunCursor, RunId, RunList, RunResult, RunStart,
    run_path, run_result_path,
};
use codename_run_live_settings::AppConfig;
use device::{NotificationTexts, RunPlan};
use error::RunError;
use std::{
    sync::{Arc, Mutex, PoisonError},
    time::Duration,
};
use tauri::{AppHandle, State};
use tracker::{PastRun, RunPhase, RunStatus, RunTracker, Track, track_of};
use uploads::{Outbox, UploadSummary, upload_waiting};

const UPLOAD_TIMEOUT: Duration = Duration::from_secs(120);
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
    plan: RunPlan,
    texts: NotificationTexts,
) -> Result<RunStatus, RunError> {
    let device = recorder::connect(&app).ok_or(RunError::NotSupported)?;
    if !device.request_precise_location()? {
        return Err(RunError::LocationDenied);
    }
    let (status, new_run) = state.with_tracker(&app, |tracker| {
        let is_new = tracker.status()?.phase == RunPhase::Idle;
        let status = tracker.record(plan, texts)?;
        let new_run = tracker.open_run_id().filter(|_| is_new);
        Ok((status, new_run.map(|id| (id, tracker.outbox()))))
    })?;
    if let Some((id, outbox)) = new_run {
        ask_for_start_code(&app, id, outbox);
    }
    Ok(status)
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
pub fn live_track(app: AppHandle, state: State<'_, RunTrackerState>) -> Result<Track, RunError> {
    state.with_tracker(&app, RunTracker::live_track)
}

#[tauri::command(async)]
pub fn run_track(
    app: AppHandle,
    state: State<'_, RunTrackerState>,
    id: RunId,
) -> Result<Track, Problem> {
    let saved = state.with_tracker(&app, |tracker| tracker.saved_track(id));
    if let Ok(Some(track)) = saved {
        return Ok(track);
    }
    let run: FinishedRun = services(&app)?.server.get(&run_path(id))?;
    Ok(track_of(&run.segments))
}

#[tauri::command(async)]
pub fn server_runs(app: AppHandle, before: Option<RunCursor>) -> Result<Fetched<RunList>, Problem> {
    let services = services(&app)?;
    match before {
        None => services
            .last_known
            .fetch(&services.server, SAVED_RUNS, RUNS_PATH),
        Some(cursor) => Ok(Fetched {
            value: services
                .server
                .get(&format!("{RUNS_PATH}?before={}", String::from(cursor)))?,
            is_live: true,
        }),
    }
}

#[tauri::command(async)]
pub fn run_result(app: AppHandle, id: RunId) -> Result<RunResult, Problem> {
    services(&app)?.server.get(&run_result_path(id))
}

#[tauri::command(async)]
pub fn delete_run(
    app: AppHandle,
    state: State<'_, RunTrackerState>,
    id: RunId,
) -> Result<(), RunError> {
    let has_player = services(&app)?.server.session().token()?.is_some();
    state.with_tracker(&app, |tracker| tracker.delete(id, has_player))
}

#[tauri::command(async)]
pub fn delete_server_run(app: AppHandle, id: RunId) -> Result<(), Problem> {
    services(&app)?.server.delete(&run_path(id))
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
    let services = services(&app)?;
    let outbox = state.with_tracker(&app, |tracker| Ok(tracker.outbox()))?;
    if !services.server.is_configured() {
        return Ok(None);
    }
    if !are_uploads_on(&services) {
        return outbox.summary().map(Some);
    }
    let _only_upload = uploads.0.lock().unwrap_or_else(PoisonError::into_inner);
    let server = services.server.clone().with_timeout(UPLOAD_TIMEOUT);
    upload_waiting(&outbox, &server).map(Some)
}

fn are_uploads_on(services: &Services) -> bool {
    services
        .last_known
        .saved::<AppConfig>(crate::features::app_config::SAVED_NAME)
        .ok()
        .flatten()
        .and_then(|config| {
            config
                .app
                .pointer("/switches/uploadsEnabled")
                .and_then(serde_json::Value::as_bool)
        })
        .unwrap_or(true)
}

fn ask_for_start_code(app: &AppHandle, id: RunId, outbox: Arc<Outbox>) {
    let app = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let start = services(&app).and_then(|services| {
            services.server.ensure_player()?;
            services.server.post_empty::<RunStart>(RUN_STARTS_PATH)
        });
        let saved = start
            .ok()
            .map(|start| outbox.save_start_code(id, start.start_code));
        if let Some(Err(error)) = saved {
            eprintln!("The start code can't be saved: {error:?}");
        }
    });
}
