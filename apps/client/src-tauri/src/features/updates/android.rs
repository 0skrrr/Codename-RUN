use super::{AvailableUpdate, error::UpdateError, http::get_json};
use semver::Version;
use serde::Deserialize;
use tauri::AppHandle;
use tauri_plugin_opener::OpenerExt;

const LATEST_RELEASE_URL: &str = "https://github.com/0skrrr/Codename-RUN/releases/latest/download";
const MANIFEST_FILE: &str = "latest.json";
const APK_FILE: &str = "codename-run-android.apk";

#[derive(Debug, Deserialize)]
struct LatestRelease {
    version: Version,
}

pub async fn find_update(app: &AppHandle) -> Result<Option<AvailableUpdate>, UpdateError> {
    let installed = app.package_info().version.clone();
    let latest = tauri::async_runtime::spawn_blocking(latest_release)
        .await
        .map_err(|_| UpdateError::Unreachable)??;
    Ok((latest.version > installed).then_some(AvailableUpdate {
        version: latest.version,
    }))
}

pub async fn install_update(app: &AppHandle) -> Result<(), UpdateError> {
    app.opener()
        .open_url(format!("{LATEST_RELEASE_URL}/{APK_FILE}"), None::<&str>)
        .map_err(|_| UpdateError::Unreachable)
}

fn latest_release() -> Result<LatestRelease, UpdateError> {
    get_json(&format!("{LATEST_RELEASE_URL}/{MANIFEST_FILE}"), &[])
}
