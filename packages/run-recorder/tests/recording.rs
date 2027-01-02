#![allow(clippy::expect_used)]

use codename_run_api_contract::{Activity, Platform, RUN_FORMAT_VERSION, RunKind, TrackPoint};
use codename_run_recorder::{JournalEntry, Recording, RecordingState, StartedEntry};
use semver::Version;

const START_MS: i64 = 1_798_700_000_000;
const METERS_PER_LATITUDE_DEGREE: f64 = 111_195.08;

fn started() -> JournalEntry {
    JournalEntry::Started(StartedEntry {
        at_ms: START_MS,
        format_version: RUN_FORMAT_VERSION,
        platform: Platform::Android,
        app_version: Version::new(0, 0, 1),
        activity: Some(Activity::Ride),
        kind: Some(RunKind::TradeRoute),
    })
}

fn point_at(second: i64, meters_north: f64) -> TrackPoint {
    TrackPoint {
        recorded_at_ms: START_MS + second * 1000,
        gps_time_ms: None,
        latitude: 49.2 + meters_north / METERS_PER_LATITUDE_DEGREE,
        longitude: 17.66,
        accuracy_meters: Some(4.0),
        altitude_meters: None,
        altitude_accuracy_meters: None,
        speed_meters_per_second: None,
        bearing_degrees: None,
        steps_per_minute: None,
        is_mock: false,
    }
}

fn running(seconds: std::ops::RangeInclusive<i64>) -> impl Iterator<Item = JournalEntry> {
    seconds.map(|second| JournalEntry::Point(point_at(second, second as f64 * 3.0)))
}

fn at(second: i64) -> i64 {
    START_MS + second * 1000
}

fn record(entries: impl IntoIterator<Item = JournalEntry>) -> Recording {
    Recording::from_entries(std::iter::once(started()).chain(entries)).expect("a started run")
}

fn assert_close(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "{actual} is not within {tolerance} of {expected}"
    );
}

#[test]
fn measures_a_steady_run() {
    let stats = record(running(0..=1000)).stats();

    assert_close(stats.distance_meters, 3000.0, 6.0);
    assert_eq!(stats.duration_ms, 1_000_000);
    assert_close(
        stats.average_pace_seconds_per_km.expect("a pace"),
        333.3,
        1.0,
    );
    assert_close(
        stats.current_pace_seconds_per_km.expect("a pace"),
        333.3,
        20.0,
    );
}

#[test]
fn standing_still_with_drifting_gps_adds_no_distance() {
    let drifting = (0..600).map(|second| {
        let drift_meters = if second % 2 == 0 { 0.0 } else { 4.0 };
        JournalEntry::Point(point_at(second, drift_meters))
    });

    assert_eq!(record(drifting).stats().distance_meters, 0.0);
}

#[test]
fn a_gps_jump_adds_no_distance_but_stays_in_the_track() {
    let mut entries: Vec<_> = running(0..=100).collect();
    entries.insert(50, JournalEntry::Point(point_at(49, 5000.0)));

    let recording = record(
        entries
            .into_iter()
            .chain([JournalEntry::Finished { at_ms: at(100) }]),
    );

    assert_close(recording.stats().distance_meters, 300.0, 6.0);
    let run = recording.into_finished_run().expect("a finished run");
    assert_eq!(run.point_count(), 102);
}

#[test]
fn a_wrong_first_position_does_not_stop_the_distance() {
    let far_away = JournalEntry::Point(point_at(0, 9_000_000.0));
    let stats = record(std::iter::once(far_away).chain(running(1..=100))).stats();

    assert_close(stats.distance_meters, 291.0, 6.0);
}

#[test]
fn inaccurate_points_add_no_distance_but_stay_in_the_track() {
    let mut inaccurate = point_at(5, 15.0);
    inaccurate.accuracy_meters = Some(80.0);

    let recording = record([
        JournalEntry::Point(point_at(0, 0.0)),
        JournalEntry::Point(inaccurate),
        JournalEntry::Finished { at_ms: at(6) },
    ]);

    assert_eq!(recording.stats().distance_meters, 0.0);
    let run = recording.into_finished_run().expect("a finished run");
    assert_eq!(run.point_count(), 2);
}

#[test]
fn a_pause_counts_neither_time_nor_distance() {
    let recording = record(
        running(0..=100)
            .chain([JournalEntry::Paused { at_ms: at(100) }])
            .chain([JournalEntry::Point(point_at(150, 450.0))])
            .chain([JournalEntry::Resumed { at_ms: at(400) }])
            .chain(running(400..=500))
            .chain([JournalEntry::Finished { at_ms: at(500) }]),
    );

    assert_close(recording.stats().distance_meters, 600.0, 12.0);
    assert_eq!(recording.stats().duration_ms, 200_000);
    let run = recording.into_finished_run().expect("a finished run");
    assert_eq!(run.segments.len(), 2);
    assert_eq!(run.segments[0].ended_at_ms, at(100));
    assert_eq!(run.segments[1].started_at_ms, at(400));
    assert_eq!(run.check(), Ok(()));
}

#[test]
fn a_crash_leaves_a_gap_between_the_last_point_and_the_resume() {
    let recording = record(
        running(0..=100)
            .chain([JournalEntry::Resumed { at_ms: at(300) }])
            .chain(running(300..=400))
            .chain([JournalEntry::Finished { at_ms: at(400) }]),
    );

    assert_eq!(recording.stats().duration_ms, 200_000);
    let run = recording.into_finished_run().expect("a finished run");
    assert_eq!(run.segments[0].ended_at_ms, at(100));
    assert_eq!(run.segments[1].started_at_ms, at(300));
}

#[test]
fn live_time_moves_on_without_new_points_and_stops_in_a_pause() {
    let mut recording = record(running(0..=10));
    assert_eq!(recording.live_stats(at(25)).duration_ms, 25_000);

    recording.apply(JournalEntry::Paused { at_ms: at(30) });

    assert_eq!(recording.state(), RecordingState::Paused);
    assert_eq!(recording.live_stats(at(90)).duration_ms, 30_000);
}

#[test]
fn a_position_from_before_the_run_is_left_out() {
    let recording = record([
        JournalEntry::Point(point_at(-20, 900.0)),
        JournalEntry::Finished { at_ms: at(5) },
    ]);

    let run = recording.into_finished_run().expect("a finished run");
    assert_eq!(run.point_count(), 0);
    assert_eq!(run.check(), Ok(()));
}
