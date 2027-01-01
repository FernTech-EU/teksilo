// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

//! The names of the nodes, each once, on one sheet that the shader samples.
//! They are in the picture, and not in widgets over it, so that a nearer node
//! hides them.
//!
//! The sheet has a limited number of cells and the map has no limit: the
//! renderer asks for the names it shows, and one that is no longer shown gives
//! its cell up when another one needs it.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use teksilo::gpu::GpuCanvas;
use teksilo::prelude::*;
use teksilo::tokens::TextStyle;

// `map.wgsl` has the same numbers.
const COLUMNS: u32 = 4;
const ROWS: u32 = 64;
pub const CELLS: usize = (COLUMNS * ROWS) as usize;
const CELL: Size = Size {
    width: 256.0,
    height: 36.0,
};
/// How large the text is on the sheet, twice what it is at most in the picture.
pub const TEXT: f32 = 26.0;
/// The widest text: what is longer ends in an ellipsis.
const WIDEST: f32 = 232.0;

/// Where a name is on the sheet.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Place {
    pub cell: u32,
    /// Of the text, measured when it is drawn.
    pub width: f32,
}

/// `Clone` shares them.
#[derive(Clone)]
pub struct Names {
    places: Rc<RefCell<HashMap<String, Place>>>,
    /// Goes up when a name takes a cell.
    version: Signal<u64>,
    /// How many times the sheet was drawn: a name has its width from then on.
    pub drawn: Signal<u64>,
}

impl Names {
    pub fn new() -> Self {
        Self {
            places: Rc::default(),
            version: Signal::new(0),
            drawn: Signal::new(0),
        }
    }

    /// Have these names on the sheet, the first [`CELLS`] of them.
    pub fn want<'a>(&self, names: impl Iterator<Item = &'a str>) {
        let mut wanted = HashSet::new();
        for name in names {
            wanted.insert(name);
            if wanted.len() == CELLS {
                break;
            }
        }
        let mut places = self.places.borrow_mut();
        let missing: Vec<&str> = wanted
            .iter()
            .filter(|name| !places.contains_key(**name))
            .copied()
            .collect();
        if missing.is_empty() {
            return;
        }
        if places.len() + missing.len() > CELLS {
            places.retain(|name, _| wanted.contains(name.as_str()));
        }
        let taken: HashSet<u32> = places.values().map(|place| place.cell).collect();
        let free = (0..CELLS as u32).filter(|cell| !taken.contains(cell));
        for (name, cell) in missing.into_iter().zip(free) {
            places.insert(name.into(), Place { cell, width: 0.0 });
        }
        drop(places);
        self.version.set(self.version.get() + 1);
    }

    /// Where `name` is, if it is there.
    pub fn place(&self, name: &str) -> Option<Place> {
        self.places.borrow().get(name).copied()
    }

    pub fn sheet(&self) -> GpuCanvas {
        let names = self.clone();
        GpuCanvas::new(
            CELL.width * COLUMNS as f32,
            CELL.height * ROWS as f32,
            move |canvas, ctx| {
                let Some(backend) = canvas.text_backend().cloned() else {
                    return;
                };
                // Not held while `drawn` says so.
                let mut places = names.places.borrow_mut();
                let style = TextStyle {
                    size: TEXT,
                    ..ctx.theme.typography.body.clone()
                };
                for (name, place) in places.iter_mut() {
                    let text = backend
                        .borrow_mut()
                        .layout_single_line(name, &style, Some(WIDEST));
                    place.width = text.width;
                    let (column, row) = (place.cell % COLUMNS, place.cell / COLUMNS);
                    let at = Point::new(
                        column as f32 * CELL.width + (CELL.width - text.width) / 2.0,
                        row as f32 * CELL.height + (CELL.height - text.height) / 2.0,
                    );
                    // White: the shader gives the color.
                    canvas.draw_text_layout(&text, at, Color::WHITE);
                }
                drop(places);
                names.drawn.set(names.drawn.get() + 1);
            },
        )
        .redraw_on(&self.version)
        .mipmaps(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_gives_its_cell_up_only_when_another_needs_it() {
        let names = Names::new();
        names.want(["Water", "Needs"].into_iter());
        let water = names.place("Water").unwrap();
        names.want(["Energy", "Water"].into_iter());
        assert_eq!(names.version.get(), 2);
        names.want(["Needs"].into_iter());
        assert_eq!(names.version.get(), 2, "it was still there");

        let many: Vec<String> = (0..CELLS + 40).map(|n| n.to_string()).collect();
        let all = many.iter().map(String::as_str);
        names.want(std::iter::once("Water").chain(all));
        assert_eq!(names.place("Water"), Some(water), "it did not move");
        assert_eq!(names.place("Energy"), None);
        let cells: HashSet<u32> = names.places.borrow().values().map(|p| p.cell).collect();
        assert_eq!(cells.len(), CELLS, "each has its own");
    }
}
