use crate::shared::site_files;
use axum::{
    extract::Path,
    response::{Redirect, Response},
};

include!(concat!(env!("OUT_DIR"), "/panel_files.rs"));

const CONTENT_SECURITY_POLICY: &str = "default-src 'none'; script-src 'self'; worker-src 'self' blob:; \
    style-src 'self'; font-src 'self'; img-src 'self' data: blob:; connect-src 'self'; form-action 'none'; \
    base-uri 'none'; frame-ancestors 'none'";

pub async fn redirect_to_folder() -> Redirect {
    Redirect::permanent("admin/")
}

pub async fn read_index() -> Response {
    site_files::answer(PANEL_FILES, site_files::INDEX_FILE, CONTENT_SECURITY_POLICY)
}

pub async fn read_file(Path(path): Path<String>) -> Response {
    site_files::answer(PANEL_FILES, &path, CONTENT_SECURITY_POLICY)
}
