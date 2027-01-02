#![allow(clippy::unwrap_used)]

mod support;

use codename_run_game_rules::{hex_at, hexes_along, is_same_route, narrowest, runner_shares};
use h3o::{CellIndex, LatLng};
use std::collections::HashMap;
use support::position;

fn street(y: f64, meters: u32) -> Vec<CellIndex> {
    let mut hexes: Vec<CellIndex> = (0..meters / 10)
        .map(|step| {
            let (latitude, longitude) = position(f64::from(step) * 10.0, y);
            hex_at(LatLng::new(latitude, longitude).unwrap())
        })
        .collect();
    hexes.dedup();
    hexes
}

#[test]
fn a_route_is_recognised_despite_gps_drift() {
    let route = street(0.0, 2000);

    assert!(is_same_route(&route, &street(25.0, 2000)));
    assert!(!is_same_route(&route, &street(400.0, 2000)));
    assert!(!is_same_route(&route, &street(0.0, 1000)));
    assert_eq!(
        hexes_along(&street(25.0, 2000), route.iter()).len(),
        route.len()
    );
}

#[test]
fn the_narrowest_part_limits_a_route() {
    assert_eq!(narrowest([600, 200, 1000].into_iter()), 200);
    assert_eq!(narrowest(std::iter::empty()), 0);
}

#[test]
fn shares_follow_who_ran_which_part_and_how_often() {
    let hexes = street(0.0, 200);
    let mut runs_by_hex = HashMap::from([(hexes[0], vec![('a', 3), ('b', 1)])]);
    runs_by_hex.insert(hexes[1], vec![('a', 1)]);

    let shares = runner_shares(80, &runs_by_hex);

    assert_eq!(shares[&'a'], 70);
    assert_eq!(shares[&'b'], 10);
}
