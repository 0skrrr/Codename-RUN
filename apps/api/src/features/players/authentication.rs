use super::token::PlayerToken;
use crate::shared::{api_error::ApiError, database::Database};
use axum::{
    extract::FromRequestParts,
    http::{HeaderMap, header, request::Parts},
};
use codename_run_api_contract::{ErrorCode, PlayerId};

const BEARER_PREFIX: &str = "Bearer ";

pub struct AuthenticatedPlayer(pub PlayerId);

impl FromRequestParts<Database> for AuthenticatedPlayer {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        database: &Database,
    ) -> Result<Self, Self::Rejection> {
        let token = bearer_token(&parts.headers).ok_or(ApiError(ErrorCode::Unauthorized))?;
        sqlx::query_scalar("SELECT id FROM players WHERE token_hash = $1")
            .bind(token.hash())
            .fetch_optional(database.pool().await?)
            .await?
            .map(Self)
            .ok_or(ApiError(ErrorCode::Unauthorized))
    }
}

fn bearer_token(headers: &HeaderMap) -> Option<PlayerToken> {
    let value = headers.get(header::AUTHORIZATION)?.to_str().ok()?;
    PlayerToken::parse(value.strip_prefix(BEARER_PREFIX)?)
}
