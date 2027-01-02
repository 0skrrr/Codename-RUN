use super::{assembly::assemble, storage, track_part::TrackPart};
use crate::{
    features::{
        players::AuthenticatedPlayer,
        runs::{self, NewRun},
    },
    shared::{api_error::ApiError, database::Database},
};
use axum::{
    Json,
    body::Bytes,
    extract::{
        Path, State,
        rejection::{BytesRejection, PathRejection},
    },
};
use base64::{Engine, prelude::BASE64_STANDARD};
use codename_run_api_contract::{
    ErrorCode, FinishedWatchRun, MAX_WATCH_RUN_PARTS, Received, RunId, WatchRunPart,
};
use serde::de::DeserializeOwned;

pub async fn receive_part(
    State(database): State<Database>,
    AuthenticatedPlayer(player_id): AuthenticatedPlayer,
    path: Result<Path<(RunId, u16)>, PathRejection>,
    body: Result<Bytes, BytesRejection>,
) -> Result<Json<Received>, ApiError> {
    let Path((run_id, part_index)) = path?;
    let part: WatchRunPart = parse(&body?)?;
    let track = BASE64_STANDARD
        .decode(part.track)
        .ok()
        .filter(|track| part_index < MAX_WATCH_RUN_PARTS && TrackPart::parse(track).is_some())
        .ok_or(ApiError(ErrorCode::InvalidRequest))?;
    let pool = database.pool().await?;
    storage::save_part(pool, player_id, run_id, to_database(part_index)?, &track).await?;
    Ok(Json(Received {}))
}

pub async fn finish_run(
    State(database): State<Database>,
    AuthenticatedPlayer(player_id): AuthenticatedPlayer,
    run_id: Result<Path<RunId>, PathRejection>,
    body: Result<Bytes, BytesRejection>,
) -> Result<Json<Received>, ApiError> {
    let Path(run_id) = run_id?;
    let finished: FinishedWatchRun = parse(&body?)?;
    if finished.part_count > MAX_WATCH_RUN_PARTS {
        return Err(ApiError(ErrorCode::InvalidRequest));
    }
    let pool = database.pool().await?;
    if !storage::is_run_stored(pool, player_id, run_id).await? {
        let part_count = to_database(finished.part_count)?;
        let parts = storage::read_parts(pool, player_id, run_id, part_count).await?;
        let run = assemble(finished, &parts).ok_or(ApiError(ErrorCode::InvalidRequest))?;
        let recording = serde_json::to_vec(&run)
            .map_err(ApiError::unavailable)?
            .into();
        runs::store_and_score(&database, player_id, run_id, NewRun { run, recording }).await?;
    }
    storage::delete_parts(pool, player_id, run_id).await?;
    Ok(Json(Received {}))
}

fn parse<T: DeserializeOwned>(body: &[u8]) -> Result<T, ApiError> {
    serde_json::from_slice(body).map_err(|_| ApiError(ErrorCode::InvalidRequest))
}

fn to_database(part_number: u16) -> Result<i16, ApiError> {
    i16::try_from(part_number).map_err(|_| ApiError(ErrorCode::InvalidRequest))
}
