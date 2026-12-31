mod features;

use features::{runs, updates};

pub fn run() -> tauri::Result<()> {
    let builder = tauri::Builder::default();
    #[cfg(target_os = "android")]
    let builder = builder
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_run_recorder::init());
    #[cfg(not(target_os = "android"))]
    let builder = builder.plugin(tauri_plugin_updater::Builder::new().build());

    builder
        .manage(runs::RunTrackerState::default())
        .invoke_handler(tauri::generate_handler![
            updates::app_version,
            updates::check_server,
            updates::find_update,
            updates::install_update,
            runs::run_status,
            runs::record_run,
            runs::pause_run,
            runs::finish_run,
            runs::past_runs,
            runs::delete_run,
            runs::open_battery_settings,
        ])
        .run(tauri::generate_context!())
}

#[cfg(target_os = "android")]
#[tauri::mobile_entry_point]
fn start_on_android() {
    if let Err(error) = run() {
        eprintln!("{error}");
    }
}
