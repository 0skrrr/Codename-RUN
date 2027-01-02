use crate::{
    geo::{MS_PER_SECOND, between},
    track::{Fix, Track},
};
use h3o::LatLng;

const SAMPLE_INTERVAL_MS: i64 = 5 * MS_PER_SECOND;
const MAX_SAMPLES: usize = 720;
const MIN_SHARED_SAMPLES: usize = 60;
const MAX_SHIFT_SAMPLES: usize = 24;
const MAX_MEAN_DISTANCE_METERS: f64 = 10.0;

#[derive(Debug, Clone, PartialEq)]
pub struct TimedPath(pub Vec<LatLng>);

impl TimedPath {
    pub fn of(track: &Track) -> Self {
        let fixes: Vec<&Fix> = track.fixes().collect();
        let Some(started_at_ms) = fixes.first().map(|fix| fix.at_ms) else {
            return Self(Vec::new());
        };
        let mut samples = Vec::new();
        let mut next_ms = started_at_ms;
        for legs in fixes.windows(2) {
            while next_ms <= legs[1].at_ms && samples.len() < MAX_SAMPLES {
                samples.extend(position_at(legs[0], legs[1], next_ms));
                next_ms += SAMPLE_INTERVAL_MS;
            }
        }
        Self(samples)
    }
}

fn position_at(from: &Fix, to: &Fix, at_ms: i64) -> Option<LatLng> {
    let share = (at_ms - from.at_ms) as f64 / (to.at_ms - from.at_ms).max(1) as f64;
    between(from.position, to.position, share)
}

pub fn is_same_recording(first: &TimedPath, second: &TimedPath) -> bool {
    (0..=MAX_SHIFT_SAMPLES).any(|shift| {
        are_close(&first.0, second.0.get(shift..).unwrap_or_default())
            || are_close(first.0.get(shift..).unwrap_or_default(), &second.0)
    })
}

fn are_close(first: &[LatLng], second: &[LatLng]) -> bool {
    let shared = first.len().min(second.len());
    if shared < MIN_SHARED_SAMPLES {
        return false;
    }
    let allowed_meters = MAX_MEAN_DISTANCE_METERS * shared as f64;
    first
        .iter()
        .zip(second)
        .try_fold(0.0, |meters, (one, other)| {
            let meters = meters + one.distance_m(*other);
            (meters <= allowed_meters).then_some(meters)
        })
        .is_some()
}
