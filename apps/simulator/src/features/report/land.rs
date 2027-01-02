use crate::features::simulation::{Snapshot, VariantResult};
use h3o::{CellIndex, LatLng};
use serde::Serialize;
use std::{collections::HashMap, error::Error};

const DEGREE_SCALE: f64 = 1e6;
const NOBODY: i64 = -1;

#[derive(Debug, Default, Serialize)]
pub struct Hexes {
    outline: Vec<[i64; 2]>,
    centers: Vec<[i64; 2]>,
}

pub type LandChanges = Vec<Vec<i64>>;

#[derive(Default)]
struct HexIndex {
    numbers: HashMap<String, i64>,
    hexes: Hexes,
}

fn scaled(latitude: f64, longitude: f64) -> [i64; 2] {
    [latitude, longitude].map(|degrees| (degrees * DEGREE_SCALE).round() as i64)
}

impl HexIndex {
    fn number(&mut self, hex: &str) -> Result<i64, Box<dyn Error>> {
        if let Some(number) = self.numbers.get(hex) {
            return Ok(*number);
        }
        let cell: CellIndex = hex.parse()?;
        let center = LatLng::from(cell);
        if self.hexes.outline.is_empty() {
            self.hexes.outline = cell
                .boundary()
                .iter()
                .map(|corner| scaled(corner.lat() - center.lat(), corner.lng() - center.lng()))
                .collect();
        }
        let number = self.hexes.centers.len() as i64;
        self.hexes.centers.push(scaled(center.lat(), center.lng()));
        self.numbers.insert(hex.to_owned(), number);
        Ok(number)
    }

    fn changes(&mut self, snapshots: &[Snapshot]) -> Result<LandChanges, Box<dyn Error>> {
        let mut before: HashMap<i64, (i64, i64)> = HashMap::new();
        let mut days = Vec::new();
        for Snapshot(hexes) in snapshots {
            let mut now = HashMap::new();
            for (hex, owner, strength) in hexes {
                now.insert(self.number(hex)?, (*owner as i64, i64::from(*strength)));
            }
            days.push(differences(&before, &now));
            before = now;
        }
        Ok(days)
    }
}

fn differences(before: &HashMap<i64, (i64, i64)>, now: &HashMap<i64, (i64, i64)>) -> Vec<i64> {
    let changed = now
        .iter()
        .filter(|(hex, land)| before.get(hex) != Some(land))
        .map(|(hex, (owner, strength))| [*hex, *owner, *strength]);
    let lost = before
        .keys()
        .filter(|hex| !now.contains_key(hex))
        .map(|hex| [*hex, NOBODY, 0]);
    let mut all: Vec<[i64; 3]> = changed.chain(lost).collect();
    all.sort_unstable();
    all.concat()
}

pub fn pack_land(variants: &[VariantResult]) -> Result<(Hexes, Vec<LandChanges>), Box<dyn Error>> {
    let mut index = HexIndex::default();
    let changes = variants
        .iter()
        .map(|variant| index.changes(&variant.snapshots))
        .collect::<Result<_, _>>()?;
    Ok((index.hexes, changes))
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIRST: &str = "8b1e046e5b1efff";
    const SECOND: &str = "8b1e046e5b13fff";

    fn evening(hexes: &[(&str, usize, i32)]) -> Snapshot {
        Snapshot(
            hexes
                .iter()
                .map(|(hex, owner, strength)| ((*hex).to_owned(), *owner, *strength))
                .collect(),
        )
    }

    #[test]
    fn only_changes_are_kept_for_each_day() {
        let days = [
            evening(&[(FIRST, 0, 100), (SECOND, 1, 100)]),
            evening(&[(FIRST, 0, 100), (SECOND, 2, 50)]),
            evening(&[(SECOND, 2, 50)]),
        ];
        let mut index = HexIndex::default();
        let changes = index.changes(&days).unwrap();
        assert_eq!(
            changes,
            [vec![0, 0, 100, 1, 1, 100], vec![1, 2, 50], vec![0, -1, 0]]
        );
        assert_eq!(index.hexes.centers.len(), 2);
        assert_eq!(index.hexes.outline.len(), 6);
    }
}
