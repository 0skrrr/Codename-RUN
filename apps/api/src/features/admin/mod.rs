mod admins;
mod error;
mod invites;
mod log;
mod moderation;
mod note;
mod one_time_codes;
mod panel_files;
mod passwords;
mod session;
mod settings;
mod sign_in;

pub use admins::invite_owner;
pub use error::AdminError;

use crate::shared::{base_path::BasePath, database::Database};
use axum::{
    Router, middleware,
    routing::{delete, get, post},
};

const API_PATH: &str = "/v1/admin";

#[derive(Clone)]
pub struct AdminState {
    database: Database,
    cookie_path: String,
}

pub fn routes(database: Database, base_path: &BasePath) -> Router {
    let state = AdminState {
        database,
        cookie_path: base_path.absolute(API_PATH),
    };
    let session = get(session::read)
        .post(sign_in::sign_in)
        .delete(session::end);
    let api = Router::new()
        .route("/session", session)
        .route("/invite/open", post(invites::open))
        .route("/invite/accept", post(invites::accept))
        .route("/admins", get(admins::list).post(admins::add))
        .route("/admins/{id}", delete(admins::remove))
        .route("/admins/{id}/invite", post(admins::renew_invite))
        .route("/settings", get(settings::read))
        .route("/settings/check", post(settings::check))
        .route(
            "/settings/revisions",
            get(settings::list_revisions).post(settings::publish),
        )
        .route(
            "/settings/revisions/{revision}/restore",
            post(settings::restore),
        )
        .route("/log", get(log::list))
        .merge(moderation::routes())
        .layer(middleware::from_fn(session::refuse_other_sites))
        .with_state(state);
    Router::new()
        .nest(API_PATH, api)
        .route("/admin", get(panel_files::redirect_to_folder))
        .route("/admin/", get(panel_files::read_index))
        .route("/admin/{*path}", get(panel_files::read_file))
}
