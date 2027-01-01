// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

//! The map: nodes, each under another one, and where each is in space. Adding or
//! removing one moves no other.

use std::collections::{BTreeMap, HashMap, HashSet};

use glam::Vec3;

pub const ROOT: u64 = 0;

const THEMES: [&str; 9] = [
    "Water",
    "Energy",
    "Housing",
    "Transport",
    "Food",
    "Health",
    "Schools",
    "Parks",
    "Culture",
];
const SUBJECTS: [&str; 10] = [
    "Needs",
    "Sites",
    "Costs",
    "People",
    "Materials",
    "Risks",
    "Rules",
    "Calendar",
    "Upkeep",
    "Neighbors",
];
const IDEAS: [&str; 10] = [
    "Survey",
    "Sketch",
    "Estimate",
    "Interview",
    "Visit",
    "Model",
    "Trial",
    "Report",
    "Vote",
    "Review",
];

pub struct Node {
    pub parent: Option<u64>,
    pub name: String,
    pub at: Vec3,
    pub depth: i32,
    /// Of its branch of the map, in turns. The root has none.
    pub hue: Option<f32>,
}

impl Node {
    pub fn radius(&self) -> f32 {
        radius(self.depth)
    }
}

/// How many sizes of nodes there are. What is deeper has the last one.
pub const RADII: usize = 5;

/// Of a node at `depth`.
pub fn radius(depth: i32) -> f32 {
    22.0 * 0.54_f32.powi(depth.min(RADII as i32 - 1))
}

/// How far from a node at `depth` those under it are.
pub fn reach(depth: i32) -> f32 {
    (300.0 * 0.32_f32.powi(depth)).max(10.0)
}

pub struct Graph {
    nodes: BTreeMap<u64, Node>,
    /// The key of the next node. None is used twice.
    next: u64,
    /// How many branches the map ever had.
    branches: u32,
}

impl Graph {
    /// A thousand nodes.
    pub fn sample() -> Self {
        let root = Node {
            parent: None,
            name: "A city to live in".into(),
            at: Vec3::ZERO,
            depth: 0,
            hue: None,
        };
        let mut graph = Self {
            nodes: BTreeMap::from([(ROOT, root)]),
            next: ROOT + 1,
            branches: 0,
        };
        for theme in THEMES {
            let theme = graph.add(ROOT, theme);
            for subject in SUBJECTS {
                let subject = graph.add(theme, subject);
                for idea in IDEAS {
                    graph.add(subject, idea);
                }
            }
        }
        graph
    }

    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    pub fn node(&self, key: u64) -> Option<&Node> {
        self.nodes.get(&key)
    }

    pub fn nodes(&self) -> impl Iterator<Item = (u64, &Node)> {
        self.nodes.iter().map(|(&key, node)| (key, node))
    }

    /// Put a node under `parent`, which is one of the map.
    pub fn add(&mut self, parent: u64, name: &str) -> u64 {
        let key = self.next;
        self.next += 1;
        // The golden ratio: two branches that follow each other are far apart.
        self.branches += u32::from(parent == ROOT);
        let above = &self.nodes[&parent];
        let hue = above.hue.unwrap_or(self.branches as f32 * 0.618_034);
        let node = Node {
            parent: Some(parent),
            name: name.into(),
            at: above.at + reach(above.depth) * self.free_direction(parent),
            depth: above.depth + 1,
            hue: Some(hue.fract()),
        };
        self.nodes.insert(key, node);
        key
    }

    /// Where there is the most room around `of`, which is the place of the next
    /// node under it.
    fn free_direction(&self, of: u64) -> Vec3 {
        let center = &self.nodes[&of];
        let above = center.parent.map(|parent| self.nodes[&parent].at);
        let under = self.nodes.values().filter(|n| n.parent == Some(of));
        let taken: Vec<Vec3> = under
            .map(|node| node.at)
            .chain(above)
            .map(|at| (at - center.at).normalize())
            .collect();
        // How near the nearest one is, as a cosine.
        let nearest = |direction: Vec3| {
            let near = taken.iter().map(|taken| taken.dot(direction));
            near.fold(-1.0, f32::max)
        };
        directions()
            .min_by(|&a, &b| nearest(a).total_cmp(&nearest(b)))
            .expect("there are some")
    }

    /// Where to look at a node from, `distance` away: nothing is between, the one
    /// it is under is behind it, or nearly.
    pub fn clear_side(&self, key: u64, distance: f32) -> Vec3 {
        let node = &self.nodes[&key];
        let above = node
            .parent
            .map_or(Vec3::ZERO, |above| self.nodes[&above].at);
        let out = (node.at - above).normalize_or(Vec3::X);
        let room = |from: Vec3| {
            let others = self.nodes.iter().filter(|(other, _)| **other != key);
            let rooms = others.map(|(_, other)| {
                let to = other.at - node.at;
                let on_the_way = from * to.dot(from).clamp(0.0, distance);
                to.distance(on_the_way) - other.radius() - node.radius()
            });
            rooms.fold(f32::INFINITY, f32::min)
        };
        let mut sides: Vec<Vec3> = directions().collect();
        sides.sort_by(|a, b| b.dot(out).total_cmp(&a.dot(out)));
        let clear = sides.iter().find(|side| room(**side) > 0.0);
        *clear.unwrap_or(&sides[0])
    }

    /// Remove a node and all there is under it. Gives how many that was.
    pub fn remove(&mut self, key: u64) -> usize {
        let before = self.nodes.len();
        // A node is always newer than the one it is under.
        let mut gone = HashSet::from([key]);
        for (&key, node) in &self.nodes {
            if node.parent.is_some_and(|parent| gone.contains(&parent)) {
                gone.insert(key);
            }
        }
        self.nodes.retain(|key, _| !gone.contains(key));
        before - self.nodes.len()
    }

    pub fn rename(&mut self, key: u64, name: String) {
        if let Some(node) = self.nodes.get_mut(&key) {
            node.name = name;
        }
    }

    /// From the node above `key` up to the root.
    pub fn above(&self, key: u64) -> impl Iterator<Item = u64> {
        let parent = |key: u64| self.node(key).and_then(|node| node.parent);
        std::iter::successors(parent(key), move |&key| parent(key))
    }

    /// Every node, each followed by those under it.
    pub fn in_order(&self) -> Vec<u64> {
        let mut under: HashMap<u64, Vec<u64>> = HashMap::new();
        for (&key, node) in self.nodes.iter().rev() {
            if let Some(parent) = node.parent {
                under.entry(parent).or_default().push(key);
            }
        }
        let mut order = Vec::with_capacity(self.nodes.len());
        let mut next = vec![ROOT];
        while let Some(key) = next.pop() {
            order.push(key);
            next.extend(under.remove(&key).into_iter().flatten());
        }
        order
    }

    /// How far from the root the map goes.
    pub fn radius(&self) -> f32 {
        let far = self.nodes.values().map(|n| n.at.length() + n.radius());
        far.fold(0.0, f32::max)
    }
}

/// 128 directions, evenly around.
fn directions() -> impl Iterator<Item = Vec3> {
    const COUNT: usize = 128;
    let golden = std::f32::consts::PI * (3.0 - 5.0_f32.sqrt());
    (0..COUNT).map(move |i| {
        let z = 1.0 - 2.0 * (i as f32 + 0.5) / COUNT as f32;
        let (sin, cos) = (golden * i as f32).sin_cos();
        let out = (1.0 - z * z).sqrt();
        Vec3::new(out * cos, out * sin, z)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_node_is_in_another() {
        let mut graph = Graph::sample();
        assert_eq!(graph.len(), 1000);
        // Twice what the sample has under one node.
        for _ in 0..10 {
            graph.add(1, "More");
        }
        let nodes: Vec<&Node> = graph.nodes.values().collect();
        for (i, a) in nodes.iter().enumerate() {
            for b in &nodes[..i] {
                let between = a.at.distance(b.at) - a.radius() - b.radius();
                assert!(between > 0.0, "{} and {}", a.name, b.name);
            }
        }
    }

    #[test]
    fn a_node_goes_with_all_under_it_and_moves_no_other() {
        let mut graph = Graph::sample();
        let theme = graph.in_order()[1];
        let last = *graph.nodes.keys().last().unwrap();
        let before = graph.nodes[&last].at;
        assert_eq!(graph.remove(theme), 111);
        assert_eq!(graph.len(), 889);
        assert_eq!(graph.in_order().len(), 889);
        assert!(graph.nodes[&last].at == before);
        assert!(graph.add(ROOT, "Another") > last, "no key comes back");
    }

    #[test]
    fn the_order_is_the_one_of_an_outline() {
        let graph = Graph::sample();
        let names: Vec<&str> = graph
            .in_order()
            .iter()
            .take(4)
            .map(|key| graph.nodes[key].name.as_str())
            .collect();
        assert_eq!(names, ["A city to live in", "Water", "Needs", "Survey"]);
    }
}
