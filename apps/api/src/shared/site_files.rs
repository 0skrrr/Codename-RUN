use axum::{
    http::{StatusCode, header},
    response::{IntoResponse, Response},
};

pub const INDEX_FILE: &str = "index.html";
const FILES_NAMED_BY_CONTENT: &str = "assets/";
const KEEP_FOREVER: &str = "public, max-age=31536000, immutable";
const NEVER_KEEP: &str = "no-store";

pub type SiteFiles = &'static [(&'static str, &'static [u8])];

pub fn answer(files: SiteFiles, path: &str, content_security_policy: &'static str) -> Response {
    let Some((_, content)) = files.iter().find(|(name, _)| *name == path) else {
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
        (header::CONTENT_SECURITY_POLICY, content_security_policy),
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
        Some("woff2") => "font/woff2",
        _ => "application/octet-stream",
    }
}
