use super::{ListQuery, PathInput, QueryInput, from_path, from_query, write_log};
use crate::features::{
    admin::{
        AdminState,
        error::{AdminError, Input},
        log::Action,
        note::Explanation,
        session::SignedInAdmin,
    },
    moderation,
};
use axum::{Json, extract::State, http::StatusCode};
use codename_run_api_contract::PlayerReport;
use uuid::Uuid;

pub async fn list(
    State(state): State<AdminState>,
    _admin: SignedInAdmin,
    query: QueryInput<ListQuery>,
) -> Result<Json<Vec<PlayerReport>>, AdminError> {
    let offset = from_query(query)?.offset;
    let mut connection = state.database.pool().await?.acquire().await?;
    Ok(Json(
        moderation::list_reports(&mut connection, offset).await?,
    ))
}

pub async fn close(
    State(state): State<AdminState>,
    admin: SignedInAdmin,
    path: PathInput<Uuid>,
    Input(Explanation { note }): Input<Explanation>,
) -> Result<StatusCode, AdminError> {
    let report_id = from_path(path)?;
    let mut transaction = state.database.pool().await?.begin().await?;
    moderation::close_report(&mut transaction, report_id).await?;
    let (action, target) = (Action::ReportClosed, report_id.to_string());
    write_log(&mut transaction, &admin, action, &target, &note).await?;
    transaction.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}
