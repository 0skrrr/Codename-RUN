use super::token::PlayerToken;
use crate::shared::{api_error::ApiError, database::Database};
use axum::{
    extract::FromRequestParts,
    http::{HeaderMap, header, request::Parts},
};
use codename_run_api_contract::{ErrorCode, PlayerId};
use sqlx::FromRow;
use uuid::Uuid;

const BEARER_PREFIX: &str = "Bearer ";
const DAYS_WITHOUT_USE: i32 = 180;

const FIND_TOKEN: &str = "
    SELECT token.id, token.player_id, token.device = 'app' AS is_app,
        token.last_used_at < now() - interval '1 day' AS is_use_outdated
    FROM player_tokens token
    JOIN players ON players.id = token.player_id
    WHERE token.token_hash = $1
        AND (players.name IS NULL
            OR token.last_used_at > now() - make_interval(days => $2))
";
const REMEMBER_USE: &str = "UPDATE player_tokens SET last_used_at = now() WHERE id = $1";

pub struct AuthenticatedPlayer(pub PlayerId);

pub struct RunSender(pub PlayerId);

pub struct CurrentSession {
    pub player_id: PlayerId,
    pub token_id: Uuid,
}

#[derive(FromRow)]
struct KnownToken {
    id: Uuid,
    player_id: PlayerId,
    is_app: bool,
    is_use_outdated: bool,
}

async fn known_token(headers: &HeaderMap, database: &Database) -> Result<KnownToken, ApiError> {
    let token = bearer_token(headers).ok_or(ApiError(ErrorCode::Unauthorized))?;
    let pool = database.pool().await?;
    let known: KnownToken = sqlx::query_as(FIND_TOKEN)
        .bind(token.hash())
        .bind(DAYS_WITHOUT_USE)
        .fetch_optional(pool)
        .await?
        .ok_or(ApiError(ErrorCode::Unauthorized))?;
    if known.is_use_outdated {
        sqlx::query(REMEMBER_USE)
            .bind(known.id)
            .execute(pool)
            .await?;
    }
    Ok(known)
}

impl FromRequestParts<Database> for RunSender {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        database: &Database,
    ) -> Result<Self, Self::Rejection> {
        let token = known_token(&parts.headers, database).await?;
        Ok(Self(token.player_id))
    }
}

impl FromRequestParts<Database> for CurrentSession {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        database: &Database,
    ) -> Result<Self, Self::Rejection> {
        let token = known_token(&parts.headers, database).await?;
        if !token.is_app {
            return Err(ApiError(ErrorCode::Unauthorized));
        }
        Ok(Self {
            player_id: token.player_id,
            token_id: token.id,
        })
    }
}

impl FromRequestParts<Database> for AuthenticatedPlayer {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        database: &Database,
    ) -> Result<Self, Self::Rejection> {
        let session = CurrentSession::from_request_parts(parts, database).await?;
        Ok(Self(session.player_id))
    }
}

fn bearer_token(headers: &HeaderMap) -> Option<PlayerToken> {
    let value = headers.get(header::AUTHORIZATION)?.to_str().ok()?;
    PlayerToken::parse(value.strip_prefix(BEARER_PREFIX)?)
}
