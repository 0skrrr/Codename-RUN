#![allow(clippy::unwrap_used)]

mod support;

use codename_run_api_contract::{FinishedRun, SignalCode};
use codename_run_game_rules::{
    GameRules, RULES_SECTION, TimedPath, Track, Travel, is_possible_travel, is_same_recording,
    judge_recording, on_gps_time, total_points,
};
use codename_run_live_settings::{Catalog, LiveSettings, SettingsDocument};
use h3o::LatLng;
use support::{Recording, START_MS};

const HOUR_MS: i64 = 3_600_000;
const ZLIN: (f64, f64) = (49.22, 17.66);
const BRNO: (f64, f64) = (49.19, 16.61);
const DELHI: (f64, f64) = (28.61, 77.21);

fn rules() -> GameRules {
    let catalog = Catalog::built_in().unwrap();
    LiveSettings::new(&catalog, &SettingsDocument::default())
        .section(RULES_SECTION)
        .unwrap()
}

fn signals(run: &FinishedRun) -> Vec<SignalCode> {
    let rules = rules();
    let judged = judge_recording(run, &Track::read(run, &rules), &rules);
    judged.signals.iter().map(|signal| signal.code).collect()
}

fn is_held(run: &FinishedRun) -> bool {
    let rules = rules();
    let judged = judge_recording(run, &Track::read(run, &rules), &rules);
    total_points(&judged.signals) >= rules.anti_cheat.hold_at_points
}

fn straight(meters: f64) -> Recording {
    Recording::along(&[(0.0, 0.0), (meters, 0.0)])
}

#[test]
fn honest_runs_and_rides_raise_no_signal() {
    for recording in [
        straight(5000.0),
        straight(5000.0).at_kmh(6.0),
        straight(5000.0).at_kmh(19.0),
        straight(5000.0).with_cadence(None),
        straight(9000.0).riding().at_kmh(28.0),
    ] {
        assert_eq!(signals(&recording.finished()), []);
    }
}

#[test]
fn a_stroller_without_steps_is_not_held_but_counts_less() {
    let rules = rules();
    let run = straight(5000.0).with_cadence(Some(20.0)).finished();
    let judged = judge_recording(&run, &Track::read(&run, &rules), &rules);

    assert_eq!(judged.signals[0].code, SignalCode::MissingSteps);
    assert!(judged.is_activity_doubtful);
    assert!(!is_held(&run));
}

#[test]
fn a_bike_recorded_as_a_run_is_held() {
    let bike = straight(5000.0)
        .at_kmh(21.0)
        .with_cadence(Some(0.0))
        .finished();

    assert_eq!(
        signals(&bike),
        [SignalCode::MissingSteps, SignalCode::UnlikelyPace]
    );
    assert!(is_held(&bike));
}

#[test]
fn a_car_earns_nothing() {
    let rules = rules();
    let car = straight(5000.0)
        .at_kmh(50.0)
        .with_cadence(Some(0.0))
        .finished();

    let track = Track::read(&car, &rules);

    assert!(track.counted_distance_meters < 1.0);
    assert!(track.too_fast_percent() > 99.0);
}

#[test]
fn only_the_fast_part_of_a_run_is_left_out() {
    let rules = rules();
    let mut run = straight(3000.0).finished();
    let mut drive = Recording::along(&[(3000.0, 0.0), (3500.0, 0.0)]).at_kmh(40.0);
    drive.started_at_ms = run.finished_at_ms;
    let drive = drive.finished();
    run.finished_at_ms = drive.finished_at_ms;
    run.segments[0].ended_at_ms = drive.finished_at_ms;
    run.segments[0]
        .points
        .extend(drive.segments[0].points.clone());

    let track = Track::read(&run, &rules);

    assert!((track.distance_meters - 3500.0).abs() < 60.0);
    assert!((track.counted_distance_meters - 3000.0).abs() < 60.0);
}

#[test]
fn mocked_and_inaccurate_points_never_count() {
    let rules = rules();
    let mut mocked = straight(2000.0).finished();
    let mut inaccurate = mocked.clone();
    for point in &mut mocked.segments[0].points {
        point.is_mock = true;
    }
    for point in &mut inaccurate.segments[0].points {
        point.accuracy_meters = Some(40.0);
    }

    assert!(signals(&mocked).contains(&SignalCode::MockedLocation));
    for run in [mocked, inaccurate] {
        assert!(Track::read(&run, &rules).stretches.is_empty());
    }
}

#[test]
fn a_single_stray_point_is_dropped_and_a_lasting_jump_splits_the_track() {
    let rules = rules();
    let mut stray = straight(2000.0).finished();
    stray.segments[0].points[300].latitude += 0.01;
    let mut jump = straight(2000.0).finished();
    for point in &mut jump.segments[0].points[300..] {
        point.latitude += 0.01;
    }

    assert_eq!(Track::read(&stray, &rules).stretches.len(), 1);
    let jumped = Track::read(&jump, &rules);
    assert_eq!(jumped.stretches.len(), 2);
    assert!((jumped.distance_meters - 2000.0).abs() < 60.0);
}

#[test]
fn a_computer_drawn_track_is_too_regular() {
    for drawn in [straight(5000.0), Recording::square(400.0)] {
        let drawn = drawn.without_jitter().finished();

        assert_eq!(signals(&drawn), [SignalCode::TooRegular]);
        assert!(is_held(&drawn));
    }
}

#[test]
fn repeated_hard_acceleration_looks_like_a_vehicle() {
    let mut drive = straight(6000.0).riding().at_kmh(30.0).finished();
    for (second, point) in drive.segments[0].points.iter_mut().enumerate() {
        let is_moving = second % 60 >= 20;
        point.speed_meters_per_second = Some(if is_moving { 14.0 } else { 0.0 });
    }

    assert!(signals(&drive).contains(&SignalCode::VehicleAcceleration));
}

#[test]
fn a_bus_without_step_data_is_no_proven_run() {
    let rules = rules();
    let mut bus = straight(4000.0).at_kmh(13.0).with_cadence(None).finished();
    let is_doubtful = |run: &FinishedRun| {
        judge_recording(run, &Track::read(run, &rules), &rules).is_activity_doubtful
    };
    assert!(!is_doubtful(&bus));

    for (second, point) in bus.segments[0].points.iter_mut().enumerate() {
        let is_moving = second % 60 >= 20;
        point.speed_meters_per_second = Some(if is_moving { 11.0 } else { 0.0 });
    }

    assert!(is_doubtful(&bus));
}

#[test]
fn a_phone_clock_far_from_gps_time_is_a_signal() {
    let mut run = straight(2000.0).finished();
    for point in &mut run.segments[0].points {
        point.gps_time_ms = Some(point.recorded_at_ms - HOUR_MS);
    }

    assert_eq!(signals(&run), [SignalCode::ClockMismatch]);
    let corrected = on_gps_time(run.clone());
    assert_eq!(corrected.started_at_ms, run.started_at_ms - HOUR_MS);
    assert!(signals(&corrected).is_empty());
}

#[test]
fn finds_replays_but_not_the_same_route_run_again() {
    let rules = rules();
    let path = |run: &Recording| TimedPath::of(&Track::read(&run.finished(), &rules));
    let original = path(&straight(3000.0));
    let noisy_replay = path(&straight(3000.0).starting_at(START_MS + 24 * HOUR_MS));
    let cut_replay = path(&Recording::along(&[(150.0, 0.0), (3000.0, 0.0)]));
    let next_day = path(&straight(3000.0).at_kmh(10.4));

    assert!(is_same_recording(&original, &noisy_replay));
    assert!(is_same_recording(&original, &cut_replay));
    assert!(!is_same_recording(&original, &next_day));
}

#[test]
fn travel_between_runs_must_be_possible() {
    let limits = rules().anti_cheat;
    let is_possible = |from: (f64, f64), to: (f64, f64), hours: f64| {
        let travel = Travel {
            from: LatLng::new(from.0, from.1).unwrap(),
            to: LatLng::new(to.0, to.1).unwrap(),
            duration_ms: (hours * HOUR_MS as f64) as i64,
        };
        is_possible_travel(&travel, &limits)
    };

    assert!(is_possible(ZLIN, BRNO, 1.0));
    assert!(!is_possible(ZLIN, BRNO, 0.3));
    assert!(!is_possible(ZLIN, DELHI, 1.0));
    assert!(is_possible(ZLIN, DELHI, 24.0));
}
