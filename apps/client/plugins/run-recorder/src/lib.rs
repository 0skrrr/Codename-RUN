#![cfg(target_os = "android")]

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use tauri::{
    AppHandle, Manager, Runtime,
    plugin::{PluginHandle, TauriPlugin, mobile::PluginInvokeError},
};

const PLUGIN_NAME: &str = "run-recorder";
const PLUGIN_PACKAGE: &str = "cz.codenamerun.recorder";
const PLUGIN_CLASS: &str = "RunRecorderPlugin";
const GRANTED: &str = "granted";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NotificationTexts {
    pub channel_name: String,
    pub recording: String,
    pub paused: String,
    pub pause_action: String,
    pub resume_action: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordRequest {
    pub journal_path: PathBuf,
    pub app_version: String,
    pub format_version: u32,
    pub activity: String,
    pub kind: String,
    pub texts: NotificationTexts,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecorderStatus {
    pub is_running: bool,
    pub is_location_on: bool,
}

#[derive(Deserialize)]
struct RunsDirectory {
    path: PathBuf,
}

#[derive(Deserialize)]
struct PermissionStates {
    location: String,
}

pub struct RunRecorder<R: Runtime>(PluginHandle<R>);

pub trait RunRecorderExt<R: Runtime> {
    fn run_recorder(&self) -> &RunRecorder<R>;
}

impl<R: Runtime> RunRecorderExt<R> for AppHandle<R> {
    fn run_recorder(&self) -> &RunRecorder<R> {
        self.state::<RunRecorder<R>>().inner()
    }
}

impl<R: Runtime> RunRecorder<R> {
    pub fn runs_directory(&self) -> Result<PathBuf, PluginInvokeError> {
        let directory: RunsDirectory = self.0.run_mobile_plugin("runsDirectory", ())?;
        Ok(directory.path)
    }

    pub fn status(&self) -> Result<RecorderStatus, PluginInvokeError> {
        self.0.run_mobile_plugin("status", ())
    }

    pub fn request_precise_location(&self) -> Result<bool, PluginInvokeError> {
        let states: PermissionStates = self
            .0
            .run_mobile_plugin("requestPermissions", serde_json::json!({}))?;
        Ok(states.location == GRANTED)
    }

    pub fn record(&self, request: &RecordRequest) -> Result<(), PluginInvokeError> {
        self.0.run_mobile_plugin("record", request)
    }

    pub fn pause(&self) -> Result<(), PluginInvokeError> {
        self.0.run_mobile_plugin("pause", ())
    }

    pub fn finish(&self) -> Result<(), PluginInvokeError> {
        self.0.run_mobile_plugin("finish", ())
    }

    pub fn open_battery_settings(&self) -> Result<(), PluginInvokeError> {
        self.0.run_mobile_plugin("openBatterySettings", ())
    }
}

pub fn init<R: Runtime>() -> TauriPlugin<R> {
    tauri::plugin::Builder::new(PLUGIN_NAME)
        .setup(|app, api| {
            let handle = api.register_android_plugin(PLUGIN_PACKAGE, PLUGIN_CLASS)?;
            app.manage(RunRecorder(handle));
            Ok(())
        })
        .build()
}
