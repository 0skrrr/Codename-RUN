use super::{cheats::Cheat, personas::Persona};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::{collections::BTreeMap, path::PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Scenario {
    pub name: String,
    pub description: String,
    pub seed: u64,
    pub days: u32,
    pub concurrency: usize,
    pub sample_seconds: f64,
    pub town_radius_km: f64,
    pub streets_file: Option<PathBuf>,
    pub strategic_points: u32,
    pub population: Vec<Group>,
    pub personas: BTreeMap<String, Map<String, Value>>,
    pub errands_per_player_per_day: f64,
    pub errands: BTreeMap<ErrandKind, f64>,
    pub mischief_per_day: f64,
    pub mischief: BTreeMap<MischiefKind, f64>,
    pub network: NetworkTrouble,
    pub admins: AdminTeam,
    pub settings: BTreeMap<String, Value>,
    pub variants: Vec<Variant>,
    pub goals: Goals,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Group {
    pub persona: String,
    pub count: u32,
    #[serde(default)]
    pub joins_on_day: u32,
    #[serde(default)]
    pub leaves_on_day: Option<u32>,
    #[serde(default)]
    pub changes: Map<String, Value>,
    #[serde(skip_deserializing)]
    pub resolved: Option<Persona>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Variant {
    pub name: String,
    #[serde(default)]
    pub settings: BTreeMap<String, Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NetworkTrouble {
    pub lost_answer_percent: f64,
    pub double_upload_percent: f64,
    pub delay_ms: [f64; 2],
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AdminTeam {
    pub reviews_per_day: usize,
    pub mistake_percent: f64,
    pub suspends_after_rejections: Option<u32>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Goals {
    pub max_honest_suspected_percent: Option<f64>,
    pub min_cheats_caught_percent: Option<f64>,
    pub min_caught_percent_by_cheat: BTreeMap<Cheat, f64>,
    pub max_problems: Option<usize>,
    pub max_slowest_five_percent_ms: Option<f64>,
    pub min_players_with_land_percent: Option<f64>,
    pub max_land_of_top_player_percent: Option<f64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ErrandKind {
    LookAtMap,
    LookAtHex,
    LookAtPlaces,
    LookAtStandings,
    LookAtProfile,
    LookAtTrade,
    LookAtRuns,
    LookAtAppConfig,
    DownloadRun,
    DeleteRun,
    PlaceBase,
    SendGoods,
    CloseTradeRoute,
    CreateAccount,
    ChangeName,
    ChangePassword,
    RecoverAccount,
    UseSecondPhone,
    SignOutAndIn,
    SetPrivateZone,
    RemovePrivateZone,
    StartHoliday,
    EndHoliday,
    LinkWatch,
    UnlinkWatch,
    ReportRival,
    DeleteAccount,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum MischiefKind {
    NoToken,
    InventedToken,
    OldApp,
    ReadRunOfOther,
    DeleteRunOfOther,
    WatchOpensAccount,
    GarbageRun,
    RunOffTheEarth,
    HugeMapArea,
    NegativeShipment,
    BaseOnForeignHex,
    GuessPassword,
    TakeName,
    ReportSelf,
    OpenAdminPanel,
}
