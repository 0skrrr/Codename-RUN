use crate::{geo::speed_kmh, settings::AntiCheatRules};
use h3o::LatLng;

const IGNORED_METERS: f64 = 2000.0;
const METERS_PER_KM: f64 = 1000.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Travel {
    pub from: LatLng,
    pub to: LatLng,
    pub duration_ms: i64,
}

impl Travel {
    pub fn kmh(&self) -> f64 {
        speed_kmh(self.from.distance_m(self.to), self.duration_ms)
    }
}

pub fn is_possible_travel(travel: &Travel, limits: &AntiCheatRules) -> bool {
    let meters = travel.from.distance_m(travel.to);
    if meters <= IGNORED_METERS || travel.kmh() <= limits.ground_max_kmh {
        return true;
    }
    meters >= limits.flight_min_km * METERS_PER_KM && travel.kmh() <= limits.flight_max_kmh
}
