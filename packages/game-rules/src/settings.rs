use serde::{Deserialize, Serialize};

pub const RULES_SECTION: &str = "rules";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GameRules {
    pub runs: RunRules,
    pub hexes: HexRules,
    pub fading: FadingRules,
    pub loops: LoopRules,
    pub rides: RideRules,
    pub points: PointRules,
    pub bases: BaseRules,
    pub trade: TradeRules,
    pub holidays: HolidayRules,
    pub privacy: PrivacyRules,
    pub score: ScoreRules,
    pub anti_cheat: AntiCheatRules,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RunRules {
    pub min_distance_meters: f64,
    pub max_accuracy_meters: f64,
    pub upload_window_hours: i64,
    pub is_account_required: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HexRules {
    pub max_strength: i32,
    pub same_hex_pause_hours: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FadingRules {
    pub is_on: bool,
    pub days: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LoopRules {
    pub is_on: bool,
    pub max_hexes: usize,
    pub closing_distance_meters: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RideRules {
    pub is_on: bool,
    pub strength_percent: i32,
    pub trade_percent: i32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PointRules {
    pub is_on: bool,
    pub reach_meters: f64,
    pub max_level: i32,
    pub pause_hours: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BaseRules {
    pub is_on: bool,
    pub required_hexes: i64,
    pub protection_meters: f64,
    pub move_days: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TradeRules {
    pub is_on: bool,
    pub goods_per_hex_per_day: f64,
    pub storage_limit: i64,
    pub speed_kmh: f64,
    pub capacity_per_run: i64,
    pub max_capacity: i64,
    pub fade_days: i64,
    pub min_shipment: i64,
    pub sender_reward_percent: i64,
    pub runner_share_percent: i64,
    pub end_distance_meters: f64,
    pub max_routes: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HolidayRules {
    pub is_on: bool,
    pub days_per_year: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PrivacyRules {
    pub max_zone_meters: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScoreRules {
    pub per_hex: i64,
    pub per_point: i64,
    pub per_hundred_goods: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AntiCheatRules {
    pub is_on: bool,
    pub hold_at_points: i64,
    pub run_max_kmh: f64,
    pub ride_max_kmh: f64,
    pub jump_kmh: f64,
    pub max_gap_seconds: i64,
    pub fast_percent_to_hold: f64,
    pub fast_percent_to_reject: f64,
    pub unlikely_run_kmh: f64,
    pub unlikely_ride_kmh: f64,
    pub doubtful_run_kmh: f64,
    pub min_running_cadence: f64,
    pub flight_min_km: f64,
    pub flight_max_kmh: f64,
    pub ground_max_kmh: f64,
    pub points: SignalPoints,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SignalPoints {
    pub mocked_location: i64,
    pub fast_stretches: i64,
    pub missing_steps: i64,
    pub unlikely_pace: i64,
    pub vehicle_acceleration: i64,
    pub too_regular: i64,
    pub clock_mismatch: i64,
    pub impossible_travel: i64,
    pub sudden_improvement: i64,
    pub similar_track: i64,
    pub moved_together: i64,
    pub missing_start_code: i64,
    pub repeated_rejections: i64,
}
