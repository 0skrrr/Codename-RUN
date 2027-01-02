mod files;
mod session;

use crate::shared::base_path::BasePath;
use axum::{Router, middleware, routing::get};
use session::SessionCookie;

const WEBSITE_PATH: &str = "/play";

pub fn routes(api: Router, base_path: &BasePath) -> Router {
    let cookie = SessionCookie::for_path(base_path.absolute(WEBSITE_PATH));
    let signed_in_by_cookie =
        api.route_layer(middleware::from_fn_with_state(cookie, session::use_cookie));
    Router::new()
        .nest(WEBSITE_PATH, signed_in_by_cookie)
        .route(WEBSITE_PATH, get(files::redirect_to_folder))
        .route("/play/", get(files::read_index))
        .route("/play/{*path}", get(files::read_file))
}
