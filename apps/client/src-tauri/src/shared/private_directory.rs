use super::problem::Problem;
use std::path::PathBuf;
use tauri::AppHandle;

#[cfg(target_os = "android")]
pub fn private_directory(app: &AppHandle) -> Result<PathBuf, Problem> {
    use tauri_plugin_run_recorder::RunRecorderExt;

    let runs = app
        .run_recorder()
        .runs_directory()
        .map_err(Problem::unexpected)?;
    runs.parent()
        .map(ToOwned::to_owned)
        .ok_or(Problem::StorageFailed)
}

#[cfg(not(target_os = "android"))]
pub fn private_directory(app: &AppHandle) -> Result<PathBuf, Problem> {
    use tauri::Manager;

    app.path().app_local_data_dir().map_err(Problem::unexpected)
}
