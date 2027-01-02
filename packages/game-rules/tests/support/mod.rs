#![allow(dead_code)]

use codename_run_api_contract::{Activity, FinishedRun, RunKind, TrackPoint};
use serde_json::{Value, json};

pub const START_MS: i64 = 1_798_700_000_000;
pub const CENTER: (f64, f64) = (49.2264, 17.6671);

const METERS_PER_LATITUDE_DEGREE: f64 = 111_200.0;
const METERS_PER_LONGITUDE_DEGREE: f64 = 72_700.0;
const JITTER_METERS: f64 = 0.8;

#[derive(Clone)]
pub struct Recording {
    pub waypoints: Vec<(f64, f64)>,
    pub kmh: f64,
    pub started_at_ms: i64,
    pub activity: Activity,
    pub kind: RunKind,
    pub cadence: Option<f64>,
    pub jitter_meters: f64,
    pub noise: u64,
}

impl Recording {
    pub fn along(waypoints: &[(f64, f64)]) -> Self {
        Self {
            waypoints: waypoints.to_vec(),
            kmh: 10.0,
            started_at_ms: START_MS,
            activity: Activity::Run,
            kind: RunKind::Territory,
            cadence: Some(165.0),
            jitter_meters: JITTER_METERS,
            noise: 1,
        }
    }

    pub fn square(side: f64) -> Self {
        Self::square_at((0.0, 0.0), side)
    }

    pub fn square_at((x, y): (f64, f64), side: f64) -> Self {
        Self::along(&[
            (x, y),
            (x + side, y),
            (x + side, y + side),
            (x, y + side),
            (x, y),
        ])
    }

    pub fn starting_at(mut self, started_at_ms: i64) -> Self {
        self.started_at_ms = started_at_ms;
        self
    }

    pub fn with_noise(mut self, noise: u64) -> Self {
        self.noise = noise;
        self
    }

    pub fn at_kmh(mut self, kmh: f64) -> Self {
        self.kmh = kmh;
        self
    }

    pub fn with_cadence(mut self, cadence: Option<f64>) -> Self {
        self.cadence = cadence;
        self
    }

    pub fn riding(mut self) -> Self {
        self.activity = Activity::Ride;
        self.cadence = None;
        self.at_kmh(18.0)
    }

    pub fn on_trade_route(mut self) -> Self {
        self.kind = RunKind::TradeRoute;
        self
    }

    pub fn without_jitter(mut self) -> Self {
        self.jitter_meters = 0.0;
        self
    }

    pub fn finished(&self) -> FinishedRun {
        serde_json::from_value(self.json()).unwrap()
    }

    pub fn json(&self) -> Value {
        let points = self.points();
        let ended_at_ms = self.started_at_ms + points.len() as i64 * 1000;
        json!({
            "formatVersion": 1,
            "platform": "android",
            "appVersion": "0.0.1",
            "startedAtMs": self.started_at_ms,
            "finishedAtMs": ended_at_ms,
            "activity": self.activity,
            "kind": self.kind,
            "segments": [{
                "startedAtMs": self.started_at_ms,
                "endedAtMs": ended_at_ms,
                "points": points,
            }]
        })
    }

    fn points(&self) -> Vec<TrackPoint> {
        let meters_per_second = self.kmh / 3.6;
        let mut positions = Vec::new();
        let mut carried = 0.0;
        for legs in self.waypoints.windows(2) {
            let (dx, dy) = (legs[1].0 - legs[0].0, legs[1].1 - legs[0].1);
            let length = dx.hypot(dy);
            let mut done = carried;
            while done < length {
                let share = done / length;
                positions.push((legs[0].0 + dx * share, legs[0].1 + dy * share));
                done += meters_per_second;
            }
            carried = done - length;
        }
        positions.extend(self.waypoints.last());
        positions
            .into_iter()
            .enumerate()
            .map(|(second, position)| self.point(second as u64, position))
            .collect()
    }

    fn point(&self, second: u64, (x, y): (f64, f64)) -> TrackPoint {
        let x = x + self.jitter(second * 2);
        let y = y + self.jitter(second * 2 + 1);
        let (latitude, longitude) = position(x, y);
        TrackPoint {
            recorded_at_ms: self.started_at_ms + second as i64 * 1000,
            gps_time_ms: None,
            latitude,
            longitude,
            accuracy_meters: Some(4.0),
            altitude_meters: None,
            altitude_accuracy_meters: None,
            speed_meters_per_second: Some(self.kmh / 3.6),
            bearing_degrees: None,
            steps_per_minute: self.cadence,
            is_mock: false,
        }
    }

    fn jitter(&self, index: u64) -> f64 {
        let mixed = (index ^ self.noise.rotate_left(17)).wrapping_mul(0x9e37_79b9_7f4a_7c15);
        let share = (mixed ^ (mixed >> 31)) % 1000;
        (share as f64 / 500.0 - 1.0) * self.jitter_meters
    }
}

pub fn position(x: f64, y: f64) -> (f64, f64) {
    (
        CENTER.0 + y / METERS_PER_LATITUDE_DEGREE,
        CENTER.1 + x / METERS_PER_LONGITUDE_DEGREE,
    )
}
