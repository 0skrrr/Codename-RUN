#[cfg(target_os = "android")]
mod android;
#[cfg(not(target_os = "android"))]
mod desktop;
#[cfg(any(target_os = "android", test))]
mod download;
mod error;
mod http;
mod progress;
mod server;

#[cfg(target_os = "android")]
use android as installer;
#[cfg(not(target_os = "android"))]
use desktop as installer;

use codename_run_api_contract::CompatibilityResponse;
use error::UpdateError;
use progress::{DownloadProgress, ProgressReporter};
use semver::Version;
use serde::Serialize;
use tauri::{AppHandle, ipc::Channel};

#[derive(Debug, Serialize)]
pub struct AvailableUpdate {
    version: Version,
}

#[tauri::command]
pub fn app_version(app: AppHandle) -> String {
    app.package_info().version.to_string()
}

#[tauri::command(async)]
pub fn check_server(app: AppHandle) -> Result<CompatibilityResponse, UpdateError> {
    server::check(app.package_info().version.clone())
}

#[tauri::command]
pub async fn find_update(app: AppHandle) -> Result<Option<AvailableUpdate>, UpdateError> {
    installer::find_update(&app).await
}

#[tauri::command]
pub async fn install_update(
    app: AppHandle,
    on_progress: Channel<DownloadProgress>,
) -> Result<(), UpdateError> {
    installer::install_update(&app, ProgressReporter::new(on_progress)).await
}
