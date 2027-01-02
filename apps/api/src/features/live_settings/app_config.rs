use super::{current_document, setting_catalog, text_catalog};
use crate::shared::{api_error::ApiError, database::Database};
use axum::{
    extract::State,
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
};
use codename_run_live_settings::{AppConfig, LiveSettings, WatchConfig};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::fmt::Write;

const ASK_AGAIN_EVERY_TIME: &str = "no-cache";
const JSON_CONTENT_TYPE: &str = "application/json";

pub async fn read_app_config(
    State(database): State<Database>,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    let (revision, document) = current_document(database.pool().await?).await?;
    let config = AppConfig::new(revision, &document, setting_catalog()?, text_catalog()?);
    answer_if_changed(&headers, &config)
}

pub async fn read_watch_config(
    State(database): State<Database>,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    let (revision, document) = current_document(database.pool().await?).await?;
    let settings = LiveSettings::new(setting_catalog()?, &document);
    answer_if_changed(&headers, &WatchConfig::new(revision, &settings))
}

fn answer_if_changed(request: &HeaderMap, config: &impl Serialize) -> Result<Response, ApiError> {
    let body = serde_json::to_vec(config).map_err(ApiError::unavailable)?;
    let fingerprint = fingerprint(&body);
    let has_same = request
        .get(header::IF_NONE_MATCH)
        .and_then(|known| known.to_str().ok())
        .is_some_and(|known| known.contains(&fingerprint));
    let headers = [
        (header::ETAG, format!("\"{fingerprint}\"")),
        (header::CACHE_CONTROL, ASK_AGAIN_EVERY_TIME.to_owned()),
        (header::CONTENT_TYPE, JSON_CONTENT_TYPE.to_owned()),
    ];
    if has_same {
        return Ok((StatusCode::NOT_MODIFIED, headers).into_response());
    }
    Ok((headers, body).into_response())
}

fn fingerprint(body: &[u8]) -> String {
    let mut text = String::new();
    for byte in Sha256::digest(body) {
        let _ = write!(text, "{byte:02x}");
    }
    text
}
