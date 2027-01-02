use crate::{PlayerId, PublicPlayer};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub const TERRITORY_PATH: &str = "/v1/territory";
pub const HEX_PATH: &str = "/v1/hexes/{hex}";
pub const PLACES_PATH: &str = "/v1/places";
pub const BASE_PATH: &str = "/v1/base";
pub const STANDINGS_PATH: &str = "/v1/standings";
pub const REPORTS_PATH: &str = "/v1/reports";

pub const HEX_RESOLUTION: u8 = 11;
pub const TERRITORY_RESOLUTIONS: [u8; 3] = [7, 9, HEX_RESOLUTION];
pub const MAX_TERRITORY_BOX_DEGREES: [f64; 3] = [20.0, 3.0, 0.25];

pub fn hex_path(hex: &str) -> String {
    format!("/v1/hexes/{hex}")
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TerritoryQuery {
    pub west: f64,
    pub south: f64,
    pub east: f64,
    pub north: f64,
    pub resolution: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Territory {
    pub resolution: u8,
    pub owners: Vec<OwnerTerritory>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OwnerTerritory {
    pub owner: PublicPlayer,
    pub hexes: Vec<OwnedHex>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OwnedHex(pub String, pub i32);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HexDetail {
    pub hex: String,
    pub owner: Option<PublicPlayer>,
    pub strength_percent: i32,
    pub fades_at_ms: Option<i64>,
    pub my_progress_percent: i32,
    pub is_base: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PlacesQuery {
    pub west: f64,
    pub south: f64,
    pub east: f64,
    pub north: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Places {
    pub bases: Vec<Base>,
    pub strategic_points: Vec<StrategicPoint>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Base {
    pub owner: PublicPlayer,
    pub hex: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StrategicPoint {
    pub point_id: Uuid,
    pub name: String,
    pub latitude: f64,
    pub longitude: f64,
    pub owner: Option<PublicPlayer>,
    pub level: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PlaceBase {
    pub hex: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Standings {
    pub top: Vec<Standing>,
    pub me: Option<Standing>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Standing {
    pub rank: i64,
    pub player: PublicPlayer,
    pub hexes: i64,
    pub strategic_points: i64,
    pub delivered_goods: i64,
    pub score: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ReportPlayer {
    pub player_id: PlayerId,
    pub reason: ReportReason,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ReportReason {
    Cheating,
    OffensiveName,
}
