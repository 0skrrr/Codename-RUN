use super::{
    device::{NotificationTexts, RecorderDevice, RecorderStatus, RunPlan},
    error::RunError,
};
use codename_run_api_contract::{Activity, RUN_FORMAT_VERSION, RunKind};
use std::path::{Path, PathBuf};
use tauri::{AppHandle, plugin::mobile::PluginInvokeError};
use tauri_plugin_run_recorder::{NotificationTexts as PluginTexts, RecordRequest, RunRecorderExt};

struct AndroidRecorder(AppHandle);

pub fn connect(app: &AppHandle) -> Option<Box<dyn RecorderDevice>> {
    Some(Box::new(AndroidRecorder(app.clone())))
}

impl RecorderDevice for AndroidRecorder {
    fn runs_directory(&self) -> Result<PathBuf, RunError> {
        self.0.run_recorder().runs_directory().map_err(failed)
    }

    fn status(&self) -> Result<RecorderStatus, RunError> {
        let status = self.0.run_recorder().status().map_err(failed)?;
        Ok(RecorderStatus {
            is_running: status.is_running,
            is_location_on: status.is_location_on,
        })
    }

    fn request_precise_location(&self) -> Result<bool, RunError> {
        self.0
            .run_recorder()
            .request_precise_location()
            .map_err(failed)
    }

    fn record(
        &self,
        journal_path: &Path,
        plan: RunPlan,
        texts: NotificationTexts,
    ) -> Result<(), RunError> {
        let request = RecordRequest {
            journal_path: journal_path.to_owned(),
            app_version: self.0.package_info().version.to_string(),
            format_version: RUN_FORMAT_VERSION,
            activity: match plan.activity {
                Activity::Run => "run",
                Activity::Ride => "ride",
            }
            .to_owned(),
            kind: match plan.kind {
                RunKind::Territory => "territory",
                RunKind::TradeRoute => "tradeRoute",
            }
            .to_owned(),
            texts: PluginTexts {
                channel_name: texts.channel_name,
                recording: texts.recording,
                paused: texts.paused,
                pause_action: texts.pause_action,
                resume_action: texts.resume_action,
            },
        };
        self.0.run_recorder().record(&request).map_err(failed)
    }

    fn pause(&self) -> Result<(), RunError> {
        self.0.run_recorder().pause().map_err(failed)
    }

    fn finish(&self) -> Result<(), RunError> {
        self.0.run_recorder().finish().map_err(failed)
    }

    fn open_battery_settings(&self) -> Result<(), RunError> {
        self.0
            .run_recorder()
            .open_battery_settings()
            .map_err(failed)
    }
}

fn failed(error: PluginInvokeError) -> RunError {
    eprintln!("{error}");
    RunError::RecorderFailed
}
