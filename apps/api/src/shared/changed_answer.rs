use super::api_error::ApiError;
use axum::{
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
};
use serde::Serialize;

const ASK_AGAIN_EVERY_TIME: &str = "private, no-cache";
const JSON_CONTENT_TYPE: &str = "application/json";

pub fn has_same_version(request: &HeaderMap, version: &str) -> bool {
    request
        .get(header::IF_NONE_MATCH)
        .and_then(|known| known.to_str().ok())
        .is_some_and(|known| {
            known
                .split(',')
                .any(|known| known.trim() == quoted(version))
        })
}

pub fn not_modified(version: &str) -> Response {
    (StatusCode::NOT_MODIFIED, headers(version)).into_response()
}

pub fn versioned(version: &str, answer: &impl Serialize) -> Result<Response, ApiError> {
    let body = serde_json::to_vec(answer).map_err(ApiError::unavailable)?;
    let content_type = [(header::CONTENT_TYPE, JSON_CONTENT_TYPE)];
    Ok((headers(version), content_type, body).into_response())
}

fn headers(version: &str) -> [(header::HeaderName, String); 2] {
    [
        (header::ETAG, quoted(version)),
        (header::CACHE_CONTROL, ASK_AGAIN_EVERY_TIME.to_owned()),
    ]
}

fn quoted(version: &str) -> String {
    format!("\"{version}\"")
}
