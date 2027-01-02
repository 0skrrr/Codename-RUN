use super::{
    AvailableUpdate, download::download_once, error::UpdateError, http::get_json,
    progress::ProgressReporter,
};
use semver::Version;
use serde::Deserialize;
use tauri::{AppHandle, async_runtime::spawn_blocking};
use tauri_plugin_app_installer::AppInstallerExt;

const APK_FILE: &str = "codename-run-android.apk";

#[derive(Debug, Deserialize)]
struct LatestRelease {
    version: Version,
}

pub async fn find_update(app: &AppHandle) -> Result<Option<AvailableUpdate>, UpdateError> {
    let installed = app.package_info().version.clone();
    let manifest_url = manifest_url(app)?;
    let latest: LatestRelease = spawn_blocking(move || get_json(&manifest_url, &[]))
        .await
        .map_err(|_| UpdateError::Unreachable)??;
    Ok((latest.version > installed).then_some(AvailableUpdate {
        version: latest.version,
    }))
}

pub async fn install_update(
    app: &AppHandle,
    mut progress: ProgressReporter,
) -> Result<(), UpdateError> {
    let Some(update) = find_update(app).await? else {
        return Ok(());
    };
    let apk_url = apk_url(&manifest_url(app)?)?;
    let app = app.clone();
    spawn_blocking(move || {
        let installer = app.app_installer();
        let directory = installer
            .download_directory()
            .map_err(|_| UpdateError::InstallFailed)?;
        let file_name = format!("codename-run-{}.apk", update.version);
        let apk = download_once(&apk_url, &directory, &file_name, &mut progress)?;
        installer
            .install(&apk)
            .map_err(|_| UpdateError::InstallFailed)
    })
    .await
    .map_err(|_| UpdateError::InstallFailed)?
}

fn manifest_url(app: &AppHandle) -> Result<String, UpdateError> {
    app.config()
        .plugins
        .0
        .get("updater")
        .and_then(|updater| updater.pointer("/endpoints/0"))
        .and_then(|endpoint| endpoint.as_str())
        .map(str::to_owned)
        .ok_or(UpdateError::NotConfigured)
}

fn apk_url(manifest_url: &str) -> Result<String, UpdateError> {
    let (release, _) = manifest_url
        .rsplit_once('/')
        .ok_or(UpdateError::NotConfigured)?;
    Ok(format!("{release}/{APK_FILE}"))
}
