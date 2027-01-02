mod accounts;
mod attempts;
mod authentication;
mod credentials;
mod holidays;
mod me;
mod names;
mod private_zone;
mod registration;
mod removal;
mod reports;
mod token;
mod watches;

pub use accounts::name_taken;
pub use attempts::forget_old as forget_old_attempts;
pub use authentication::{AuthenticatedPlayer, RunSender};
pub use credentials::new_recovery_code;
pub use holidays::settle_ended as settle_ended_holidays;
pub use names::PlayerName;
pub use private_zone::{Zone, read_zone};
pub use removal::remove_player;
pub use token::PlayerToken;

use crate::shared::database::Database;
use axum::{
    Router,
    routing::{delete, get, post, put},
};
use codename_run_api_contract::{
    ACCOUNT_NAME_PATH, ACCOUNT_PASSWORD_PATH, ACCOUNT_PATH, ACCOUNT_RECOVERY_PATH,
    CLAIM_WATCH_LINK_PATH, CONFIRM_WATCH_LINK_PATH, HOLIDAY_PATH, ME_PATH, PLAYERS_PATH,
    PRIVATE_ZONE_PATH, REPORTS_PATH, SESSIONS_PATH, WATCH_LINKS_PATH, WATCH_PATH, WATCHES_PATH,
};

pub fn registration_routes(database: Database) -> Router {
    Router::new()
        .route(PLAYERS_PATH, post(registration::register_player))
        .with_state(database)
}

pub fn routes(database: Database) -> Router {
    let account = post(accounts::create_account).delete(accounts::delete_account);
    let sessions = post(accounts::sign_in).delete(accounts::sign_out);
    let zone = put(private_zone::set_private_zone).delete(private_zone::remove_private_zone);
    let holiday = post(holidays::start_holiday).delete(holidays::end_holiday);
    Router::new()
        .route(ME_PATH, get(me::read_me))
        .route(ACCOUNT_PATH, account)
        .route(ACCOUNT_NAME_PATH, put(accounts::change_name))
        .route(ACCOUNT_PASSWORD_PATH, put(accounts::change_password))
        .route(ACCOUNT_RECOVERY_PATH, post(accounts::recover_account))
        .route(SESSIONS_PATH, sessions)
        .route(PRIVATE_ZONE_PATH, zone)
        .route(HOLIDAY_PATH, holiday)
        .route(REPORTS_PATH, post(reports::report_player))
        .route(WATCH_LINKS_PATH, post(watches::start_link))
        .route(CONFIRM_WATCH_LINK_PATH, post(watches::confirm_link))
        .route(CLAIM_WATCH_LINK_PATH, post(watches::claim_link))
        .route(WATCHES_PATH, get(watches::list_watches))
        .route(WATCH_PATH, delete(watches::remove_watch))
        .with_state(database)
}
