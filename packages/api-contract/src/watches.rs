use crate::{Secret, WatchId};
use serde::{Deserialize, Serialize};

pub const WATCH_LINKS_PATH: &str = "/v1/watch-links";
pub const CONFIRM_WATCH_LINK_PATH: &str = "/v1/watch-links/confirm";
pub const CLAIM_WATCH_LINK_PATH: &str = "/v1/watch-links/claim";
pub const WATCHES_PATH: &str = "/v1/watches";
pub const WATCH_PATH: &str = "/v1/watches/{watch_id}";

pub fn watch_path(watch_id: WatchId) -> String {
    format!("{WATCHES_PATH}/{watch_id}")
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WatchLink {
    pub code: String,
    pub link_secret: Secret,
    pub expires_in_seconds: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ConfirmWatchLink {
    pub code: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ClaimWatchLink {
    pub link_secret: Secret,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LinkedWatch {
    pub token: Secret,
    pub player_name: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Watch {
    pub watch_id: WatchId,
    pub linked_at_ms: i64,
    pub last_used_at_ms: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WatchList {
    pub watches: Vec<Watch>,
}
