#![allow(clippy::unwrap_used)]

mod support;

use codename_run_game_rules::{
    Capture, GameRules, Holding, RULES_SECTION, Track, hex_at, hexes_inside_loops, hexes_on_path,
};
use codename_run_live_settings::{Catalog, LiveSettings, SettingsDocument};
use h3o::{CellIndex, LatLng};
use std::collections::HashSet;
use support::{Recording, position};

const RUN_POWER: i32 = 100;
const RIDE_POWER: i32 = 35;

fn rules() -> GameRules {
    let catalog = Catalog::built_in().unwrap();
    LiveSettings::new(&catalog, &SettingsDocument::default())
        .section(RULES_SECTION)
        .unwrap()
}

fn hex(x: f64, y: f64) -> CellIndex {
    let (latitude, longitude) = position(x, y);
    hex_at(LatLng::new(latitude, longitude).unwrap())
}

fn path_and_inside(recording: &Recording, rules: &GameRules) -> (Vec<CellIndex>, Vec<CellIndex>) {
    let track = Track::read(&recording.finished(), rules);
    let path = hexes_on_path(&track.counted_stretches);
    let inside = hexes_inside_loops(&path, &track, &rules.loops);
    (path, inside)
}

#[test]
fn a_square_loop_claims_what_the_plan_calculated() {
    let (path, inside) = path_and_inside(&Recording::square(1250.0), &rules());

    assert!((110..=140).contains(&path.len()), "{}", path.len());
    let all = path.len() + inside.len();
    assert!((780..=850).contains(&all), "{all}");
    assert!(inside.contains(&hex(625.0, 625.0)));
    assert!(!inside.contains(&hex(-200.0, 625.0)));
}

#[test]
fn path_and_inside_never_overlap_and_the_path_has_no_holes() {
    let (path, inside) = path_and_inside(&Recording::square(800.0), &rules());

    let unique: HashSet<_> = path.iter().chain(&inside).collect();
    assert_eq!(unique.len(), path.len() + inside.len());
    for hex in &path {
        let touches = |other: &CellIndex| hex.is_neighbor_with(*other).unwrap_or(false);
        assert!(path.iter().any(touches));
    }
}

#[test]
fn loops_are_filled_from_the_path_inwards() {
    let (path, inside) = path_and_inside(&Recording::square(1250.0), &rules());

    let first = inside.first().unwrap();
    let near_path: Vec<CellIndex> = first.grid_disk(1);
    assert!(near_path.iter().any(|hex| path.contains(hex)));
    let middle = inside.iter().position(|at| *at == hex(625.0, 625.0));
    assert!(middle.unwrap() > inside.len() * 3 / 4);
}

#[test]
fn an_open_path_encloses_nothing() {
    let open = Recording::along(&[(0.0, 0.0), (900.0, 0.0), (900.0, 900.0), (0.0, 900.0)]);

    assert!(path_and_inside(&open, &rules()).1.is_empty());
}

#[test]
fn a_loop_closes_near_the_start_but_not_far_from_it() {
    let ending_at = |y| {
        let waypoints = [
            (0.0, 0.0),
            (900.0, 0.0),
            (900.0, 900.0),
            (0.0, 900.0),
            (0.0, y),
        ];
        path_and_inside(&Recording::along(&waypoints), &rules()).1
    };

    assert!(ending_at(45.0).contains(&hex(450.0, 450.0)));
    assert!(ending_at(200.0).is_empty());
}

#[test]
fn a_path_that_crosses_itself_closes_a_loop() {
    let crossing = Recording::along(&[
        (0.0, 0.0),
        (1000.0, 0.0),
        (1000.0, 600.0),
        (500.0, 600.0),
        (500.0, -500.0),
    ]);

    let (_, inside) = path_and_inside(&crossing, &rules());

    assert!(inside.contains(&hex(750.0, 300.0)));
    assert!(!inside.contains(&hex(250.0, 300.0)));
}

#[test]
fn loops_can_be_switched_off() {
    let mut rules = rules();
    rules.loops.is_on = false;

    assert!(
        path_and_inside(&Recording::square(800.0), &rules)
            .1
            .is_empty()
    );
}

#[test]
fn a_run_claims_strengthens_and_wears_down() {
    let pass = |holding: Holding| holding.pass(RUN_POWER, 3);

    let claimed = pass(Holding::Unowned {
        progress_percent: 0,
    });
    let strengthened = pass(Holding::Mine {
        strength_percent: 100,
    });
    let kept = pass(Holding::Mine {
        strength_percent: 300,
    });
    let weakened = pass(Holding::Rival {
        strength_percent: 200,
    });
    let taken = pass(Holding::Rival {
        strength_percent: 100,
    });

    assert_eq!(
        claimed,
        Capture::Claimed {
            strength_percent: 100
        }
    );
    assert_eq!(
        strengthened,
        Capture::Strengthened {
            strength_percent: 200
        }
    );
    assert_eq!(
        kept,
        Capture::Kept {
            strength_percent: 300
        }
    );
    assert_eq!(
        weakened,
        Capture::Weakened {
            strength_percent: 100
        }
    );
    assert_eq!(
        taken,
        Capture::Taken {
            strength_percent: 100
        }
    );
}

#[test]
fn a_fresh_hex_takes_three_rides() {
    let ride = |progress_percent| Holding::Unowned { progress_percent }.pass(RIDE_POWER, 3);

    assert_eq!(
        ride(0),
        Capture::Started {
            progress_percent: 35
        }
    );
    assert_eq!(
        ride(35),
        Capture::Started {
            progress_percent: 70
        }
    );
    assert_eq!(
        ride(70),
        Capture::Claimed {
            strength_percent: 100
        }
    );
}

#[test]
fn one_pass_takes_a_hex_when_the_highest_strength_is_one() {
    let own = Holding::Mine {
        strength_percent: 100,
    }
    .pass(RUN_POWER, 1);

    assert_eq!(
        own,
        Capture::Kept {
            strength_percent: 100
        }
    );
}
