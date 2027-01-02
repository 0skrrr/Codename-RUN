use crate::{
    clock::clock_difference_ms,
    geo::MS_PER_SECOND,
    movement::{cadence_while_moving, even_speed_percent, is_machine_made, vehicle_accelerations},
    settings::{AntiCheatRules, GameRules},
    track::Track,
};
use codename_run_api_contract::{Activity, FinishedRun, Signal, SignalCode, TrackPoint};

const MIN_PACE_METERS: f64 = 3000.0;
const MIN_VEHICLE_ACCELERATIONS: usize = 3;

#[derive(Debug, Clone, PartialEq)]
pub struct Suspicion {
    pub signals: Vec<Signal>,
    pub is_activity_doubtful: bool,
}

pub fn judge_recording(run: &FinishedRun, track: &Track, rules: &GameRules) -> Suspicion {
    let limits = &rules.anti_cheat;
    let cadence = cadence_while_moving(track);
    let activity = run.activity.unwrap_or_default();
    let is_run = activity == Activity::Run;
    let lacks_steps = is_run && cadence.is_some_and(|cadence| cadence < limits.min_running_cadence);
    let accelerations = vehicle_signal(track);
    let is_too_fast_without_steps =
        track.average_kmh() >= limits.doubtful_run_kmh || accelerations.is_some();
    let is_unproven_and_fast = is_run && cadence.is_none() && is_too_fast_without_steps;
    let points = &limits.points;
    let found = [
        mocked_percent(run)
            .map(|value| (SignalCode::MockedLocation, points.mocked_location, value)),
        fast_percent(track, limits)
            .map(|value| (SignalCode::FastStretches, points.fast_stretches, value)),
        cadence
            .filter(|_| lacks_steps)
            .map(|value| (SignalCode::MissingSteps, points.missing_steps, value)),
        unlikely_kmh(activity, cadence, track, limits)
            .map(|value| (SignalCode::UnlikelyPace, points.unlikely_pace, value)),
        accelerations.map(|value| {
            (
                SignalCode::VehicleAcceleration,
                points.vehicle_acceleration,
                value,
            )
        }),
        even_speed_percent(track)
            .filter(|percent| is_machine_made(*percent))
            .map(|value| (SignalCode::TooRegular, points.too_regular, value)),
        clock_difference_ms(run).map(|difference| {
            let seconds = (difference.abs() / MS_PER_SECOND) as f64;
            (SignalCode::ClockMismatch, points.clock_mismatch, seconds)
        }),
    ];
    let signals = found
        .into_iter()
        .flatten()
        .map(|(code, points, value)| Signal {
            code,
            points,
            value,
            other_player_id: None,
            other_run_id: None,
        })
        .collect();
    Suspicion {
        signals,
        is_activity_doubtful: lacks_steps || is_unproven_and_fast,
    }
}

pub fn total_points(signals: &[Signal]) -> i64 {
    signals.iter().map(|signal| signal.points).sum()
}

fn points_of(run: &FinishedRun) -> impl Iterator<Item = &TrackPoint> {
    run.segments.iter().flat_map(|segment| &segment.points)
}

fn mocked_percent(run: &FinishedRun) -> Option<f64> {
    let mocked = points_of(run).filter(|point| point.is_mock).count();
    (mocked > 0).then(|| mocked as f64 / run.point_count() as f64 * 100.0)
}

fn fast_percent(track: &Track, limits: &AntiCheatRules) -> Option<f64> {
    Some(track.too_fast_percent()).filter(|percent| *percent >= limits.fast_percent_to_hold)
}

fn unlikely_kmh(
    activity: Activity,
    cadence: Option<f64>,
    track: &Track,
    limits: &AntiCheatRules,
) -> Option<f64> {
    let has_running_steps = cadence.is_some_and(|cadence| cadence >= limits.min_running_cadence);
    let (limit, is_proven) = match activity {
        Activity::Run => (limits.unlikely_run_kmh, has_running_steps),
        Activity::Ride => (limits.unlikely_ride_kmh, false),
    };
    let average = track.average_kmh();
    (!is_proven && track.distance_meters >= MIN_PACE_METERS && average > limit).then_some(average)
}

fn vehicle_signal(track: &Track) -> Option<f64> {
    let accelerations = vehicle_accelerations(track);
    (accelerations >= MIN_VEHICLE_ACCELERATIONS).then_some(accelerations as f64)
}
