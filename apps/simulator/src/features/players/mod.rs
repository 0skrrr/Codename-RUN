mod errands;
mod joining;
mod mischief;
mod planning;
mod player;
mod recording_day;
mod uploading;
mod view;

pub use errands::run_errands;
pub use joining::join;
pub use mischief::cause_mischief;
pub use player::{KnownRun, Player};
pub use recording_day::{Upload, record_day};
pub use uploading::{UploadedRun, upload};
pub use view::{MapView, map_around, map_query};

use crate::{
    features::{scenarios::Scenario, streets::Town, world::World},
    shared::random::Dice,
};

#[derive(Clone, Copy)]
pub struct Today<'a> {
    pub world: &'a World,
    pub town: &'a Town,
    pub scenario: &'a Scenario,
    pub day: u32,
}

impl Today<'_> {
    pub fn dice(&self, purpose: &str, player: usize) -> Dice {
        Dice::new(self.scenario.seed, (purpose, self.day, player))
    }
}
