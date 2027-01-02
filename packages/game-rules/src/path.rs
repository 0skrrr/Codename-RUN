use crate::{
    geo::{between, hex_at},
    track::Stretch,
};
use h3o::CellIndex;
use std::collections::HashSet;

const SAMPLE_METERS: f64 = 5.0;

pub fn hexes_on_path(stretches: &[Stretch]) -> Vec<CellIndex> {
    let mut seen = HashSet::new();
    stretches
        .iter()
        .flat_map(hexes_in_order)
        .filter(|hex| seen.insert(*hex))
        .collect()
}

fn hexes_in_order(stretch: &Stretch) -> Vec<CellIndex> {
    let mut hexes: Vec<CellIndex> = Vec::new();
    for legs in stretch.windows(2) {
        let (from, to) = (legs[0].position, legs[1].position);
        let samples = (from.distance_m(to) / SAMPLE_METERS).ceil().max(1.0) as u32;
        for sample in 0..=samples {
            let share = f64::from(sample) / f64::from(samples);
            if let Some(position) = between(from, to, share) {
                append_connected(&mut hexes, hex_at(position));
            }
        }
    }
    hexes
}

pub fn append_connected(hexes: &mut Vec<CellIndex>, hex: CellIndex) {
    match hexes.last().copied() {
        Some(last) if last == hex => {}
        Some(last) => match last.grid_path_cells::<Vec<_>>(hex) {
            Ok(steps) => hexes.extend(steps.into_iter().skip(1)),
            Err(_) => hexes.push(hex),
        },
        None => hexes.push(hex),
    }
}
