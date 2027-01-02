use codename_run_game_rules::HEX_RESOLUTION;
use h3o::{CellIndex, LatLng};
use std::{f64::consts::TAU, time::SystemTime};

pub const METERS_PER_KM: f64 = 1000.0;
pub const MS_PER_SECOND: f64 = 1000.0;
pub const MS_PER_MINUTE: i64 = 60_000;
pub const MS_PER_HOUR: i64 = 60 * MS_PER_MINUTE;
pub const MS_PER_DAY: i64 = 24 * MS_PER_HOUR;

const METERS_PER_DEGREE: f64 = 111_200.0;

pub fn moved(from: LatLng, east_meters: f64, north_meters: f64) -> LatLng {
    let latitude = from.lat() + north_meters / METERS_PER_DEGREE;
    let longitude_scale = METERS_PER_DEGREE * from.lat().to_radians().cos().max(0.01);
    LatLng::new(latitude, from.lng() + east_meters / longitude_scale).unwrap_or(from)
}

pub fn moved_towards(from: LatLng, full_turns: f64, meters: f64) -> LatLng {
    let angle = full_turns * TAU;
    moved(from, meters * angle.cos(), meters * angle.sin())
}

pub fn length_meters(path: &[LatLng]) -> f64 {
    path.windows(2)
        .map(|pair| pair[0].distance_m(pair[1]))
        .sum()
}

pub fn hex_of(position: LatLng) -> CellIndex {
    position.to_cell(HEX_RESOLUTION)
}

pub fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_or(0, |elapsed| {
            i64::try_from(elapsed.as_millis()).unwrap_or(i64::MAX)
        })
}
