use super::{
    AdminState,
    error::{AdminError, AdminErrorCode, Input},
    log::{self, Action, Entry},
    one_time_codes::{self, AuthenticatorSetup},
    passwords,
    session::{self, Role, SignedInAdmin},
};
use crate::{features::players::PlayerToken, shared::api_error::ApiError};
use axum::{Json, extract::State, response::Response};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgConnection, PgExecutor};
use uuid::Uuid;

const INVITE_HOURS: i32 = 24;

const SAVE_INVITE: &str = "
    INSERT INTO admin_invites (admin_id, token_hash, code_secret, expires_at)
    VALUES ($1, $2, $3, now() + make_interval(hours => $4))
    ON CONFLICT (admin_id) DO UPDATE SET
        token_hash = excluded.token_hash,
        code_secret = excluded.code_secret,
        expires_at = excluded.expires_at
";
const FIND_INVITE: &str = "
    SELECT admins.id, admins.name, admins.role, admin_invites.code_secret
    FROM admin_invites JOIN admins ON admins.id = admin_invites.admin_id
    WHERE admin_invites.token_hash = $1 AND admin_invites.expires_at > now()
";
const DELETE_INVITE: &str = "DELETE FROM admin_invites WHERE token_hash = $1";
const END_SESSIONS: &str = "DELETE FROM admin_sessions WHERE admin_id = $1";
const SET_CREDENTIALS: &str = "
    UPDATE admins SET password_hash = $2, code_secret = $3, last_code_step = $4 WHERE id = $1
";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OpenInvite {
    token: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AcceptInvite {
    token: String,
    password: String,
    code: String,
}

#[derive(Serialize)]
pub struct OpenedInvite {
    name: String,
    role: Role,
    authenticator: AuthenticatorSetup,
}

#[derive(FromRow)]
struct Invite {
    id: Uuid,
    name: String,
    role: Role,
    code_secret: Vec<u8>,
}

pub async fn create(connection: &mut PgConnection, admin_id: Uuid) -> Result<String, ApiError> {
    let token = PlayerToken::generate().map_err(ApiError::unavailable)?;
    sqlx::query(SAVE_INVITE)
        .bind(admin_id)
        .bind(token.hash())
        .bind(one_time_codes::new_secret()?)
        .bind(INVITE_HOURS)
        .execute(connection)
        .await?;
    Ok(token.into_text())
}

pub async fn open(
    State(state): State<AdminState>,
    Input(request): Input<OpenInvite>,
) -> Result<Json<OpenedInvite>, AdminError> {
    let token = parse(&request.token)?;
    let invite = find(state.database.pool().await?, &token).await?;
    Ok(Json(OpenedInvite {
        authenticator: one_time_codes::setup(&invite.name, invite.code_secret)?,
        name: invite.name,
        role: invite.role,
    }))
}

pub async fn accept(
    State(state): State<AdminState>,
    Input(request): Input<AcceptInvite>,
) -> Result<Response, AdminError> {
    let token = parse(&request.token)?;
    let pool = state.database.pool().await?;
    let invite = find(pool, &token).await?;
    let secret = invite.code_secret.clone();
    let step = one_time_codes::matching_step(&invite.name, secret, &request.code)?
        .ok_or(AdminErrorCode::CodeRefused)?;
    let password_hash = passwords::hash(&invite.name, request.password).await?;

    let mut transaction = pool.begin().await?;
    let deleted = sqlx::query(DELETE_INVITE)
        .bind(token.hash())
        .execute(&mut *transaction)
        .await?;
    if deleted.rows_affected() == 0 {
        return Err(AdminErrorCode::InviteNotValid.into());
    }
    sqlx::query(SET_CREDENTIALS)
        .bind(invite.id)
        .bind(password_hash)
        .bind(invite.code_secret)
        .bind(step)
        .execute(&mut *transaction)
        .await?;
    sqlx::query(END_SESSIONS)
        .bind(invite.id)
        .execute(&mut *transaction)
        .await?;
    let entry = Entry {
        admin_name: &invite.name,
        action: Action::AdminJoined,
        target: &invite.name,
        note: "",
    };
    log::write(&mut transaction, entry).await?;
    let admin = SignedInAdmin {
        id: invite.id,
        name: invite.name,
        role: invite.role,
    };
    let response = session::start(&mut transaction, &state, admin).await?;
    transaction.commit().await?;
    Ok(response)
}

fn parse(token: &str) -> Result<PlayerToken, AdminError> {
    PlayerToken::parse(token).ok_or_else(|| AdminErrorCode::InviteNotValid.into())
}

async fn find(executor: impl PgExecutor<'_>, token: &PlayerToken) -> Result<Invite, AdminError> {
    sqlx::query_as(FIND_INVITE)
        .bind(token.hash())
        .fetch_optional(executor)
        .await?
        .ok_or_else(|| AdminErrorCode::InviteNotValid.into())
}
