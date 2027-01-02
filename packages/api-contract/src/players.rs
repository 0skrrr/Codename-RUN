use serde::{Deserialize, Serialize};
use std::fmt;
use uuid::Uuid;

pub const PLAYERS_PATH: &str = "/v1/players";

pub type PlayerId = Uuid;

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RegisteredPlayer {
    pub player_id: PlayerId,
    pub token: String,
}

impl fmt::Debug for RegisteredPlayer {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("RegisteredPlayer")
            .field("player_id", &self.player_id)
            .finish_non_exhaustive()
    }
}
