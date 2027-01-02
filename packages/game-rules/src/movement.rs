use crate::{
    geo::{MS_PER_SECOND, speed_kmh},
    track::{Fix, Track},
};

const MOVING_KMH: f64 = 2.0;
const MIN_LEGS_FOR_REGULARITY: usize = 120;
const MAX_MACHINE_VARIATION: f64 = 0.01;
const ACCELERATION_WINDOW_MS: i64 = 10 * MS_PER_SECOND;
const VEHICLE_SPEED_GAIN_KMH: f64 = 30.0;
const CADENCE_MOVING_KMH: f64 = 7.0;
const CADENCE_WINDOW_MS: i64 = 60 * MS_PER_SECOND;

pub fn speed_variation(track: &Track) -> Option<f64> {
    let speeds: Vec<f64> = track
        .stretches
        .iter()
        .flat_map(|stretch| stretch.windows(2))
        .map(|legs| {
            let meters = legs[0].position.distance_m(legs[1].position);
            speed_kmh(meters, legs[1].at_ms - legs[0].at_ms)
        })
        .filter(|speed| *speed > MOVING_KMH)
        .collect();
    if speeds.len() < MIN_LEGS_FOR_REGULARITY {
        return None;
    }
    let count = speeds.len() as f64;
    let mean = speeds.iter().sum::<f64>() / count;
    let variance = speeds
        .iter()
        .map(|speed| (speed - mean).powi(2))
        .sum::<f64>()
        / count;
    Some(variance.sqrt() / mean)
}

pub fn is_machine_made(variation: f64) -> bool {
    variation < MAX_MACHINE_VARIATION
}

pub fn vehicle_accelerations(track: &Track) -> usize {
    track
        .stretches
        .iter()
        .map(|stretch| fast_gains(stretch))
        .sum()
}

fn fast_gains(stretch: &[Fix]) -> usize {
    let mut gains = 0;
    let mut start = 0;
    for (index, fix) in stretch.iter().enumerate() {
        while fix.at_ms - stretch[start].at_ms > ACCELERATION_WINDOW_MS {
            start += 1;
        }
        let slowest = stretch[start..index]
            .iter()
            .filter_map(|earlier| earlier.speed_kmh)
            .fold(f64::INFINITY, f64::min);
        if fix
            .speed_kmh
            .is_some_and(|speed| speed - slowest >= VEHICLE_SPEED_GAIN_KMH)
        {
            gains += 1;
            start = index;
        }
    }
    gains
}

pub fn cadence_while_moving(track: &Track) -> Option<f64> {
    let mut steps: Vec<f64> = track
        .stretches
        .iter()
        .flat_map(|stretch| moving_windows(stretch))
        .flatten()
        .filter_map(|fix| fix.steps_per_minute)
        .collect();
    steps.sort_by(f64::total_cmp);
    steps.get(steps.len() / 2).copied()
}

fn moving_windows(stretch: &[Fix]) -> impl Iterator<Item = &[Fix]> {
    let started_at_ms = stretch.first().map_or(0, |fix| fix.at_ms);
    stretch
        .chunk_by(move |from, to| {
            let window = |fix: &Fix| (fix.at_ms - started_at_ms) / CADENCE_WINDOW_MS;
            window(from) == window(to)
        })
        .filter(|window| match (window.first(), window.last()) {
            (Some(first), Some(last)) => {
                let meters = first.position.distance_m(last.position);
                speed_kmh(meters, last.at_ms - first.at_ms) >= CADENCE_MOVING_KMH
            }
            _ => false,
        })
}
