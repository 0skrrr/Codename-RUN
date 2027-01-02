mod areas;

use crate::shared::api_error::ApiError;
use areas::AREAS;
use axum::{
    Json, Router,
    extract::{Path, rejection::PathRejection},
    http::header,
    response::{IntoResponse, Response},
    routing::get,
};
use codename_run_api_contract::{ErrorCode, MAP_AREA_PATH, MAP_AREAS_PATH, MapAreaList};

pub fn routes() -> Router {
    Router::new()
        .route(MAP_AREAS_PATH, get(list_areas))
        .route(MAP_AREA_PATH, get(read_area))
}

async fn list_areas() -> Json<MapAreaList> {
    Json(MapAreaList {
        areas: AREAS.iter().map(|area| area.summary.clone()).collect(),
    })
}

async fn read_area(path: Result<Path<String>, PathRejection>) -> Result<Response, ApiError> {
    let Path(area_id) = path?;
    let area = AREAS
        .iter()
        .find(|area| area.summary.id == area_id)
        .ok_or(ApiError(ErrorCode::MapAreaNotFound))?;
    let headers = [
        (header::CONTENT_TYPE, "application/json"),
        (header::CONTENT_ENCODING, "gzip"),
    ];
    Ok((headers, area.packed).into_response())
}
