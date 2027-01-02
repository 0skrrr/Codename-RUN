use super::network::{Network, NodeId};
use std::{
    cmp::Ordering,
    collections::{BinaryHeap, HashMap, HashSet},
};

const REPEATED_STREET_DISLIKE: f64 = 4.0;

struct Candidate {
    estimate: f64,
    cost: f64,
    node: NodeId,
}

impl PartialEq for Candidate {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for Candidate {}

impl PartialOrd for Candidate {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Candidate {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .estimate
            .total_cmp(&self.estimate)
            .then_with(|| self.node.cmp(&other.node))
    }
}

impl Network {
    pub fn shortest_path(
        &self,
        from: NodeId,
        to: NodeId,
        used: &HashSet<(NodeId, NodeId)>,
    ) -> Vec<NodeId> {
        let goal = self.position(to);
        let mut best: HashMap<NodeId, (f64, NodeId)> = HashMap::from([(from, (0.0, from))]);
        let mut open = BinaryHeap::from([Candidate {
            estimate: 0.0,
            cost: 0.0,
            node: from,
        }]);
        while let Some(Candidate { cost, node, .. }) = open.pop() {
            if node == to {
                break;
            }
            if best.get(&node).is_some_and(|(known, _)| cost > *known) {
                continue;
            }
            for link in self.links(node) {
                let is_repeated = used.contains(&(node, link.to));
                let dislike = if is_repeated {
                    REPEATED_STREET_DISLIKE
                } else {
                    1.0
                };
                let next_cost = cost + link.cost * dislike;
                if best
                    .get(&link.to)
                    .is_none_or(|(known, _)| next_cost < *known)
                {
                    best.insert(link.to, (next_cost, node));
                    open.push(Candidate {
                        estimate: next_cost + self.position(link.to).distance_m(goal),
                        cost: next_cost,
                        node: link.to,
                    });
                }
            }
        }
        walk_back(&best, from, to)
    }
}

fn walk_back(best: &HashMap<NodeId, (f64, NodeId)>, from: NodeId, to: NodeId) -> Vec<NodeId> {
    let mut path = vec![to];
    let mut at = to;
    while at != from {
        let Some((_, previous)) = best.get(&at) else {
            return vec![from];
        };
        at = *previous;
        path.push(at);
    }
    path.reverse();
    path
}
