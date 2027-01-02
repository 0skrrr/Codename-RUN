use super::{
    AdminState,
    error::{AdminError, AdminErrorCode, Input},
    invites,
    log::{self, Action, Entry},
    session::{Role, SignedInAdmin, SignedInOwner},
    sign_in::normal_name,
};
use axum::{
    Json,
    extract::{Path, State, rejection::PathRejection},
    http::StatusCode,
};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgConnection};
use uuid::Uuid;

const MAX_NAME_LENGTH: usize = 40;
const MIN_NAME_LENGTH: usize = 3;
const SERVER_COMMAND: &str = "server command";

const LIST_ADMINS: &str = "
    SELECT id, name, role, password_hash IS NOT NULL AS has_joined,
        (SELECT (extract(epoch FROM max(last_used_at)) * 1000)::bigint
            FROM admin_sessions WHERE admin_id = admins.id) AS last_used_at_ms
    FROM admins ORDER BY name
";
const INSERT_ADMIN: &str =
    "INSERT INTO admins (id, name, role) VALUES ($1, $2, $3) ON CONFLICT (name) DO NOTHING";
const FIND_NAME: &str = "SELECT name FROM admins WHERE id = $1";
const DELETE_ADMIN: &str = "DELETE FROM admins WHERE id = $1 RETURNING name";
const SAVE_OWNER: &str = "
    INSERT INTO admins (id, name, role) VALUES ($1, $2, 'owner')
    ON CONFLICT (name) DO UPDATE SET role = 'owner'
    RETURNING id
";

#[derive(Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct AdminSummary {
    id: Uuid,
    name: String,
    role: Role,
    has_joined: bool,
    last_used_at_ms: Option<i64>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NewAdmin {
    name: String,
    role: Role,
}

#[derive(Serialize)]
pub struct CreatedInvite {
    token: String,
}

pub async fn list(
    State(state): State<AdminState>,
    _admin: SignedInAdmin,
) -> Result<Json<Vec<AdminSummary>>, AdminError> {
    let admins = sqlx::query_as(LIST_ADMINS)
        .fetch_all(state.database.pool().await?)
        .await?;
    Ok(Json(admins))
}

pub async fn add(
    State(state): State<AdminState>,
    SignedInOwner(owner): SignedInOwner,
    Input(new_admin): Input<NewAdmin>,
) -> Result<(StatusCode, Json<CreatedInvite>), AdminError> {
    let name = checked_name(&new_admin.name)?;
    let id = Uuid::new_v4();
    let mut transaction = state.database.pool().await?.begin().await?;
    let inserted = sqlx::query(INSERT_ADMIN)
        .bind(id)
        .bind(&name)
        .bind(new_admin.role)
        .execute(&mut *transaction)
        .await?;
    if inserted.rows_affected() == 0 {
        return Err(AdminErrorCode::AdminExists.into());
    }
    let token = invites::create(&mut transaction, id).await?;
    write_log(&mut transaction, &owner.name, Action::AdminInvited, &name).await?;
    transaction.commit().await?;
    Ok((StatusCode::CREATED, Json(CreatedInvite { token })))
}

pub async fn renew_invite(
    State(state): State<AdminState>,
    SignedInOwner(owner): SignedInOwner,
    id: Result<Path<Uuid>, PathRejection>,
) -> Result<Json<CreatedInvite>, AdminError> {
    let Path(id) = id.map_err(|_| AdminErrorCode::InvalidRequest)?;
    let mut transaction = state.database.pool().await?.begin().await?;
    let name: String = sqlx::query_scalar(FIND_NAME)
        .bind(id)
        .fetch_optional(&mut *transaction)
        .await?
        .ok_or(AdminErrorCode::NotFound)?;
    let token = invites::create(&mut transaction, id).await?;
    write_log(
        &mut transaction,
        &owner.name,
        Action::AdminInviteRenewed,
        &name,
    )
    .await?;
    transaction.commit().await?;
    Ok(Json(CreatedInvite { token }))
}

pub async fn remove(
    State(state): State<AdminState>,
    SignedInOwner(owner): SignedInOwner,
    id: Result<Path<Uuid>, PathRejection>,
) -> Result<StatusCode, AdminError> {
    let Path(id) = id.map_err(|_| AdminErrorCode::InvalidRequest)?;
    if id == owner.id {
        return Err(AdminErrorCode::CannotRemoveYourself.into());
    }
    let mut transaction = state.database.pool().await?.begin().await?;
    let name: String = sqlx::query_scalar(DELETE_ADMIN)
        .bind(id)
        .fetch_optional(&mut *transaction)
        .await?
        .ok_or(AdminErrorCode::NotFound)?;
    write_log(&mut transaction, &owner.name, Action::AdminRemoved, &name).await?;
    transaction.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn invite_owner(connection: &mut PgConnection, name: &str) -> Result<String, AdminError> {
    let name = checked_name(name)?;
    let id: Uuid = sqlx::query_scalar(SAVE_OWNER)
        .bind(Uuid::new_v4())
        .bind(&name)
        .fetch_one(&mut *connection)
        .await?;
    let token = invites::create(connection, id).await?;
    write_log(connection, SERVER_COMMAND, Action::AdminInvited, &name).await?;
    Ok(token)
}

fn checked_name(name: &str) -> Result<String, AdminError> {
    let name = normal_name(name);
    let is_valid = (MIN_NAME_LENGTH..=MAX_NAME_LENGTH).contains(&name.len())
        && name
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || "._-@".contains(character));
    is_valid
        .then_some(name)
        .ok_or_else(|| AdminErrorCode::InvalidRequest.into())
}

async fn write_log(
    connection: &mut PgConnection,
    admin_name: &str,
    action: Action,
    target: &str,
) -> Result<(), sqlx::Error> {
    let entry = Entry {
        admin_name,
        action,
        target,
        note: "",
    };
    log::write(connection, entry).await
}
