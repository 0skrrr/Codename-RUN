use super::storage::{self, NewRun, Upload};
use crate::{
    features::players::AuthenticatedPlayer,
    shared::{api_error::ApiError, database::Database},
};
use axum::{
    Json,
    body::Bytes,
    extract::{
        Path, Query, State,
        rejection::{BytesRejection, PathRejection, QueryRejection},
    },
    http::{StatusCode, header},
    response::IntoResponse,
};
use codename_run_api_contract::{ErrorCode, FinishedRun, ListRunsQuery, RunId, RunList};
use tokio::task::spawn_blocking;

const JSON_CONTENT_TYPE: &str = "application/json";

pub async fn upload_run(
    State(database): State<Database>,
    AuthenticatedPlayer(player_id): AuthenticatedPlayer,
    run_id: Result<Path<RunId>, PathRejection>,
    recording: Result<Bytes, BytesRejection>,
) -> Result<StatusCode, ApiError> {
    let Path(run_id) = run_id?;
    let recording = recording?;
    let new_run = spawn_blocking(move || parse_recording(recording))
        .await
        .map_err(ApiError::unavailable)??;
    match storage::save(database.pool().await?, player_id, run_id, &new_run).await? {
        Upload::Stored => Ok(StatusCode::CREATED),
        Upload::AlreadyStored => Ok(StatusCode::OK),
    }
}

fn parse_recording(recording: Bytes) -> Result<NewRun, ApiError> {
    let run: FinishedRun =
        serde_json::from_slice(&recording).map_err(|_| ApiError(ErrorCode::InvalidRequest))?;
    run.check()
        .map_err(|_| ApiError(ErrorCode::InvalidRequest))?;
    Ok(NewRun { run, recording })
}

pub async fn list_runs(
    State(database): State<Database>,
    AuthenticatedPlayer(player_id): AuthenticatedPlayer,
    query: Result<Query<ListRunsQuery>, QueryRejection>,
) -> Result<Json<RunList>, ApiError> {
    let Query(query) = query?;
    let runs = storage::list(database.pool().await?, player_id, query.before).await?;
    Ok(Json(runs))
}

pub async fn read_run(
    State(database): State<Database>,
    AuthenticatedPlayer(player_id): AuthenticatedPlayer,
    run_id: Result<Path<RunId>, PathRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Path(run_id) = run_id?;
    let recording = storage::read(database.pool().await?, player_id, run_id).await?;
    Ok(([(header::CONTENT_TYPE, JSON_CONTENT_TYPE)], recording))
}

pub async fn delete_run(
    State(database): State<Database>,
    AuthenticatedPlayer(player_id): AuthenticatedPlayer,
    run_id: Result<Path<RunId>, PathRejection>,
) -> Result<StatusCode, ApiError> {
    let Path(run_id) = run_id?;
    storage::delete(database.pool().await?, player_id, run_id).await?;
    Ok(StatusCode::NO_CONTENT)
}
