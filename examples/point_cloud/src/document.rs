// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

//! What the window shows and edits: the scan, the camera, and the distances
//! measured between its points.

use std::cell::{Cell, Ref, RefCell};
use std::cmp::Ordering;
use std::rc::Rc;
use std::sync::Arc;

use teksilo::core::accesskit::{Action, Role};
use teksilo::data::{ListModel, SelectionMode, SelectionModel};
use teksilo::gpu::kit::{LabelSheet, Orbit};
use teksilo::prelude::*;

use crate::scan::{SIDE, SITE, Tile, nearest};

/// The key of the list the measures are in, for a screen reader.
const MEASURES: u64 = u64::MAX;

/// The size of the lengths, in logical points, for a user who did not ask for
/// larger text.
pub const TEXT: f32 = 13.0;

/// The distance between two points of the scan.
#[derive(Debug, Clone, PartialEq)]
pub struct Measure {
    pub key: u32,
    pub ends: [[f64; 3]; 2],
}

impl Measure {
    pub fn name(&self) -> String {
        format!("Measure {}", self.key)
    }

    /// As it is written beside it.
    pub fn length(&self) -> String {
        format!("{:.2} m", apart(self.ends))
    }

    /// How much higher one end is, and how far it is on a map.
    pub fn parts(&self) -> String {
        let [a, b] = self.ends;
        let flat = (b[0] - a[0]).hypot(b[1] - a[1]);
        format!("{flat:.2} m across, {:.2} m in height", (b[2] - a[2]).abs())
    }

    pub fn middle(&self) -> [f64; 3] {
        let [a, b] = self.ends;
        [0, 1, 2].map(|n| (a[n] + b[n]) * 0.5)
    }
}

/// The middle of the site, a little above the ground.
fn middle() -> [f64; 3] {
    let half = f64::from(SIDE) * 0.5;
    [SITE[0] + half, SITE[1] + half, SITE[2] + 6.0]
}

pub fn apart([a, b]: [[f64; 3]; 2]) -> f64 {
    let [x, y, z] = [0, 1, 2].map(|n| b[n] - a[n]);
    (x * x + y * y + z * z).sqrt()
}

/// A position as a surveyor reads it.
pub fn position([x, y, z]: [f64; 3]) -> String {
    format!("E {x:.2}, N {y:.2}, height {z:.2}")
}

/// `Clone` shares it.
#[derive(Clone)]
pub struct Document {
    tiles: Rc<RefCell<Vec<Arc<Tile>>>>,
    /// How many points there are.
    pub points: Signal<usize>,
    pub measures: ListModel<Measure>,
    /// Goes up at each change of the measures.
    pub version: Signal<u64>,
    pub selection: SelectionModel,
    /// The measure the keyboard is on, in the picture.
    pub current: Signal<Option<u32>>,
    next: Rc<Cell<u32>>,
    pub camera: Signal<Orbit>,
    /// The point of the scan under the pointer, or in the middle of the view for
    /// the keyboard.
    pub under: Signal<Option<[f64; 3]>>,
    /// The first end of the next measure.
    pub first: Signal<Option<[f64; 3]>>,
    /// The lengths, as the picture has them.
    pub lengths: LabelSheet,
    /// The window's, once it is built.
    pub text_scale: Signal<f32>,
}

impl Document {
    pub fn new() -> Self {
        // How near and how far the eye goes.
        let mut camera = Orbit::new(middle(), 190.0).range(0.5..=800.0);
        (camera.yaw, camera.pitch) = (-1.15, 0.55);
        Self {
            tiles: Rc::default(),
            points: Signal::new(0),
            measures: ListModel::new(),
            version: Signal::new(0),
            selection: SelectionModel::new(SelectionMode::Single),
            current: Signal::new(None),
            next: Rc::new(Cell::new(1)),
            camera: Signal::new(camera),
            under: Signal::new(None),
            first: Signal::new(None),
            lengths: LabelSheet::new(),
            text_scale: Signal::new(1.0),
        }
    }

    // ── The scan ──

    /// Forget it, before another one comes.
    pub fn clear_scan(&self) {
        self.tiles.borrow_mut().clear();
        self.points.set(0);
    }

    pub fn add_tile(&self, tile: Arc<Tile>) {
        let points = self.points.get() + tile.dots.len();
        self.tiles.borrow_mut().push(tile);
        self.points.set(points);
    }

    /// Those that have come.
    pub fn tiles(&self) -> Ref<'_, [Arc<Tile>]> {
        Ref::map(self.tiles.borrow(), Vec::as_slice)
    }

    /// The point of the scan at `at`, or as near as `reach` logical points.
    pub fn pick(&self, at: Point, reach: f32, size: Size) -> Option<[f64; 3]> {
        let camera = self.camera.get();
        let ray = camera.ray(at, size);
        // A meter before the eye.
        let per_meter = camera.points_per_unit(ray.at(1.0), size)?;
        nearest(&self.tiles(), &ray, reach / per_meter as f32)
    }

    pub fn point_at(&self, point: Option<[f64; 3]>) {
        // The picture is drawn again only for another point.
        if self.under.get() != point {
            self.under.set(point);
        }
    }

    // ── The measures ──

    /// Put an end of a measure, and give the measure when it is its second.
    pub fn put(&self, end: [f64; 3]) -> Option<Measure> {
        let Some(first) = self.first.get() else {
            self.first.set(Some(end));
            return None;
        };
        self.first.set(None);
        let measure = Measure {
            key: self.next.replace(self.next.get() + 1),
            ends: [first, end],
        };
        self.measures.push(measure.clone());
        self.changed();
        self.selection.select(self.measures.len() - 1);
        Some(measure)
    }

    pub fn selected(&self) -> Option<Measure> {
        let row = *self.selection.selected_indices().first()?;
        self.measures.with_item(row, Measure::clone)
    }

    pub fn all(&self) -> Vec<Measure> {
        let rows = 0..self.measures.len();
        rows.filter_map(|row| self.measures.with_item(row, Measure::clone))
            .collect()
    }

    pub fn select(&self, key: u32) {
        if let Some(row) = self.all().iter().position(|m| m.key == key) {
            self.selection.select(row);
        }
    }

    /// The measure whose length is written at `at`: of several, the nearest to
    /// the eye, which is drawn over the others.
    pub fn written_at(&self, at: Point, size: Size) -> Option<u32> {
        let camera = self.camera.get();
        let high = TEXT * self.text_scale.get();
        let on = |measure: &&Measure| {
            let Some(center) = camera.project(measure.middle(), size) else {
                return false;
            };
            let text = self.lengths.under(center, 0.0, &measure.length(), high);
            let text = Rect::new(
                text.x,
                center.y - text.height / 2.0,
                text.width,
                text.height,
            );
            text.contains(at)
        };
        let near = |measure: &&Measure| camera.points_per_unit(measure.middle(), size);
        let all = self.all();
        let there = all.iter().filter(on);
        there
            .max_by(|a, b| near(a).partial_cmp(&near(b)).unwrap_or(Ordering::Equal))
            .map(|measure| measure.key)
    }

    /// Remove the selected measure, and select the one that takes its place.
    pub fn remove(&self) -> Option<Measure> {
        let row = *self.selection.selected_indices().first()?;
        let gone = self.measures.remove(row);
        self.changed();
        match self.measures.len() {
            0 => self.selection.clear(),
            left => self.selection.select(row.min(left - 1)),
        }
        Some(gone)
    }

    fn changed(&self) {
        let lengths: Vec<String> = self.all().iter().map(Measure::length).collect();
        self.lengths.want(lengths);
        self.version.set(self.version.get() + 1);
    }

    // ── What the view shows ──

    pub fn whole(&self, size: Size) -> Orbit {
        // To the corners of the ground, which are farther than the top.
        let radius = f64::from(SIDE) * std::f64::consts::FRAC_1_SQRT_2;
        self.camera.get().fit(middle(), radius, size)
    }

    /// The camera before a measure.
    pub fn before(&self, measure: &Measure, size: Size) -> Orbit {
        let radius = (apart(measure.ends) * 0.8).max(1.5);
        self.camera.get().fit(measure.middle(), radius, size)
    }

    /// The measures, for a screen reader and for the keyboard.
    pub fn objects(&self) -> AccessObjects {
        let doc = self.clone();
        AccessObjects::new(move |view| {
            let measures = doc.all();
            if measures.is_empty() {
                return Vec::new();
            }
            let (camera, selected) = (doc.camera.get(), doc.selected());
            let list = AccessObject::new(MEASURES, Role::ListBox, "Measures");
            let objects = measures.iter().map(|measure| {
                let object =
                    AccessObject::new(measure.key.into(), Role::ListBoxOption, measure.name())
                        .value(measure.length())
                        .description(measure.parts())
                        .selected(selected.as_ref() == Some(measure))
                        .within(MEASURES)
                        .action(Action::Click);
                match camera.on_screen(measure.ends, view) {
                    Some(bounds) => object.bounds(bounds),
                    None => object,
                }
            });
            std::iter::once(list).chain(objects).collect()
        })
        .follow(&self.camera)
        .update_on(&self.version)
        .update_on(&self.selection.selection_signal())
    }
}
