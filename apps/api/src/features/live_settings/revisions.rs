use super::{setting_catalog, text_catalog};
use crate::shared::api_error::ApiError;
use codename_run_live_settings::{Problem, SettingsDocument};
use serde::Serialize;
use sqlx::{FromRow, PgConnection, PgExecutor, types::Json};

const REVISIONS_PER_PAGE: i64 = 30;
const BEFORE_THE_FIRST_REVISION: i64 = 0;

const READ_CURRENT: &str =
    "SELECT revision, document FROM settings_revisions ORDER BY revision DESC LIMIT 1";
const READ_DOCUMENT: &str = "SELECT document FROM settings_revisions WHERE revision = $1";
const INSERT_REVISION: &str = "
    INSERT INTO settings_revisions (revision, document, admin_name, note, restored_revision)
    VALUES ($1, $2, $3, $4, $5)
    ON CONFLICT (revision) DO NOTHING
";
const LIST_REVISIONS: &str = "
    SELECT revision, document, admin_name, note, restored_revision,
        (extract(epoch FROM published_at) * 1000)::bigint AS published_at_ms
    FROM settings_revisions
    WHERE $1::bigint IS NULL OR revision < $1
    ORDER BY revision DESC
    LIMIT $2
";

#[derive(Debug, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Revision {
    revision: i64,
    document: Json<SettingsDocument>,
    admin_name: String,
    note: String,
    restored_revision: Option<i64>,
    published_at_ms: i64,
}

pub struct NewRevision<'a> {
    pub based_on: i64,
    pub document: SettingsDocument,
    pub admin_name: &'a str,
    pub note: &'a str,
    pub restored_revision: Option<i64>,
}

pub enum PublishError {
    ChangedMeanwhile,
    Refused(Vec<Problem>),
    Failed(ApiError),
}

impl<T: Into<ApiError>> From<T> for PublishError {
    fn from(error: T) -> Self {
        Self::Failed(error.into())
    }
}

pub async fn current_document(
    executor: impl PgExecutor<'_>,
) -> Result<(i64, SettingsDocument), ApiError> {
    let current: Option<(i64, Json<SettingsDocument>)> = sqlx::query_as(READ_CURRENT)
        .fetch_optional(executor)
        .await?;
    Ok(current.map_or_else(
        || (BEFORE_THE_FIRST_REVISION, SettingsDocument::default()),
        |(revision, Json(document))| (revision, document),
    ))
}

pub async fn read(
    executor: impl PgExecutor<'_>,
    revision: i64,
) -> Result<Option<SettingsDocument>, ApiError> {
    if revision == BEFORE_THE_FIRST_REVISION {
        return Ok(Some(SettingsDocument::default()));
    }
    let document: Option<Json<SettingsDocument>> = sqlx::query_scalar(READ_DOCUMENT)
        .bind(revision)
        .fetch_optional(executor)
        .await?;
    Ok(document.map(|Json(document)| document))
}

pub async fn recent(
    executor: impl PgExecutor<'_>,
    before: Option<i64>,
) -> Result<Vec<Revision>, ApiError> {
    Ok(sqlx::query_as(LIST_REVISIONS)
        .bind(before)
        .bind(REVISIONS_PER_PAGE)
        .fetch_all(executor)
        .await?)
}

pub async fn publish(
    connection: &mut PgConnection,
    new: NewRevision<'_>,
) -> Result<i64, PublishError> {
    let (settings, texts) = (setting_catalog()?, text_catalog()?);
    let problems = new.document.problems(settings, texts);
    if !problems.is_empty() {
        return Err(PublishError::Refused(problems));
    }
    let (current, _) = current_document(&mut *connection).await?;
    if current != new.based_on {
        return Err(PublishError::ChangedMeanwhile);
    }
    let revision = current + 1;
    let inserted = sqlx::query(INSERT_REVISION)
        .bind(revision)
        .bind(Json(new.document.without_defaults(settings, texts)))
        .bind(new.admin_name)
        .bind(new.note)
        .bind(
            new.restored_revision
                .filter(|restored| *restored > BEFORE_THE_FIRST_REVISION),
        )
        .execute(connection)
        .await?;
    if inserted.rows_affected() == 0 {
        return Err(PublishError::ChangedMeanwhile);
    }
    Ok(revision)
}
