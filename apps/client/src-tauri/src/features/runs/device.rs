use super::error::RunError;
use serde::Deserialize;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(not(target_os = "android"), expect(dead_code))]
pub struct NotificationTexts {
    pub channel_name: String,
    pub recording: String,
    pub paused: String,
    pub pause_action: String,
    pub resume_action: String,
}

#[derive(Debug, Clone, Copy)]
pub struct RecorderStatus {
    pub is_running: bool,
    pub is_location_on: bool,
}

pub trait RecorderDevice: Send {
    fn runs_directory(&self) -> Result<PathBuf, RunError>;
    fn status(&self) -> Result<RecorderStatus, RunError>;
    fn request_precise_location(&self) -> Result<bool, RunError>;
    fn record(&self, journal_path: &Path, texts: NotificationTexts) -> Result<(), RunError>;
    fn pause(&self) -> Result<(), RunError>;
    fn finish(&self) -> Result<(), RunError>;
    fn open_battery_settings(&self) -> Result<(), RunError>;
}
