use super::town::{PackedStreets, StreetClass};
use h3o::LatLng;
use std::collections::HashMap;

const MAIN_ROAD_DISLIKE: f64 = 1.6;

pub type NodeId = usize;

#[derive(Debug, Clone, Copy)]
pub struct Link {
    pub to: NodeId,
    pub cost: f64,
}

pub struct Network {
    positions: Vec<LatLng>,
    links: Vec<Vec<Link>>,
}

impl Network {
    pub fn new(streets: &PackedStreets) -> Self {
        let mut all = Self {
            positions: Vec::new(),
            links: Vec::new(),
        };
        let mut known: HashMap<(u64, u64), NodeId> = HashMap::new();
        for (class, line) in streets.lines() {
            let nodes: Vec<NodeId> = line
                .into_iter()
                .map(|position| {
                    let key = (position.lat().to_bits(), position.lng().to_bits());
                    *known.entry(key).or_insert_with(|| all.add(position))
                })
                .collect();
            nodes
                .windows(2)
                .filter(|pair| pair[0] != pair[1])
                .for_each(|pair| all.connect(pair[0], pair[1], class));
        }
        all.largest_part()
    }

    fn add(&mut self, position: LatLng) -> NodeId {
        self.positions.push(position);
        self.links.push(Vec::new());
        self.positions.len() - 1
    }

    fn connect(&mut self, from: NodeId, to: NodeId, class: StreetClass) {
        let meters = self.positions[from].distance_m(self.positions[to]);
        let cost = match class {
            StreetClass::Main => meters * MAIN_ROAD_DISLIKE,
            StreetClass::Street | StreetClass::Path => meters,
        };
        self.links[from].push(Link { to, cost });
        self.links[to].push(Link { to: from, cost });
    }

    fn largest_part(self) -> Self {
        let mut part_of: Vec<Option<usize>> = vec![None; self.positions.len()];
        let mut sizes: Vec<usize> = Vec::new();
        for start in 0..self.positions.len() {
            if part_of[start].is_some() {
                continue;
            }
            let part = sizes.len();
            sizes.push(0);
            let mut waiting = vec![start];
            while let Some(node) = waiting.pop() {
                if part_of[node].replace(part).is_some() {
                    continue;
                }
                sizes[part] += 1;
                waiting.extend(
                    self.links[node]
                        .iter()
                        .map(|link| link.to)
                        .filter(|to| part_of[*to].is_none()),
                );
            }
        }
        let largest = (0..sizes.len()).max_by_key(|part| sizes[*part]);
        self.only(|node| part_of[node] == largest)
    }

    fn only(&self, is_kept: impl Fn(NodeId) -> bool) -> Self {
        let kept: Vec<NodeId> = (0..self.positions.len())
            .filter(|node| is_kept(*node))
            .collect();
        let new_ids: HashMap<NodeId, NodeId> = kept
            .iter()
            .enumerate()
            .map(|(new, old)| (*old, new))
            .collect();
        let links = kept
            .iter()
            .map(|node| {
                self.links[*node]
                    .iter()
                    .filter_map(|link| {
                        Some(Link {
                            to: *new_ids.get(&link.to)?,
                            cost: link.cost,
                        })
                    })
                    .collect()
            })
            .collect();
        Self {
            positions: kept.iter().map(|node| self.positions[*node]).collect(),
            links,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.positions.is_empty()
    }

    pub fn len(&self) -> usize {
        self.positions.len()
    }

    pub fn position(&self, node: NodeId) -> LatLng {
        self.positions[node]
    }

    pub fn links(&self, node: NodeId) -> &[Link] {
        &self.links[node]
    }

    pub fn nearest(&self, position: LatLng) -> NodeId {
        let width = position.lat().to_radians().cos();
        let gap = |node: &NodeId| {
            let other = self.positions[*node];
            let east = (other.lng() - position.lng()) * width;
            east.powi(2) + (other.lat() - position.lat()).powi(2)
        };
        (0..self.positions.len())
            .min_by(|one, other| gap(one).total_cmp(&gap(other)))
            .unwrap_or(0)
    }
}
