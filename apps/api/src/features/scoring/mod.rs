mod evidence;
mod hard_rules;
mod reading;
mod results;
mod verdict;
mod waiting;

pub use results::{ResultRow, SignalRow, read_result};
pub use waiting::{score_waiting, score_waiting_run};

use codename_run_api_contract::{PlayerId, RunId};
use codename_run_game_rules::{GameRules, Track};
use h3o::CellIndex;

pub struct ScoredRun<'a> {
    pub player_id: PlayerId,
    pub run_id: RunId,
    pub finished_at_ms: i64,
    pub power_percent: i32,
    pub rules: &'a GameRules,
    pub track: &'a Track,
    pub path: &'a [CellIndex],
    pub inside: &'a [CellIndex],
}
