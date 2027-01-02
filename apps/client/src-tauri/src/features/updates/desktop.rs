use super::{AvailableUpdate, error::UpdateError, progress::ProgressReporter};
use semver::Version;
use tauri::AppHandle;
use tauri_plugin_updater::{Update, UpdaterExt};

pub async fn find_update(app: &AppHandle) -> Result<Option<AvailableUpdate>, UpdateError> {
    let Some(update) = signed_update(app).await? else {
        return Ok(None);
    };
    let version = Version::parse(&update.version).map_err(|_| UpdateError::Unreachable)?;
    Ok(Some(AvailableUpdate { version }))
}

pub async fn install_update(
    app: &AppHandle,
    mut progress: ProgressReporter,
) -> Result<(), UpdateError> {
    let Some(update) = signed_update(app).await? else {
        return Ok(());
    };
    update
        .download_and_install(|bytes, total| progress.add(bytes, total), || {})
        .await
        .map_err(|_| UpdateError::InstallFailed)?;
    app.restart()
}

async fn signed_update(app: &AppHandle) -> Result<Option<Update>, UpdateError> {
    if !has_update_key(app) {
        return Err(UpdateError::NotConfigured);
    }
    let updater = app.updater().map_err(|_| UpdateError::NotConfigured)?;
    updater.check().await.map_err(|_| UpdateError::Unreachable)
}

fn has_update_key(app: &AppHandle) -> bool {
    app.config()
        .plugins
        .0
        .get("updater")
        .and_then(|updater| updater.get("pubkey"))
        .and_then(|key| key.as_str())
        .is_some_and(|key| !key.is_empty())
}
