// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

//! What the window shows and edits: the map, its outline, the camera and the
//! selection. The picture, the outline, the pointer, the keyboard and the screen
//! reader all go through it.

use std::cell::{Ref, RefCell};
use std::rc::Rc;

use glam::DVec3;
use teksilo::core::accesskit::{Action, Role};
use teksilo::data::{KeyedSelectionModel, SelectionMode, TreeDataSlice, TreeRow};
use teksilo::gpu::kit::{LabelSheet, Orbit};
use teksilo::prelude::*;

use crate::graph::{Graph, ROOT, reach};

/// How high the text of a name is at most, and at least for it to be shown, in
/// logical points for a user who did not ask for larger text.
pub const READING: f32 = 13.0;
pub const SMALLEST: f32 = 8.0;
/// The text of a name, in radii of its node.
pub const TEXT_PER_RADIUS: f32 = 1.5;

/// The key of the list the nodes are in, for a screen reader.
const NODES: u64 = u64::MAX;

/// `Clone` shares it.
#[derive(Clone)]
pub struct Document {
    graph: Rc<RefCell<Graph>>,
    /// Goes up at each change of the map.
    pub version: Signal<u64>,
    /// The same nodes, as rows.
    pub outline: TreeDataSlice<u64, String>,
    pub selection: KeyedSelectionModel<u64>,
    pub camera: Signal<Orbit>,
    pub hovered: Signal<Option<u64>>,
    /// The node the keyboard is on, as the objects say.
    pub current: Signal<Option<u64>>,
    /// The node being renamed, if one is.
    pub renaming: Signal<Vec<u64>>,
    /// What the user asked text to be multiplied by.
    pub text_scale: Signal<f32>,
    /// The names, as the picture has them.
    pub names: LabelSheet,
}

/// A node that is in the view.
#[derive(Debug, Clone, Copy)]
pub struct Seen {
    pub key: u64,
    pub at: Point,
    /// On the screen.
    pub radius: f32,
    /// The nearer, the larger.
    nearness: f32,
    /// Of its name, where it is large enough to be read. Without width until the
    /// name is on the sheet.
    pub name: Option<Rect>,
}

impl Seen {
    /// The node and its name.
    pub fn bounds(&self) -> Rect {
        let (Point { x, y }, r) = (self.at, self.radius);
        let node = Rect::new(x - r, y - r, r * 2.0, r * 2.0);
        self.name.map_or(node, |name| {
            let (left, right) = (node.x.min(name.x), node.right().max(name.right()));
            Rect::new(left, node.y, right - left, name.bottom() - node.y)
        })
    }
}

impl Document {
    pub fn new() -> Self {
        let graph = Rc::new(RefCell::new(Graph::sample()));
        let outline = TreeDataSlice::new();
        let source = graph.clone();
        outline.set_source(move || {
            let graph = source.borrow();
            let row = |key| {
                let node = graph.node(key)?;
                Some(TreeRow::new(key, node.name.clone(), node.depth as usize))
            };
            graph.in_order().into_iter().filter_map(row).collect()
        });
        outline.reload();
        outline.expand(&ROOT);
        let names = LabelSheet::new();
        names.want(graph.borrow().nodes().map(|(_, node)| node.name.as_str()));
        // How near and how far the eye goes.
        let camera = Orbit::new(DVec3::ZERO, 500.0).range(40.0..=10_000.0);
        let doc = Self {
            graph,
            version: Signal::new(0),
            outline,
            selection: KeyedSelectionModel::new(SelectionMode::Single),
            camera: Signal::new(camera),
            hovered: Signal::new(None),
            current: Signal::new(None),
            renaming: Signal::new(Vec::new()),
            text_scale: Signal::new(1.0),
            names,
        };
        doc.camera.set(doc.whole(Size::new(840.0, 720.0)));
        doc
    }

    pub fn graph(&self) -> Ref<'_, Graph> {
        self.graph.borrow()
    }

    pub fn name(&self, key: u64) -> Option<String> {
        self.graph().node(key).map(|node| node.name.clone())
    }

    pub fn selected(&self) -> Option<u64> {
        self.selection.selected_keys().pop()
    }

    pub fn hover(&self, key: Option<u64>) {
        if self.hovered.get() != key {
            self.hovered.set(key);
        }
    }

    // ── Changes ──

    pub fn add(&self, parent: u64, name: &str) -> u64 {
        let key = self.graph.borrow_mut().add(parent, name);
        self.changed();
        key
    }

    pub fn rename(&self, key: u64, name: String) {
        self.graph.borrow_mut().rename(key, name);
        self.changed();
    }

    /// Remove a node and all there is under it, select the one it was under, and
    /// give how many that was. The root stays.
    pub fn remove(&self, key: u64) -> usize {
        let Some(parent) = self.graph().node(key).and_then(|node| node.parent) else {
            return 0;
        };
        let gone = self.graph.borrow_mut().remove(key);
        let here = |key: &u64| self.graph().node(*key).is_some();
        // Before the map is told: nothing is left that names a node that went.
        if !self.renaming.get().iter().all(here) {
            self.renaming.set(Vec::new());
        }
        if !self.hovered.get().iter().all(here) {
            self.hovered.set(None);
        }
        self.selection.select(parent);
        self.changed();
        gone
    }

    fn changed(&self) {
        self.outline.reload();
        self.version.set(self.version.get() + 1);
    }

    // ── What the view shows ──

    /// The camera before the whole map.
    pub fn whole(&self, size: Size) -> Orbit {
        let radius = self.graph().radius();
        self.camera.get().fit(DVec3::ZERO, radius.into(), size)
    }

    /// The camera before a node, close enough to read what is under it.
    pub fn before(&self, key: u64, size: Size) -> Orbit {
        let graph = self.graph();
        let Some(node) = graph.node(key).filter(|node| node.parent.is_some()) else {
            return self.whole(size);
        };
        let radius = (reach(node.depth - 1) * 0.8).max(40.0);
        let camera = self.camera.get();
        let mut to = camera.fit(node.at.as_dvec3(), radius.into(), size);
        let from = graph.clear_side(key, to.distance as f32).as_dvec3();
        (to.yaw, to.pitch) = (from.y.atan2(from.x), from.z.asin());
        to
    }

    /// The nodes in a view of this size, in the order of the outline.
    pub fn seen(&self, size: Size) -> Vec<Seen> {
        let graph = self.graph();
        let seen = |key| self.see(key, size).filter(|seen| in_view(seen, size));
        graph.in_order().into_iter().filter_map(seen).collect()
    }

    /// Where a node is, in the view or beside it. `None` behind the camera.
    pub fn see(&self, key: u64, size: Size) -> Option<Seen> {
        let graph = self.graph();
        let node = graph.node(key)?;
        let camera = self.camera.get();
        let at = camera.project(node.at.as_dvec3(), size)?;
        let nearness = camera.points_per_unit(node.at.as_dvec3(), size)? as f32;
        let radius = node.radius() * nearness;
        let scale = self.text_scale.get();
        let text = (radius * TEXT_PER_RADIUS).min(READING * scale);
        let name =
            (text >= SMALLEST * scale).then(|| self.names.under(at, radius, &node.name, text));
        Some(Seen {
            key,
            at,
            radius,
            nearness,
            name,
        })
    }

    /// The nearest node at `at`, by itself or by its name. `reach` is how far
    /// beside it still counts.
    pub fn pick(&self, at: Point, reach: f32, size: Size) -> Option<u64> {
        let on = |seen: &Seen| {
            apart(seen.at, at) <= seen.radius + reach
                || seen.name.is_some_and(|name| name.contains(at))
        };
        self.seen(size)
            .into_iter()
            .filter(on)
            .max_by(|a, b| a.nearness.total_cmp(&b.nearness))
            .map(|seen| seen.key)
    }

    // ── For a screen reader and the keyboard ──

    /// The nodes that are near enough for their name to be read. Coming nearer
    /// gives more of them, and the one the keyboard is on stays whatever the camera
    /// does.
    pub fn objects(&self) -> AccessObjects {
        let doc = self.clone();
        AccessObjects::new(move |view| {
            // Orca says "not selected" only of what is in a list of choices.
            let list = AccessObject::new(NODES, Role::ListBox, "Nodes");
            std::iter::once(list).chain(doc.list(view)).collect()
        })
        .follow(&self.camera)
        .update_on(&self.version)
        // A new name has its bounds once it is drawn.
        .update_on(self.names.drawn())
        .update_on(&self.text_scale)
        .update_on(&self.selection.selection_signal())
    }

    fn list(&self, size: Size) -> Vec<AccessObject> {
        let graph = self.graph();
        let current = self.current.get();
        let object = |key| {
            let node = graph.node(key)?;
            let seen = self.see(key, size);
            let read = seen.filter(|seen| seen.name.is_some() && in_view(seen, size));
            if read.is_none() && current != Some(key) {
                return None;
            }
            let under = self.outline.child_keys_of(&key).len();
            let under = match under {
                0 => String::new(),
                1 => ", 1 node under it".into(),
                n => format!(", {n} nodes under it"),
            };
            let above = node.parent.and_then(|parent| graph.node(parent));
            let above = above.map_or("The middle of the map".into(), |n| format!("In {}", n.name));
            let object = AccessObject::new(key, Role::ListBoxOption, node.name.as_str())
                .description(format!("{above}{under}"))
                .selected(self.selection.is_selected(&key))
                .within(NODES)
                .action(Action::Click);
            // Behind the camera, it is nowhere.
            let Some(seen) = seen else {
                return Some(object);
            };
            // What shows of it, or the edge it is past.
            let all = seen.bounds();
            let (left, top) = (all.x.clamp(0.0, size.width), all.y.clamp(0.0, size.height));
            let right = all.right().clamp(0.0, size.width);
            let bottom = all.bottom().clamp(0.0, size.height);
            Some(object.bounds(Rect::new(left, top, right - left, bottom - top)))
        };
        graph.in_order().into_iter().filter_map(object).collect()
    }
}

/// Whether some of the node or of its name shows.
fn in_view(seen: &Seen, size: Size) -> bool {
    let all = seen.bounds();
    all.x < size.width && all.y < size.height && all.right() > 0.0 && all.bottom() > 0.0
}

pub fn apart(a: Point, b: Point) -> f32 {
    (a.x - b.x).hypot(a.y - b.y)
}

pub fn middle(size: Size) -> Point {
    Point::new(size.width * 0.5, size.height * 0.5)
}
