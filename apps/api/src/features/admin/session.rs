use super::{
    AdminState,
    error::{AdminError, AdminErrorCode},
};
use crate::{features::players::PlayerToken, shared::api_error::ApiError};
use axum::{
    Json,
    extract::{FromRequestParts, Request, State},
    http::{HeaderMap, Method, StatusCode, header, request::Parts},
    middleware::Next,
    response::{IntoResponse, Response},
};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgConnection, Type};
use uuid::Uuid;

const COOKIE_NAME: &str = "__Secure-codename-run-admin";
const SESSION_SECONDS: i32 = 12 * 60 * 60;
const IDLE_SECONDS: i32 = 2 * 60 * 60;
const FETCH_SITE_HEADER: &str = "sec-fetch-site";
const SAME_ORIGIN: &str = "same-origin";

const DELETE_EXPIRED: &str = "
    DELETE FROM admin_sessions
    WHERE expires_at < now() OR last_used_at < now() - make_interval(secs => $1)
";
const INSERT_SESSION: &str = "
    INSERT INTO admin_sessions (token_hash, admin_id, expires_at)
    VALUES ($1, $2, now() + make_interval(secs => $3))
";
const USE_SESSION: &str = "
    UPDATE admin_sessions SET last_used_at = now()
    FROM admins
    WHERE admin_sessions.token_hash = $1
        AND admins.id = admin_sessions.admin_id
        AND admin_sessions.expires_at > now()
        AND admin_sessions.last_used_at > now() - make_interval(secs => $2)
    RETURNING admins.id, admins.name, admins.role
";
const DELETE_SESSION: &str = "DELETE FROM admin_sessions WHERE token_hash = $1";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
#[sqlx(type_name = "text", rename_all = "lowercase")]
pub enum Role {
    Owner,
    Admin,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct SignedInAdmin {
    pub id: Uuid,
    pub name: String,
    pub role: Role,
}

pub struct SignedInOwner(pub SignedInAdmin);

impl FromRequestParts<AdminState> for SignedInAdmin {
    type Rejection = AdminError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AdminState,
    ) -> Result<Self, Self::Rejection> {
        let token = session_token(&parts.headers).ok_or(AdminErrorCode::SignedOut)?;
        sqlx::query_as(USE_SESSION)
            .bind(token.hash())
            .bind(IDLE_SECONDS)
            .fetch_optional(state.database.pool().await?)
            .await?
            .ok_or_else(|| AdminErrorCode::SignedOut.into())
    }
}

impl FromRequestParts<AdminState> for SignedInOwner {
    type Rejection = AdminError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AdminState,
    ) -> Result<Self, Self::Rejection> {
        let admin = SignedInAdmin::from_request_parts(parts, state).await?;
        if admin.role == Role::Owner {
            Ok(Self(admin))
        } else {
            Err(AdminErrorCode::NotAllowed.into())
        }
    }
}

pub async fn refuse_other_sites(request: Request, next: Next) -> Response {
    let comes_from_the_panel = request
        .headers()
        .get(FETCH_SITE_HEADER)
        .is_some_and(|site| site == SAME_ORIGIN);
    if request.method() == Method::GET || comes_from_the_panel {
        next.run(request).await
    } else {
        AdminError::new(AdminErrorCode::NotAllowed).into_response()
    }
}

pub async fn start(
    connection: &mut PgConnection,
    state: &AdminState,
    admin: SignedInAdmin,
) -> Result<Response, AdminError> {
    let token = PlayerToken::generate().map_err(ApiError::unavailable)?;
    sqlx::query(DELETE_EXPIRED)
        .bind(IDLE_SECONDS)
        .execute(&mut *connection)
        .await?;
    sqlx::query(INSERT_SESSION)
        .bind(token.hash())
        .bind(admin.id)
        .bind(SESSION_SECONDS)
        .execute(connection)
        .await?;
    let cookie = cookie(state, &token.into_text(), SESSION_SECONDS);
    Ok(([(header::SET_COOKIE, cookie)], Json(admin)).into_response())
}

pub async fn read(admin: SignedInAdmin) -> Json<SignedInAdmin> {
    Json(admin)
}

pub async fn end(
    State(state): State<AdminState>,
    headers: HeaderMap,
) -> Result<Response, AdminError> {
    if let Some(token) = session_token(&headers) {
        sqlx::query(DELETE_SESSION)
            .bind(token.hash())
            .execute(state.database.pool().await?)
            .await?;
    }
    let cookie = cookie(&state, "", 0);
    Ok((StatusCode::NO_CONTENT, [(header::SET_COOKIE, cookie)]).into_response())
}

fn cookie(state: &AdminState, value: &str, max_age_seconds: i32) -> String {
    format!(
        "{COOKIE_NAME}={value}; Path={}; Max-Age={max_age_seconds}; HttpOnly; Secure; SameSite=Strict",
        state.cookie_path
    )
}

fn session_token(headers: &HeaderMap) -> Option<PlayerToken> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|cookies| cookies.to_str().ok())
        .flat_map(|cookies| cookies.split(';'))
        .filter_map(|cookie| cookie.trim().split_once('='))
        .find(|(name, _)| *name == COOKIE_NAME)
        .and_then(|(_, value)| PlayerToken::parse(value))
}
