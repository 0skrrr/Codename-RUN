use super::{PathInput, from_path, write_log};
use crate::features::{
    admin::{
        AdminState,
        error::{AdminError, AdminErrorCode, Input},
        log::Action,
        note::Note,
        session::SignedInAdmin,
    },
    moderation::{self, PointRecord},
};
use axum::{Json, extract::State, http::StatusCode};
use codename_run_api_contract::StrategicPointChange;
use sqlx::PgConnection;
use uuid::Uuid;

pub async fn list(
    State(state): State<AdminState>,
    _admin: SignedInAdmin,
) -> Result<Json<Vec<PointRecord>>, AdminError> {
    let mut connection = state.database.pool().await?.acquire().await?;
    Ok(Json(moderation::list_points(&mut connection).await?))
}

pub async fn add(
    State(state): State<AdminState>,
    admin: SignedInAdmin,
    Input(point): Input<StrategicPointChange>,
) -> Result<StatusCode, AdminError> {
    let mut transaction = state.database.pool().await?.begin().await?;
    moderation::add_point(&mut transaction, &point).await?;
    log_point(&mut transaction, &admin, Action::PointAdded, &point.name).await?;
    transaction.commit().await?;
    Ok(StatusCode::CREATED)
}

pub async fn change(
    State(state): State<AdminState>,
    admin: SignedInAdmin,
    path: PathInput<Uuid>,
    Input(point): Input<StrategicPointChange>,
) -> Result<StatusCode, AdminError> {
    let point_id = from_path(path)?;
    let mut transaction = state.database.pool().await?.begin().await?;
    moderation::change_point(&mut transaction, point_id, &point).await?;
    log_point(&mut transaction, &admin, Action::PointChanged, &point.name).await?;
    transaction.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn remove(
    State(state): State<AdminState>,
    admin: SignedInAdmin,
    path: PathInput<Uuid>,
) -> Result<StatusCode, AdminError> {
    let point_id = from_path(path)?;
    let mut transaction = state.database.pool().await?.begin().await?;
    let point = moderation::list_points(&mut transaction)
        .await?
        .into_iter()
        .find(|point| point.id == point_id)
        .ok_or(AdminErrorCode::NotFound)?;
    moderation::remove_point(&mut transaction, point_id).await?;
    log_point(&mut transaction, &admin, Action::PointRemoved, &point.name).await?;
    transaction.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn log_point(
    connection: &mut PgConnection,
    admin: &SignedInAdmin,
    action: Action,
    name: &str,
) -> Result<(), AdminError> {
    write_log(connection, admin, action, name.trim(), &Note::default()).await
}
