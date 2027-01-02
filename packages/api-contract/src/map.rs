use serde::{Deserialize, Serialize};

pub const MAP_AREAS_PATH: &str = "/v1/map/areas";
pub const MAP_AREA_PATH: &str = "/v1/map/areas/{area_id}";

pub fn map_area_path(area_id: &str) -> String {
    format!("{MAP_AREAS_PATH}/{area_id}")
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MapBounds {
    pub west: f64,
    pub south: f64,
    pub east: f64,
    pub north: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MapPosition {
    pub longitude: f64,
    pub latitude: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MapArea {
    pub id: String,
    pub name: String,
    pub version: String,
    pub bounds: MapBounds,
    pub center: MapPosition,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MapAreaList {
    pub areas: Vec<MapArea>,
}
