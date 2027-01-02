use crate::{
    features::{
        scenarios::{Cheat, Persona},
        streets::NodeId,
    },
    shared::random::Dice,
};
use codename_run_api_contract::{
    Activity, Client, FinishedRun, Platform, PlayerId, RunId, Secret, WatchId,
};
use h3o::{CellIndex, LatLng};
use semver::Version;
use std::{collections::VecDeque, sync::Arc};

const KEPT_RECORDINGS: usize = 3;

#[derive(Debug, Clone)]
pub struct KnownRun {
    pub run_id: RunId,
    pub is_deleted: bool,
}

#[derive(Debug, Clone)]
pub struct Watch {
    pub id: WatchId,
    pub token: Secret,
}

pub struct Player {
    pub index: usize,
    pub persona_name: String,
    pub persona: Persona,
    pub joins_on_day: u32,
    pub leaves_on_day: Option<u32>,
    pub home: NodeId,
    pub dice: Dice,
    pub friend: Option<usize>,
    pub id: PlayerId,
    pub token: Secret,
    pub client: Client,
    pub name: Option<String>,
    pub password: Secret,
    pub recovery_code: Option<Secret>,
    pub zone: Option<(LatLng, f64)>,
    pub watch: Option<Watch>,
    pub base: Option<CellIndex>,
    pub usual_path: Option<Vec<LatLng>>,
    pub recordings: VecDeque<Arc<FinishedRun>>,
    pub runs: Vec<KnownRun>,
    pub is_playing: bool,
    pub has_left: bool,
}

impl Player {
    pub fn is_due(&self, day: u32) -> bool {
        self.joins_on_day <= day && !self.is_playing && !self.has_left
    }

    pub fn is_cheater(&self) -> bool {
        !self.persona.cheats.is_empty()
    }

    pub fn is_runner(&self) -> bool {
        self.persona.activity == Activity::Run
    }

    pub fn sender_token(&self) -> Secret {
        self.watch
            .as_ref()
            .map_or_else(|| self.token.clone(), |watch| watch.token.clone())
    }

    pub fn app(&self) -> Client {
        Client {
            platform: match self.client.platform {
                Platform::Garmin => Platform::Android,
                platform => platform,
            },
            version: self.client.version.clone(),
        }
    }

    pub fn remember(&mut self, recording: Arc<FinishedRun>) {
        self.recordings.push_back(recording);
        if self.recordings.len() > KEPT_RECORDINGS {
            self.recordings.pop_front();
        }
    }

    pub fn cheat_of_today(&mut self) -> Option<Cheat> {
        if !self.dice.is_lucky(self.persona.cheat_percent) {
            return None;
        }
        self.dice.pick(&self.persona.cheats).copied()
    }
}

pub fn app_version() -> Version {
    Version::parse(env!("CARGO_PKG_VERSION")).unwrap_or(Version::new(0, 0, 1))
}
