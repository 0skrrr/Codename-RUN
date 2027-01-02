use super::network::{Network, NodeId};
use crate::shared::{
    geo::{length_meters, moved_towards},
    random::Dice,
};
use h3o::LatLng;
use serde::{Deserialize, Serialize};
use std::{collections::HashSet, error::Error, fs, path::Path};

pub const COORDINATE_SCALE: f64 = 1e5;

const ZLIN: &str = include_str!("../../../streets/zlin.json");
const WAYPOINT_TURNS: [f64; 2] = [0.1, 0.25];
const DETOUR: f64 = 4.0;
const MAX_TRIES: usize = 5;
const GOOD_LENGTH: [f64; 2] = [0.85, 1.15];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum StreetClass {
    Main,
    Street,
    Path,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PackedStreets {
    pub name: String,
    pub attribution: String,
    pub center: [f64; 2],
    pub streets: Vec<(StreetClass, Vec<i64>)>,
}

pub struct Town {
    pub streets: PackedStreets,
    pub network: Network,
}

impl PackedStreets {
    pub fn lines(&self) -> impl Iterator<Item = (StreetClass, Vec<LatLng>)> {
        self.streets.iter().map(|(class, steps)| {
            let mut at = (0, 0);
            let line = steps.as_chunks::<2>().0.iter().filter_map(|step| {
                at = (at.0 + step[0], at.1 + step[1]);
                LatLng::new(
                    at.1 as f64 / COORDINATE_SCALE,
                    at.0 as f64 / COORDINATE_SCALE,
                )
                .ok()
            });
            (*class, line.collect())
        })
    }
}

impl Town {
    pub fn zlin() -> Result<Self, Box<dyn Error>> {
        Self::from_text(ZLIN)
    }

    pub fn from_file(path: &Path) -> Result<Self, Box<dyn Error>> {
        Self::from_text(&fs::read_to_string(path)?)
    }

    fn from_text(text: &str) -> Result<Self, Box<dyn Error>> {
        let streets: PackedStreets = serde_json::from_str(text)?;
        let network = Network::new(&streets);
        if network.is_empty() {
            return Err("the town has no connected streets".into());
        }
        Ok(Self { streets, network })
    }

    pub fn center(&self) -> LatLng {
        let [latitude, longitude] = self.streets.center;
        LatLng::new(latitude, longitude).unwrap_or_else(|_| self.network.position(0))
    }

    pub fn random_home(&self, radius_meters: f64, dice: &mut Dice) -> NodeId {
        let meters = radius_meters * dice.share().sqrt();
        self.network
            .nearest(moved_towards(self.center(), dice.share(), meters))
    }

    pub fn round_trip(&self, home: NodeId, meters: f64, dice: &mut Dice) -> Vec<LatLng> {
        let first_turn = dice.share();
        let second_turn = first_turn + dice.between(WAYPOINT_TURNS);
        let mut reach = meters / DETOUR;
        let mut best: Vec<LatLng> = Vec::new();
        for _ in 0..MAX_TRIES {
            let start = self.network.position(home);
            let stops = [first_turn, second_turn]
                .map(|turn| self.network.nearest(moved_towards(start, turn, reach)));
            let path = self.trip(&[home, stops[0], stops[1], home]);
            let length = length_meters(&path);
            if (length - meters).abs() < (length_meters(&best) - meters).abs() {
                best = path;
            }
            let share = length / meters;
            if (GOOD_LENGTH[0]..=GOOD_LENGTH[1]).contains(&share) {
                break;
            }
            reach /= share.clamp(0.4, 2.5);
        }
        best
    }

    pub fn trip(&self, stops: &[NodeId]) -> Vec<LatLng> {
        let mut used = HashSet::new();
        let mut nodes: Vec<NodeId> = stops.first().copied().into_iter().collect();
        for pair in stops.windows(2) {
            let leg = self.network.shortest_path(pair[0], pair[1], &used);
            used.extend(leg.windows(2).map(|step| (step[1], step[0])));
            used.extend(leg.windows(2).map(|step| (step[0], step[1])));
            nodes.extend(leg.into_iter().skip(1));
        }
        nodes
            .into_iter()
            .map(|node| self.network.position(node))
            .collect()
    }
}
