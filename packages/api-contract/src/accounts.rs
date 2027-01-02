use crate::PlayerId;
use serde::{Deserialize, Serialize};
use std::fmt;
use uuid::Uuid;

pub const ME_PATH: &str = "/v1/me";
pub const ACCOUNT_PATH: &str = "/v1/account";
pub const ACCOUNT_NAME_PATH: &str = "/v1/account/name";
pub const ACCOUNT_PASSWORD_PATH: &str = "/v1/account/password";
pub const ACCOUNT_RECOVERY_PATH: &str = "/v1/account/recovery";
pub const PRIVATE_ZONE_PATH: &str = "/v1/account/private-zone";
pub const HOLIDAY_PATH: &str = "/v1/account/holiday";
pub const SESSIONS_PATH: &str = "/v1/sessions";

pub const MIN_NAME_CHARACTERS: usize = 3;
pub const MAX_NAME_CHARACTERS: usize = 20;
pub const MIN_PASSWORD_CHARACTERS: usize = 10;
pub const MAX_PASSWORD_CHARACTERS: usize = 128;

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Secret(pub String);

impl fmt::Debug for Secret {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Secret")
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Credentials {
    pub name: String,
    pub password: Secret,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreatedAccount {
    pub recovery_code: Secret,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SignedIn {
    pub player_id: PlayerId,
    pub token: Secret,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ChangeName {
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ChangePassword {
    pub current_password: Secret,
    pub new_password: Secret,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RecoverAccount {
    pub name: String,
    pub recovery_code: Secret,
    pub new_password: Secret,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecoveredAccount {
    pub player_id: PlayerId,
    pub token: Secret,
    pub recovery_code: Secret,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DeleteAccount {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub password: Option<Secret>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Me {
    pub player_id: PlayerId,
    pub number: i32,
    pub name: Option<String>,
    pub hexes: i64,
    pub strategic_points: i64,
    pub score: i64,
    pub rank: Option<i64>,
    pub goods: i64,
    pub is_limited: bool,
    pub private_zone: Option<PrivateZone>,
    pub holiday: Holiday,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PrivateZone {
    pub latitude: f64,
    pub longitude: f64,
    pub radius_meters: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Holiday {
    pub ends_at_ms: Option<i64>,
    pub days_left_this_year: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct StartHoliday {
    pub days: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PublicPlayer {
    pub player_id: PlayerId,
    pub number: i32,
    pub name: Option<String>,
    pub is_me: bool,
}

pub type WatchId = Uuid;
