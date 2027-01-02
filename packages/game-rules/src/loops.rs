use crate::{path::append_connected, settings::LoopRules, track::Track};
use h3o::{CellIndex, CoordIJ, LocalIJ};
use std::collections::VecDeque;

const NEIGHBORS: [(i32, i32); 6] = [(1, 0), (0, 1), (-1, 0), (0, -1), (1, 1), (-1, -1)];
const MAX_GRID_CELLS: usize = 20_000_000;

pub fn hexes_inside_loops(path: &[CellIndex], track: &Track, rules: &LoopRules) -> Vec<CellIndex> {
    if !rules.is_on || path.is_empty() {
        return Vec::new();
    }
    let mut walls = path.to_vec();
    walls.extend(closing_hexes(track, rules.closing_distance_meters));
    let mut inside = enclosed_hexes(&walls).unwrap_or_default();
    let closing = &walls[path.len()..];
    let unvisited = closing.iter().filter(|hex| !path.contains(hex)).copied();
    if !inside.is_empty() {
        inside.extend(unvisited);
    }
    inside
}

fn closing_hexes(track: &Track, max_meters: f64) -> Vec<CellIndex> {
    let (Some(first), Some(last)) = (track.first(), track.last()) else {
        return Vec::new();
    };
    if first.position.distance_m(last.position) > max_meters {
        return Vec::new();
    }
    let mut hexes = vec![crate::geo::hex_at(last.position)];
    append_connected(&mut hexes, crate::geo::hex_at(first.position));
    hexes
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mark {
    Unknown,
    Wall,
    Outside,
    Inside,
}

struct Grid {
    anchor: CellIndex,
    min_i: i32,
    min_j: i32,
    width: usize,
    height: usize,
    marks: Vec<Mark>,
}

fn enclosed_hexes(walls: &[CellIndex]) -> Option<Vec<CellIndex>> {
    let anchor = *walls.first()?;
    let coordinates: Vec<CoordIJ> = walls
        .iter()
        .map(|hex| hex.to_local_ij(anchor).ok().map(|local| local.coord))
        .collect::<Option<_>>()?;
    let mut grid = Grid::around(anchor, &coordinates)?;
    let wall_positions: Vec<usize> = coordinates
        .iter()
        .filter_map(|coordinate| grid.position(coordinate.i, coordinate.j))
        .collect();
    for position in &wall_positions {
        grid.marks[*position] = Mark::Wall;
    }
    grid.spread(vec![0], Mark::Outside);
    let inside = grid.spread(wall_positions, Mark::Inside);
    Some(inside.into_iter().filter_map(|at| grid.hex(at)).collect())
}

impl Grid {
    fn around(anchor: CellIndex, coordinates: &[CoordIJ]) -> Option<Self> {
        let min_i = coordinates.iter().map(|at| at.i).min()? - 1;
        let max_i = coordinates.iter().map(|at| at.i).max()? + 1;
        let min_j = coordinates.iter().map(|at| at.j).min()? - 1;
        let max_j = coordinates.iter().map(|at| at.j).max()? + 1;
        let width = usize::try_from(max_i - min_i + 1).ok()?;
        let height = usize::try_from(max_j - min_j + 1).ok()?;
        let cells = width
            .checked_mul(height)
            .filter(|cells| *cells <= MAX_GRID_CELLS)?;
        Some(Self {
            anchor,
            min_i,
            min_j,
            width,
            height,
            marks: vec![Mark::Unknown; cells],
        })
    }

    fn position(&self, i: i32, j: i32) -> Option<usize> {
        let column = usize::try_from(i - self.min_i).ok()?;
        let row = usize::try_from(j - self.min_j).ok()?;
        (column < self.width && row < self.height).then(|| row * self.width + column)
    }

    fn coordinate(&self, position: usize) -> (i32, i32) {
        let column = (position % self.width) as i32;
        let row = (position / self.width) as i32;
        (self.min_i + column, self.min_j + row)
    }

    fn hex(&self, position: usize) -> Option<CellIndex> {
        let (i, j) = self.coordinate(position);
        CellIndex::try_from(LocalIJ::new(self.anchor, CoordIJ::new(i, j))).ok()
    }

    fn spread(&mut self, from: Vec<usize>, mark: Mark) -> Vec<usize> {
        let mut reached = Vec::new();
        let mut queue = VecDeque::from(from);
        while let Some(position) = queue.pop_front() {
            let (i, j) = self.coordinate(position);
            for (di, dj) in NEIGHBORS {
                let Some(next) = self.position(i + di, j + dj) else {
                    continue;
                };
                if self.marks[next] == Mark::Unknown {
                    self.marks[next] = mark;
                    reached.push(next);
                    queue.push_back(next);
                }
            }
        }
        reached
    }
}
