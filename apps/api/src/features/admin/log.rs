use super::{AdminState, error::AdminError, session::SignedInAdmin};
use crate::shared::api_error::ApiError;
use axum::{
    Json,
    extract::{Query, State, rejection::QueryRejection},
};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgConnection};

const ENTRIES_PER_PAGE: i64 = 50;

const INSERT_ENTRY: &str =
    "INSERT INTO admin_log (admin_name, action, target, note) VALUES ($1, $2, $3, $4)";
const LIST_ENTRIES: &str = "
    SELECT id, (extract(epoch FROM happened_at) * 1000)::bigint AS happened_at_ms,
        admin_name, action, target, note
    FROM admin_log
    WHERE $1::bigint IS NULL OR id < $1
    ORDER BY id DESC
    LIMIT $2
";

#[derive(Debug, Clone, Copy)]
pub enum Action {
    AdminInvited,
    AdminInviteRenewed,
    AdminJoined,
    AdminRemoved,
    SignedIn,
    SettingsPublished,
    SettingsRestored,
    HeldRunOpened,
    RunApproved,
    RunRejected,
    RunRevoked,
    PlayerSuspended,
    PlayerRestored,
    PlayerRenamed,
    PlayerPasswordReset,
    PlayerDeleted,
    ReportClosed,
    PointAdded,
    PointChanged,
    PointRemoved,
}

impl Action {
    fn as_text(self) -> &'static str {
        match self {
            Self::AdminInvited => "adminInvited",
            Self::AdminInviteRenewed => "adminInviteRenewed",
            Self::AdminJoined => "adminJoined",
            Self::AdminRemoved => "adminRemoved",
            Self::SignedIn => "signedIn",
            Self::SettingsPublished => "settingsPublished",
            Self::SettingsRestored => "settingsRestored",
            Self::HeldRunOpened => "heldRunOpened",
            Self::RunApproved => "runApproved",
            Self::RunRejected => "runRejected",
            Self::RunRevoked => "runRevoked",
            Self::PlayerSuspended => "playerSuspended",
            Self::PlayerRestored => "playerRestored",
            Self::PlayerRenamed => "playerRenamed",
            Self::PlayerPasswordReset => "playerPasswordReset",
            Self::PlayerDeleted => "playerDeleted",
            Self::ReportClosed => "reportClosed",
            Self::PointAdded => "pointAdded",
            Self::PointChanged => "pointChanged",
            Self::PointRemoved => "pointRemoved",
        }
    }
}

pub struct Entry<'a> {
    pub admin_name: &'a str,
    pub action: Action,
    pub target: &'a str,
    pub note: &'a str,
}

pub async fn write(connection: &mut PgConnection, entry: Entry<'_>) -> Result<(), sqlx::Error> {
    sqlx::query(INSERT_ENTRY)
        .bind(entry.admin_name)
        .bind(entry.action.as_text())
        .bind(entry.target)
        .bind(entry.note)
        .execute(connection)
        .await?;
    Ok(())
}

#[derive(Debug, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct WrittenEntry {
    id: i64,
    happened_at_ms: i64,
    admin_name: String,
    action: String,
    target: String,
    note: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PageQuery {
    pub before: Option<i64>,
}

pub async fn list(
    State(state): State<AdminState>,
    _admin: SignedInAdmin,
    query: Result<Query<PageQuery>, QueryRejection>,
) -> Result<Json<Vec<WrittenEntry>>, AdminError> {
    let Query(page) = query.map_err(ApiError::from)?;
    let entries = sqlx::query_as(LIST_ENTRIES)
        .bind(page.before)
        .bind(ENTRIES_PER_PAGE)
        .fetch_all(state.database.pool().await?)
        .await?;
    Ok(Json(entries))
}
