use super::cheats::Cheat;
use codename_run_api_contract::{Activity, Platform};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Strategy {
    Habit,
    Explore,
    Attack,
    Defend,
    Trade,
    VisitPoints,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SatelliteReception {
    Good,
    City,
    Poor,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Persona {
    pub platform: Platform,
    pub activity: Activity,
    pub runs_per_week: f64,
    pub distance_km: [f64; 2],
    pub kmh: [f64; 2],
    pub usual_hour: f64,
    pub hour_spread: f64,
    pub strategy: Strategy,
    pub reception: SatelliteReception,
    pub has_step_sensor: bool,
    pub pause_percent: f64,
    pub runs_with_friend: bool,
    pub has_account: bool,
    pub has_private_zone: bool,
    pub has_watch: bool,
    pub upload_delay_hours: [f64; 2],
    pub cheats: Vec<Cheat>,
    pub cheat_percent: f64,
}
