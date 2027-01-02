mod features;
mod shared;

use features::{accounts, app_config, game, runs, updates};
use shared::services::ServicesState;

pub fn run() -> tauri::Result<()> {
    let builder = tauri::Builder::default();
    #[cfg(target_os = "android")]
    let builder = builder
        .plugin(tauri_plugin_app_installer::init())
        .plugin(tauri_plugin_run_recorder::init());
    #[cfg(not(target_os = "android"))]
    let builder = builder.plugin(tauri_plugin_updater::Builder::new().build());

    builder
        .manage(runs::RunTrackerState::default())
        .manage(runs::UploadState::default())
        .manage(ServicesState::default())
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
            runs::upload_runs,
            runs::live_track,
            runs::run_track,
            runs::server_runs,
            runs::run_result,
            runs::delete_server_run,
            app_config::app_config,
            app_config::refresh_app_config,
            accounts::has_player,
            accounts::play_without_account,
            accounts::me,
            accounts::create_account,
            accounts::sign_in,
            accounts::recover_account,
            accounts::sign_out,
            accounts::forget_ended_session,
            accounts::change_name,
            accounts::change_password,
            accounts::delete_account,
            accounts::set_private_zone,
            accounts::start_holiday,
            accounts::end_holiday,
            accounts::watches,
            accounts::link_watch,
            accounts::unlink_watch,
            game::territory,
            game::places,
            game::hex_detail,
            game::trade,
            game::send_shipment,
            game::place_base,
            game::standings,
            game::report_player,
            game::map_area::map_area,
            game::map_area::refresh_map_area,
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
