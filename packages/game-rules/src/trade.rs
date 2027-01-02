use std::collections::{BTreeMap, HashMap, HashSet};

use h3o::CellIndex;

const SAME_ROUTE_PERCENT: usize = 70;
const PERCENT: usize = 100;

pub fn hexes_along<'a>(
    path: &[CellIndex],
    candidates: impl Iterator<Item = &'a CellIndex>,
) -> HashSet<CellIndex> {
    let near: HashSet<CellIndex> = path
        .iter()
        .flat_map(|hex| hex.grid_disk::<Vec<_>>(1))
        .collect();
    candidates
        .filter(|hex| near.contains(hex))
        .copied()
        .collect()
}

pub fn is_same_route(route: &[CellIndex], path: &[CellIndex]) -> bool {
    let shared = hexes_along(path, route.iter()).len();
    shared * PERCENT >= route.len() * SAME_ROUTE_PERCENT
}

pub fn narrowest(capacities: impl Iterator<Item = i64>) -> i64 {
    capacities.min().unwrap_or(0)
}

pub fn runner_shares<P: Copy + Ord>(
    amount: i64,
    runs_by_hex: &HashMap<CellIndex, Vec<(P, i64)>>,
) -> BTreeMap<P, i64> {
    let mut shares: BTreeMap<P, f64> = BTreeMap::new();
    let hexes = runs_by_hex.len().max(1) as f64;
    for runners in runs_by_hex.values() {
        let runs: i64 = runners.iter().map(|(_, runs)| runs).sum();
        for (player, player_runs) in runners {
            *shares.entry(*player).or_default() += *player_runs as f64 / runs.max(1) as f64 / hexes;
        }
    }
    shares
        .into_iter()
        .map(|(player, share)| {
            (
                player,
                (share * amount as f64 + f64::EPSILON).floor() as i64,
            )
        })
        .filter(|(_, goods)| *goods > 0)
        .collect()
}
