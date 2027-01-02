use codename_run_api_contract::TrackPoint;
use std::collections::VecDeque;

const EARTH_RADIUS_METERS: f64 = 6_371_008.8;
const MAX_ACCURACY_METERS: f64 = 25.0;
const MIN_STEP_METERS: f64 = 5.0;
const MAX_SPEED_METERS_PER_SECOND: f64 = 12.0;
const MILLISECONDS_PER_SECOND: f64 = 1000.0;
const PACE_WINDOW_MS: i64 = 30_000;
const MIN_PACE_DISTANCE_METERS: f64 = 15.0;

#[derive(Debug, Clone, Copy)]
struct Mark {
    at_ms: i64,
    total_meters: f64,
}

#[derive(Debug, Clone, Default)]
pub struct DistanceMeter {
    total_meters: f64,
    last_counted: Option<TrackPoint>,
    recent: VecDeque<Mark>,
}

impl DistanceMeter {
    pub fn total_meters(&self) -> f64 {
        self.total_meters
    }

    pub fn start_segment(&mut self) {
        self.last_counted = None;
        self.recent.clear();
    }

    pub fn add(&mut self, point: &TrackPoint) {
        if !is_accurate(point) {
            return;
        }
        let Some(previous) = &self.last_counted else {
            self.count(point, 0.0);
            return;
        };
        let step_meters = distance_meters(previous, point);
        let elapsed_ms = point.recorded_at_ms - previous.recorded_at_ms;
        if step_meters >= MIN_STEP_METERS && !is_jump(step_meters, elapsed_ms) {
            self.count(point, step_meters);
        }
    }

    pub fn current_pace_seconds_per_km(&self, now_ms: i64) -> Option<f64> {
        let window_start_ms = now_ms - PACE_WINDOW_MS;
        let from = self
            .recent
            .iter()
            .find(|mark| mark.at_ms >= window_start_ms)?;
        pace_seconds_per_km(self.total_meters - from.total_meters, now_ms - from.at_ms)
    }

    fn count(&mut self, point: &TrackPoint, step_meters: f64) {
        self.total_meters += step_meters;
        self.last_counted = Some(point.clone());
        self.recent.push_back(Mark {
            at_ms: point.recorded_at_ms,
            total_meters: self.total_meters,
        });
        let window_start_ms = point.recorded_at_ms - PACE_WINDOW_MS;
        while self
            .recent
            .front()
            .is_some_and(|mark| mark.at_ms < window_start_ms)
        {
            self.recent.pop_front();
        }
    }
}

pub fn distance_meters(from: &TrackPoint, to: &TrackPoint) -> f64 {
    let latitude_delta = (to.latitude - from.latitude).to_radians();
    let longitude_delta = (to.longitude - from.longitude).to_radians();
    let haversine = (latitude_delta / 2.0).sin().powi(2)
        + from.latitude.to_radians().cos()
            * to.latitude.to_radians().cos()
            * (longitude_delta / 2.0).sin().powi(2);
    2.0 * EARTH_RADIUS_METERS * haversine.sqrt().min(1.0).asin()
}

pub fn pace_seconds_per_km(meters: f64, duration_ms: i64) -> Option<f64> {
    let duration_seconds = duration_ms as f64 / MILLISECONDS_PER_SECOND;
    (meters >= MIN_PACE_DISTANCE_METERS && duration_ms > 0)
        .then(|| duration_seconds / (meters / 1000.0))
}

fn is_accurate(point: &TrackPoint) -> bool {
    point
        .accuracy_meters
        .is_some_and(|accuracy| accuracy <= MAX_ACCURACY_METERS)
}

fn is_jump(step_meters: f64, elapsed_ms: i64) -> bool {
    let elapsed_seconds = elapsed_ms as f64 / MILLISECONDS_PER_SECOND;
    step_meters > MAX_SPEED_METERS_PER_SECOND * elapsed_seconds
}
