use super::{
    attempts::{self, Limit},
    authentication::AuthenticatedPlayer,
    token::{self, Device, PlayerToken},
};
use crate::shared::{api_error::ApiError, database::Database, json_body::JsonBody};
use axum::{
    Json,
    extract::{Path, State, rejection::PathRejection},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use codename_run_api_contract::{
    ClaimWatchLink, ConfirmWatchLink, ErrorCode, LinkedWatch, PlayerId, Secret, Watch, WatchId,
    WatchLink, WatchList,
};
use sqlx::FromRow;

const CODE_ALPHABET: &[u8; 32] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
const CODE_CHARACTERS: usize = 7;
const LINK_SECONDS: i64 = 600;
const CONFIRM_LIMIT: Limit = Limit {
    attempts: 10,
    minutes: 15,
};
const NEW_LINKS_LIMIT: Limit = Limit {
    attempts: 300,
    minutes: 10,
};

const FORGET_EXPIRED: &str = "DELETE FROM watch_links WHERE expires_at < now() - interval '1 hour'";
const INSERT_LINK: &str = "
    INSERT INTO watch_links (secret_hash, code, expires_at)
    VALUES ($1, $2, now() + make_interval(secs => $3))
";
const CONFIRM_LINK: &str = "
    UPDATE watch_links SET player_id = $2
    WHERE code = $1 AND player_id IS NULL AND expires_at > now()
";
const READ_LINK: &str = "
    SELECT watch_links.player_id, players.name AS player_name
    FROM watch_links LEFT JOIN players ON players.id = watch_links.player_id
    WHERE watch_links.secret_hash = $1 AND watch_links.expires_at > now()
    FOR UPDATE OF watch_links
";
const DELETE_LINK: &str = "DELETE FROM watch_links WHERE secret_hash = $1";
const LIST_WATCHES: &str = "
    SELECT id,
        (extract(epoch FROM created_at) * 1000)::bigint AS linked_at_ms,
        (extract(epoch FROM last_used_at) * 1000)::bigint AS last_used_at_ms
    FROM player_tokens
    WHERE player_id = $1 AND device = 'watch'
    ORDER BY created_at DESC
";
const REMOVE_WATCH: &str =
    "DELETE FROM player_tokens WHERE id = $1 AND player_id = $2 AND device = 'watch'";

#[derive(FromRow)]
struct Link {
    player_id: Option<PlayerId>,
    player_name: Option<String>,
}

#[derive(FromRow)]
struct WatchRow {
    id: WatchId,
    linked_at_ms: i64,
    last_used_at_ms: i64,
}

pub async fn start_link(
    State(database): State<Database>,
) -> Result<(StatusCode, Json<WatchLink>), ApiError> {
    let pool = database.pool().await?;
    attempts::use_one(pool, "watch-links", NEW_LINKS_LIMIT).await?;
    sqlx::query(FORGET_EXPIRED).execute(pool).await?;
    let secret = PlayerToken::generate().map_err(ApiError::unavailable)?;
    let code = new_code()?;
    sqlx::query(INSERT_LINK)
        .bind(secret.hash())
        .bind(&code)
        .bind(LINK_SECONDS as f64)
        .execute(pool)
        .await?;
    let link = WatchLink {
        code,
        link_secret: Secret(secret.into_text()),
        expires_in_seconds: LINK_SECONDS,
    };
    Ok((StatusCode::CREATED, Json(link)))
}

fn new_code() -> Result<String, ApiError> {
    let mut bytes = [0; CODE_CHARACTERS];
    getrandom::fill(&mut bytes).map_err(ApiError::unavailable)?;
    Ok(bytes
        .iter()
        .map(|byte| char::from(CODE_ALPHABET[usize::from(*byte) % CODE_ALPHABET.len()]))
        .collect())
}

pub async fn confirm_link(
    State(database): State<Database>,
    AuthenticatedPlayer(player_id): AuthenticatedPlayer,
    JsonBody(given): JsonBody<ConfirmWatchLink>,
) -> Result<StatusCode, ApiError> {
    let pool = database.pool().await?;
    let subject = format!("watch-code:{player_id}");
    attempts::use_one(pool, &subject, CONFIRM_LIMIT).await?;
    let code: String = given
        .code
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|letter| letter.to_ascii_uppercase())
        .collect();
    let confirmed = sqlx::query(CONFIRM_LINK)
        .bind(code)
        .bind(player_id)
        .execute(pool)
        .await?;
    if confirmed.rows_affected() == 0 {
        return Err(ApiError(ErrorCode::LinkExpired));
    }
    attempts::forget(pool, &subject).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn claim_link(
    State(database): State<Database>,
    JsonBody(given): JsonBody<ClaimWatchLink>,
) -> Result<Response, ApiError> {
    let secret =
        PlayerToken::parse(&given.link_secret.0).ok_or(ApiError(ErrorCode::LinkExpired))?;
    let mut transaction = database.pool().await?.begin().await?;
    let link: Link = sqlx::query_as(READ_LINK)
        .bind(secret.hash())
        .fetch_optional(&mut *transaction)
        .await?
        .ok_or(ApiError(ErrorCode::LinkExpired))?;
    let Some(player_id) = link.player_id else {
        return Ok(StatusCode::ACCEPTED.into_response());
    };
    sqlx::query(DELETE_LINK)
        .bind(secret.hash())
        .execute(&mut *transaction)
        .await?;
    let token = token::issue(&mut *transaction, player_id, Device::Watch).await?;
    transaction.commit().await?;
    let watch = LinkedWatch {
        token,
        player_name: link.player_name,
    };
    Ok(Json(watch).into_response())
}

pub async fn list_watches(
    State(database): State<Database>,
    AuthenticatedPlayer(player_id): AuthenticatedPlayer,
) -> Result<Json<WatchList>, ApiError> {
    let rows: Vec<WatchRow> = sqlx::query_as(LIST_WATCHES)
        .bind(player_id)
        .fetch_all(database.pool().await?)
        .await?;
    let watches = rows
        .into_iter()
        .map(|row| Watch {
            watch_id: row.id,
            linked_at_ms: row.linked_at_ms,
            last_used_at_ms: row.last_used_at_ms,
        })
        .collect();
    Ok(Json(WatchList { watches }))
}

pub async fn remove_watch(
    State(database): State<Database>,
    AuthenticatedPlayer(player_id): AuthenticatedPlayer,
    watch_id: Result<Path<WatchId>, PathRejection>,
) -> Result<StatusCode, ApiError> {
    let Path(watch_id) = watch_id?;
    sqlx::query(REMOVE_WATCH)
        .bind(watch_id)
        .bind(player_id)
        .execute(database.pool().await?)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}
