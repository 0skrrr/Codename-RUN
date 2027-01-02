use super::storage::{self, NewRun, Upload};
use crate::{
    features::{
        live_settings,
        players::{AuthenticatedPlayer, RunSender},
        scoring,
    },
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
use codename_run_api_contract::{
    ErrorCode, FinishedRun, ListRunsQuery, PlayerId, RunId, RunList, RunResult,
};
use tokio::task::spawn_blocking;

const UPLOADS_SWITCH: &str = "app.switches.uploadsEnabled";
const JSON_CONTENT_TYPE: &str = "application/json";

pub async fn upload_run(
    State(database): State<Database>,
    RunSender(player_id): RunSender,
    run_id: Result<Path<RunId>, PathRejection>,
    recording: Result<Bytes, BytesRejection>,
) -> Result<StatusCode, ApiError> {
    let Path(run_id) = run_id?;
    let recording = recording?;
    let new_run = spawn_blocking(move || parse_recording(recording))
        .await
        .map_err(ApiError::unavailable)??;
    match store_and_score(&database, player_id, run_id, new_run).await? {
        Upload::Stored => Ok(StatusCode::CREATED),
        Upload::AlreadyStored => Ok(StatusCode::OK),
    }
}

pub async fn store_and_score(
    database: &Database,
    player_id: PlayerId,
    run_id: RunId,
    new_run: NewRun,
) -> Result<Upload, ApiError> {
    let pool = database.pool().await?;
    if !live_settings::current(pool).await?.is_on(UPLOADS_SWITCH) {
        return Err(ApiError(ErrorCode::Unavailable));
    }
    let upload = storage::save(pool, player_id, run_id, &new_run).await?;
    if let Err(ApiError(code)) = scoring::score_waiting(pool).await {
        eprintln!("A run is stored but not scored yet: {code:?}");
    }
    Ok(upload)
}

pub async fn read_run_result(
    State(database): State<Database>,
    RunSender(player_id): RunSender,
    run_id: Result<Path<RunId>, PathRejection>,
) -> Result<Json<RunResult>, ApiError> {
    let Path(run_id) = run_id?;
    let result = scoring::read_result(database.pool().await?, player_id, run_id).await?;
    Ok(Json(result))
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
