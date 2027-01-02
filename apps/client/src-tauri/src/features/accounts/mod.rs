use crate::{
    features::game::PERSONAL_DATA,
    shared::{
        last_known::Fetched,
        problem::Problem,
        services::{Services, services},
    },
};
use codename_run_api_contract::{
    ACCOUNT_NAME_PATH, ACCOUNT_PASSWORD_PATH, ACCOUNT_PATH, ACCOUNT_RECOVERY_PATH,
    CONFIRM_WATCH_LINK_PATH, ChangeName, ChangePassword, ConfirmWatchLink, CreatedAccount,
    Credentials, DeleteAccount, HOLIDAY_PATH, ME_PATH, Me, PRIVATE_ZONE_PATH, PrivateZone,
    RecoverAccount, RecoveredAccount, SESSIONS_PATH, Secret, SignedIn, StartHoliday, WATCHES_PATH,
    WatchId, WatchList, watch_path,
};
use tauri::AppHandle;
use ureq::http::Method;

const SAVED_ME: &str = "me";

#[tauri::command(async)]
pub fn has_player(app: AppHandle) -> Result<bool, Problem> {
    Ok(services(&app)?.server.session().token()?.is_some())
}

#[tauri::command(async)]
pub fn play_without_account(app: AppHandle) -> Result<(), Problem> {
    services(&app)?.server.ensure_player()
}

#[tauri::command(async)]
pub fn me(app: AppHandle) -> Result<Fetched<Me>, Problem> {
    let services = services(&app)?;
    services
        .last_known
        .fetch(&services.server, SAVED_ME, ME_PATH)
}

#[tauri::command(async)]
pub fn create_account(
    app: AppHandle,
    name: String,
    password: String,
) -> Result<CreatedAccount, Problem> {
    let server = &services(&app)?.server;
    server.ensure_player()?;
    server.post(ACCOUNT_PATH, &credentials(name, password))
}

#[tauri::command(async)]
pub fn sign_in(app: AppHandle, name: String, password: String) -> Result<(), Problem> {
    let services = services(&app)?;
    let signed_in: SignedIn = services
        .server
        .post(SESSIONS_PATH, &credentials(name, password))?;
    switch_player(&services, &signed_in.token)
}

#[tauri::command(async)]
pub fn recover_account(
    app: AppHandle,
    name: String,
    recovery_code: String,
    new_password: String,
) -> Result<Secret, Problem> {
    let services = services(&app)?;
    let request = RecoverAccount {
        name,
        recovery_code: Secret(recovery_code),
        new_password: Secret(new_password),
    };
    let recovered: RecoveredAccount = services.server.post(ACCOUNT_RECOVERY_PATH, &request)?;
    switch_player(&services, &recovered.token)?;
    Ok(recovered.recovery_code)
}

#[tauri::command(async)]
pub fn sign_out(app: AppHandle) -> Result<(), Problem> {
    let services = services(&app)?;
    services.server.delete(SESSIONS_PATH)?;
    forget_player(&services)
}

#[tauri::command(async)]
pub fn forget_ended_session(app: AppHandle) -> Result<(), Problem> {
    forget_player(&*services(&app)?)
}

#[tauri::command(async)]
pub fn change_name(app: AppHandle, name: String) -> Result<(), Problem> {
    services(&app)?
        .server
        .send(Method::PUT, ACCOUNT_NAME_PATH, &ChangeName { name })
}

#[tauri::command(async)]
pub fn change_password(
    app: AppHandle,
    current_password: String,
    new_password: String,
) -> Result<(), Problem> {
    let request = ChangePassword {
        current_password: Secret(current_password),
        new_password: Secret(new_password),
    };
    services(&app)?
        .server
        .send(Method::PUT, ACCOUNT_PASSWORD_PATH, &request)
}

#[tauri::command(async)]
pub fn delete_account(app: AppHandle, password: Option<String>) -> Result<(), Problem> {
    let services = services(&app)?;
    let request = DeleteAccount {
        password: password.map(Secret),
    };
    services
        .server
        .send(Method::DELETE, ACCOUNT_PATH, &request)?;
    forget_player(&services)
}

#[tauri::command(async)]
pub fn set_private_zone(app: AppHandle, zone: Option<PrivateZone>) -> Result<(), Problem> {
    let server = &services(&app)?.server;
    match zone {
        Some(zone) => server.send(Method::PUT, PRIVATE_ZONE_PATH, &zone),
        None => server.delete(PRIVATE_ZONE_PATH),
    }
}

#[tauri::command(async)]
pub fn start_holiday(app: AppHandle, days: i64) -> Result<(), Problem> {
    services(&app)?
        .server
        .send(Method::POST, HOLIDAY_PATH, &StartHoliday { days })
}

#[tauri::command(async)]
pub fn end_holiday(app: AppHandle) -> Result<(), Problem> {
    services(&app)?.server.delete(HOLIDAY_PATH)
}

#[tauri::command(async)]
pub fn watches(app: AppHandle) -> Result<WatchList, Problem> {
    services(&app)?.server.get(WATCHES_PATH)
}

#[tauri::command(async)]
pub fn link_watch(app: AppHandle, code: String) -> Result<(), Problem> {
    services(&app)?.server.send(
        Method::POST,
        CONFIRM_WATCH_LINK_PATH,
        &ConfirmWatchLink { code },
    )
}

#[tauri::command(async)]
pub fn unlink_watch(app: AppHandle, watch_id: WatchId) -> Result<(), Problem> {
    services(&app)?.server.delete(&watch_path(watch_id))
}

fn credentials(name: String, password: String) -> Credentials {
    Credentials {
        name,
        password: Secret(password),
    }
}

fn switch_player(services: &Services, token: &Secret) -> Result<(), Problem> {
    forget_saved_data(services)?;
    services.server.session().save(&token.0)
}

fn forget_player(services: &Services) -> Result<(), Problem> {
    services.server.session().end()?;
    forget_saved_data(services)
}

fn forget_saved_data(services: &Services) -> Result<(), Problem> {
    services.last_known.forget(&[SAVED_ME])?;
    services.last_known.forget(&PERSONAL_DATA)
}
