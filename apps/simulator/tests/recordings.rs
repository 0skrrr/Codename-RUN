#![allow(clippy::unwrap_used)]

use codename_run_api_contract::{Activity, FinishedRun, Platform, RunKind};
use codename_run_simulator::{
    features::{
        recordings::{Mover, Phone, move_along, record},
        scenarios::SatelliteReception,
        streets::Town,
    },
    shared::{geo::length_meters, random::Dice},
};
use semver::Version;

const ASKED_METERS: f64 = 5000.0;
const KMH: f64 = 10.0;

fn five_kilometers(seed: u64) -> FinishedRun {
    let town = Town::zlin().unwrap();
    let mut dice = Dice::new(seed, "test");
    let home = town.random_home(1500.0, &mut dice);
    let path = town.round_trip(home, ASKED_METERS, &mut dice);
    let meters = length_meters(&path);
    assert!((0.7..1.3).contains(&(meters / ASKED_METERS)), "{meters}");
    let phone = Phone {
        platform: Platform::Android,
        app_version: Version::new(0, 1, 0),
        reception: Some(SatelliteReception::City),
        has_step_sensor: true,
        is_mocking: false,
        sample_seconds: 3.0,
    };
    let moments = move_along(&path, &Mover::on_foot(KMH), &mut dice);
    record(
        &moments,
        Activity::Run,
        RunKind::Territory,
        &phone,
        0.0,
        &mut dice,
    )
}

#[test]
fn a_run_follows_streets_at_a_believable_speed() {
    let run = five_kilometers(1);
    let hours = (run.finished_at_ms - run.started_at_ms) as f64 / 3_600_000.0;

    assert!((0.3..0.8).contains(&hours), "{hours}");
    assert!(run.point_count() > 300);
}

#[test]
fn the_same_seed_gives_the_same_run() {
    let json = |seed| serde_json::to_string(&five_kilometers(seed)).unwrap();

    assert_eq!(json(7), json(7));
    assert_ne!(json(7), json(8));
}
