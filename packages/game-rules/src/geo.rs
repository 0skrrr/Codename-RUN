use h3o::{CellIndex, LatLng, Resolution};

pub const HEX_RESOLUTION: Resolution = Resolution::Eleven;
pub const MS_PER_SECOND: i64 = 1000;
pub const MS_PER_HOUR: i64 = 3_600_000;
pub const MS_PER_DAY: i64 = 24 * MS_PER_HOUR;

const KMH_PER_METER_PER_SECOND: f64 = 3.6;

pub fn hex_at(position: LatLng) -> CellIndex {
    position.to_cell(HEX_RESOLUTION)
}

pub fn speed_kmh(meters: f64, duration_ms: i64) -> f64 {
    let seconds = duration_ms.max(1) as f64 / MS_PER_SECOND as f64;
    meters / seconds * KMH_PER_METER_PER_SECOND
}

pub fn between(from: LatLng, to: LatLng, share: f64) -> Option<LatLng> {
    let longitude_change = (to.lng() - from.lng() + 540.0).rem_euclid(360.0) - 180.0;
    LatLng::new(
        from.lat() + (to.lat() - from.lat()) * share,
        from.lng() + longitude_change * share,
    )
    .ok()
}
