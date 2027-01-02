use super::motion::Moment;
use crate::{
    features::scenarios::SatelliteReception,
    shared::{geo::MS_PER_SECOND, geo::moved, random::Dice},
};
use codename_run_api_contract::{
    Activity, FinishedRun, Platform, RUN_FORMAT_VERSION, RunKind, TrackPoint, TrackSegment,
};
use semver::Version;

const DRIFT_SECONDS: f64 = 45.0;
const OUTLIER_METERS: [f64; 2] = [30.0, 90.0];
const CLOCK_ERROR_MS: [f64; 2] = [-300.0, 900.0];
const PAUSE_SECONDS: [f64; 2] = [60.0, 300.0];

#[derive(Debug, Clone)]
pub struct Phone {
    pub platform: Platform,
    pub app_version: Version,
    pub reception: Option<SatelliteReception>,
    pub has_step_sensor: bool,
    pub is_mocking: bool,
    pub sample_seconds: f64,
}

struct Errors {
    drift_meters: f64,
    shake_meters: f64,
    accuracy: [f64; 2],
    outlier_percent: f64,
    loss_percent: f64,
}

fn errors_of(reception: Option<SatelliteReception>) -> Errors {
    let (drift_meters, shake_meters, accuracy, outlier_percent, loss_percent) = match reception {
        None => (0.0, 0.0, [3.0, 3.0], 0.0, 0.0),
        Some(SatelliteReception::Good) => (2.0, 0.4, [3.0, 8.0], 0.0, 0.1),
        Some(SatelliteReception::City) => (4.0, 0.7, [5.0, 18.0], 0.2, 0.5),
        Some(SatelliteReception::Poor) => (8.0, 1.5, [9.0, 32.0], 0.8, 3.0),
    };
    Errors {
        drift_meters,
        shake_meters,
        accuracy,
        outlier_percent,
        loss_percent,
    }
}

pub fn record(
    moments: &[Moment],
    activity: Activity,
    kind: RunKind,
    phone: &Phone,
    pause_percent: f64,
    dice: &mut Dice,
) -> FinishedRun {
    let points = seen_by_phone(moments, phone, dice);
    let finish = (moments.len() as f64 * MS_PER_SECOND) as i64;
    let segments = if points.len() > 1 && dice.is_lucky(pause_percent) {
        let split = 1 + dice.index(points.len() - 1);
        let pause = (dice.between(PAUSE_SECONDS) * MS_PER_SECOND) as i64;
        with_pause(points, split, pause, finish)
    } else {
        vec![segment(points, 0, finish)]
    };
    FinishedRun {
        format_version: RUN_FORMAT_VERSION,
        platform: phone.platform,
        app_version: phone.app_version.clone(),
        started_at_ms: 0,
        finished_at_ms: segments.last().map_or(finish, |last| last.ended_at_ms),
        activity: Some(activity),
        kind: Some(kind),
        start_code: None,
        segments,
    }
}

fn segment(points: Vec<TrackPoint>, started_at_ms: i64, ended_at_ms: i64) -> TrackSegment {
    TrackSegment {
        started_at_ms,
        ended_at_ms,
        points,
    }
}

fn with_pause(
    mut points: Vec<TrackPoint>,
    split: usize,
    pause_ms: i64,
    finish_ms: i64,
) -> Vec<TrackSegment> {
    let mut later = points.split_off(split);
    for point in &mut later {
        point.recorded_at_ms += pause_ms;
        point.gps_time_ms = point.gps_time_ms.map(|time| time + pause_ms);
    }
    let paused_at = points.last().map_or(0, |point| point.recorded_at_ms);
    let resumed_at = later
        .first()
        .map_or(paused_at, |point| point.recorded_at_ms);
    vec![
        segment(points, 0, paused_at),
        segment(later, resumed_at, finish_ms + pause_ms),
    ]
}

fn seen_by_phone(moments: &[Moment], phone: &Phone, dice: &mut Dice) -> Vec<TrackPoint> {
    let errors = errors_of(phone.reception);
    let memory = (-phone.sample_seconds / DRIFT_SECONDS).exp();
    let renewal = (1.0 - memory * memory).sqrt();
    let mut drift = [0.0; 2].map(|_: f64| errors.drift_meters * dice.normal());
    let mut points = Vec::new();
    for (second, moment) in moments
        .iter()
        .enumerate()
        .step_by(phone.sample_seconds.round().max(1.0) as usize)
    {
        drift = drift.map(|meters| meters * memory + errors.drift_meters * renewal * dice.normal());
        if dice.is_lucky(errors.loss_percent) {
            continue;
        }
        let mut shift = drift.map(|meters| meters + errors.shake_meters * dice.normal());
        if dice.is_lucky(errors.outlier_percent) {
            shift[0] += dice.between(OUTLIER_METERS);
        }
        points.push(point(second, moment, shift, &errors, phone, dice));
    }
    points
}

fn point(
    second: usize,
    moment: &Moment,
    shift: [f64; 2],
    errors: &Errors,
    phone: &Phone,
    dice: &mut Dice,
) -> TrackPoint {
    let recorded_at_ms = (second as f64 * MS_PER_SECOND) as i64;
    let position = moved(moment.position, shift[0], shift[1]);
    let speed_error = if phone.reception.is_some() {
        0.15 * dice.normal()
    } else {
        0.0
    };
    TrackPoint {
        recorded_at_ms,
        gps_time_ms: Some(recorded_at_ms + dice.between(CLOCK_ERROR_MS) as i64),
        latitude: position.lat(),
        longitude: position.lng(),
        accuracy_meters: Some(dice.between(errors.accuracy)),
        altitude_meters: None,
        altitude_accuracy_meters: None,
        speed_meters_per_second: Some((moment.meters_per_second + speed_error).max(0.0)),
        bearing_degrees: None,
        steps_per_minute: phone.has_step_sensor.then_some(moment.steps_per_minute),
        is_mock: phone.is_mocking,
    }
}
