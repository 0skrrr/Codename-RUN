use super::{
    AdminState,
    error::{AdminError, AdminErrorCode, Input},
    log::{self, Action, Entry, PageQuery},
    session::SignedInAdmin,
};
use crate::{
    features::live_settings::{self, NewRevision, Revision, looks, setting_catalog, text_catalog},
    shared::api_error::ApiError,
};
use axum::{
    Json,
    extract::{
        Path, Query, State,
        rejection::{PathRejection, QueryRejection},
    },
    http::StatusCode,
};
use codename_run_live_settings::{Look, Problem, SettingGroup, SettingsDocument, TextOverrides};
use serde::{Deserialize, Serialize};

const MAX_NOTE_LENGTH: usize = 200;

#[derive(Serialize)]
pub struct SettingsOverview {
    groups: &'static [SettingGroup],
    texts: &'static TextOverrides,
    looks: &'static [Look],
    revision: i64,
    document: SettingsDocument,
}

#[derive(Serialize)]
pub struct CheckResult {
    problems: Vec<Problem>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Publication {
    based_on: i64,
    note: String,
    document: SettingsDocument,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Restoration {
    based_on: i64,
}

#[derive(Serialize)]
pub struct Published {
    revision: i64,
}

pub async fn read(
    State(state): State<AdminState>,
    _admin: SignedInAdmin,
) -> Result<Json<SettingsOverview>, AdminError> {
    let (settings, texts) = (setting_catalog()?, text_catalog()?);
    let (revision, document) =
        live_settings::current_document(state.database.pool().await?).await?;
    Ok(Json(SettingsOverview {
        groups: settings.groups(),
        texts: texts.by_language(),
        looks: looks()?,
        revision,
        document: document.usable(settings, texts),
    }))
}

pub async fn check(
    _admin: SignedInAdmin,
    Input(document): Input<SettingsDocument>,
) -> Result<Json<CheckResult>, AdminError> {
    let problems = document.problems(setting_catalog()?, text_catalog()?);
    Ok(Json(CheckResult { problems }))
}

pub async fn list_revisions(
    State(state): State<AdminState>,
    _admin: SignedInAdmin,
    query: Result<Query<PageQuery>, QueryRejection>,
) -> Result<Json<Vec<Revision>>, AdminError> {
    let Query(page) = query.map_err(ApiError::from)?;
    let revisions = live_settings::recent(state.database.pool().await?, page.before).await?;
    Ok(Json(revisions))
}

pub async fn publish(
    State(state): State<AdminState>,
    admin: SignedInAdmin,
    Input(publication): Input<Publication>,
) -> Result<(StatusCode, Json<Published>), AdminError> {
    let note = publication.note.trim();
    if note.chars().count() > MAX_NOTE_LENGTH {
        return Err(AdminErrorCode::InvalidRequest.into());
    }
    let new_revision = NewRevision {
        based_on: publication.based_on,
        document: publication.document,
        admin_name: &admin.name,
        note,
        restored_revision: None,
    };
    save(&state, new_revision, Action::SettingsPublished).await
}

pub async fn restore(
    State(state): State<AdminState>,
    admin: SignedInAdmin,
    revision: Result<Path<i64>, PathRejection>,
    Input(restoration): Input<Restoration>,
) -> Result<(StatusCode, Json<Published>), AdminError> {
    let Path(revision) = revision.map_err(|_| AdminErrorCode::InvalidRequest)?;
    let document = live_settings::read(state.database.pool().await?, revision)
        .await?
        .ok_or(AdminErrorCode::NotFound)?;
    let new_revision = NewRevision {
        based_on: restoration.based_on,
        document: document.usable(setting_catalog()?, text_catalog()?),
        admin_name: &admin.name,
        note: "",
        restored_revision: Some(revision),
    };
    save(&state, new_revision, Action::SettingsRestored).await
}

async fn save(
    state: &AdminState,
    new_revision: NewRevision<'_>,
    action: Action,
) -> Result<(StatusCode, Json<Published>), AdminError> {
    let (admin_name, note) = (new_revision.admin_name, new_revision.note);
    let restored = new_revision.restored_revision;
    let mut transaction = state.database.pool().await?.begin().await?;
    let revision = live_settings::publish(&mut transaction, new_revision).await?;
    let entry = Entry {
        admin_name,
        action,
        target: &restored.unwrap_or(revision).to_string(),
        note,
    };
    log::write(&mut transaction, entry).await?;
    transaction.commit().await?;
    Ok((StatusCode::CREATED, Json(Published { revision })))
}
