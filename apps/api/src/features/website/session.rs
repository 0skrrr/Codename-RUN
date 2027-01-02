use crate::shared::api_error::ApiError;
use axum::{
    body::{Body, to_bytes},
    extract::{Request, State},
    http::{HeaderMap, HeaderValue, Method, StatusCode, header},
    middleware::Next,
    response::{IntoResponse, Response},
};
use codename_run_api_contract::{
    ACCOUNT_PATH, ACCOUNT_RECOVERY_PATH, ErrorCode, ME_PATH, PLAYERS_PATH, SESSIONS_PATH,
};
use serde_json::{Map, Value};
use std::sync::Arc;

const COOKIE_NAME: &str = "__Secure-codename-run-player";
const SESSION_SECONDS: u32 = 180 * 24 * 60 * 60;
const FETCH_SITE_HEADER: &str = "sec-fetch-site";
const SAME_ORIGIN: &str = "same-origin";
const TOKEN_FIELD: &str = "token";
const MAX_SIGN_IN_BYTES: usize = 4096;
const TOKEN_ANSWERS: [&str; 3] = [PLAYERS_PATH, SESSIONS_PATH, ACCOUNT_RECOVERY_PATH];
const SESSION_ENDS: [&str; 2] = [SESSIONS_PATH, ACCOUNT_PATH];

#[derive(Clone)]
pub struct SessionCookie {
    path: Arc<str>,
}

impl SessionCookie {
    pub fn for_path(path: String) -> Self {
        Self { path: path.into() }
    }

    fn header(&self, token: &str, max_age_seconds: u32) -> Result<HeaderValue, ApiError> {
        let text = format!(
            "{COOKIE_NAME}={token}; Path={}; Max-Age={max_age_seconds}; HttpOnly; Secure; SameSite=Strict",
            self.path
        );
        HeaderValue::from_str(&text).map_err(ApiError::unavailable)
    }
}

pub async fn use_cookie(
    State(cookie): State<SessionCookie>,
    mut request: Request,
    next: Next,
) -> Result<Response, ApiError> {
    let is_reading = request.method() == Method::GET;
    if !is_reading && !comes_from_the_website(request.headers()) {
        return Ok(StatusCode::FORBIDDEN.into_response());
    }
    let token = token_in(request.headers());
    request.headers_mut().remove(header::AUTHORIZATION);
    if let Some(token) = &token {
        let bearer = HeaderValue::from_str(&format!("Bearer {token}"))
            .map_err(|_| ApiError(ErrorCode::Unauthorized))?;
        request.headers_mut().insert(header::AUTHORIZATION, bearer);
    }
    let method = request.method().clone();
    let path = request.uri().path().to_owned();
    let response = next.run(request).await;
    if !response.status().is_success() {
        return Ok(response);
    }
    if method == Method::POST && TOKEN_ANSWERS.contains(&path.as_str()) {
        return move_token_to_cookie(&cookie, response).await;
    }
    match token {
        Some(_) if method == Method::DELETE && SESSION_ENDS.contains(&path.as_str()) => {
            with_cookie(response, cookie.header("", 0)?)
        }
        Some(token) if is_reading && path == ME_PATH => {
            with_cookie(response, cookie.header(&token, SESSION_SECONDS)?)
        }
        _ => Ok(response),
    }
}

fn comes_from_the_website(headers: &HeaderMap) -> bool {
    headers
        .get(FETCH_SITE_HEADER)
        .is_some_and(|site| site == SAME_ORIGIN)
}

async fn move_token_to_cookie(
    cookie: &SessionCookie,
    response: Response,
) -> Result<Response, ApiError> {
    let (mut parts, body) = response.into_parts();
    let bytes = to_bytes(body, MAX_SIGN_IN_BYTES)
        .await
        .map_err(ApiError::unavailable)?;
    let mut answer: Map<String, Value> =
        serde_json::from_slice(&bytes).map_err(ApiError::unavailable)?;
    let Some(Value::String(token)) = answer.remove(TOKEN_FIELD) else {
        return Err(ApiError::unavailable("the sign-in answer has no token"));
    };
    let body = serde_json::to_vec(&answer).map_err(ApiError::unavailable)?;
    parts.headers.remove(header::CONTENT_LENGTH);
    let response = Response::from_parts(parts, Body::from(body));
    with_cookie(response, cookie.header(&token, SESSION_SECONDS)?)
}

fn with_cookie(mut response: Response, cookie: HeaderValue) -> Result<Response, ApiError> {
    response.headers_mut().append(header::SET_COOKIE, cookie);
    Ok(response)
}

fn token_in(headers: &HeaderMap) -> Option<String> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|cookies| cookies.to_str().ok())
        .flat_map(|cookies| cookies.split(';'))
        .filter_map(|cookie| cookie.trim().split_once('='))
        .find(|(name, _)| *name == COOKIE_NAME)
        .map(|(_, token)| token.to_owned())
}
