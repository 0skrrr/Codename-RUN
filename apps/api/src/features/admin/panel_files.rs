use axum::{
    extract::Path,
    http::{StatusCode, header},
    response::{IntoResponse, Redirect, Response},
};

include!(concat!(env!("OUT_DIR"), "/panel_files.rs"));

const INDEX_FILE: &str = "index.html";
const FILES_NAMED_BY_CONTENT: &str = "assets/";
const KEEP_FOREVER: &str = "public, max-age=31536000, immutable";
const NEVER_KEEP: &str = "no-store";
const CONTENT_SECURITY_POLICY: &str = "default-src 'none'; script-src 'self'; worker-src 'self' blob:; \
    style-src 'self'; img-src 'self' data: blob:; connect-src 'self'; form-action 'none'; \
    base-uri 'none'; frame-ancestors 'none'";

pub async fn redirect_to_folder() -> Redirect {
    Redirect::permanent("admin/")
}

pub async fn read_index() -> Response {
    answer(INDEX_FILE)
}

pub async fn read_file(Path(path): Path<String>) -> Response {
    answer(&path)
}

fn answer(path: &str) -> Response {
    let Some((_, content)) = PANEL_FILES.iter().find(|(name, _)| *name == path) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let cache = if path.starts_with(FILES_NAMED_BY_CONTENT) {
        KEEP_FOREVER
    } else {
        NEVER_KEEP
    };
    let headers = [
        (header::CONTENT_TYPE, content_type(path)),
        (header::CACHE_CONTROL, cache),
        (header::CONTENT_SECURITY_POLICY, CONTENT_SECURITY_POLICY),
    ];
    (headers, *content).into_response()
}

fn content_type(path: &str) -> &'static str {
    match path.rsplit_once('.').map(|(_, extension)| extension) {
        Some("html") => "text/html; charset=utf-8",
        Some("js" | "mjs") => "text/javascript; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("json") => "application/json",
        Some("svg") => "image/svg+xml",
        Some("png") => "image/png",
        _ => "application/octet-stream",
    }
}
