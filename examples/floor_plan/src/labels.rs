// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

//! The sheet of the names and lengths the drawing samples: one cell each. They
//! are in the drawing, and not in a widget over it, because they are printed
//! with it.

use teksilo::gpu::GpuCanvas;
use teksilo::prelude::*;
use teksilo::tokens::TextStyle;

use crate::plan::{Plan, ROOMS, metres};

pub const COLUMNS: usize = 8;
const ROWS: usize = 20;
pub const CELLS: usize = COLUMNS * ROWS;
const CELL: Size = Size {
    width: 256.0,
    height: 52.0,
};
/// How large the text is on the sheet. On the screen it is a third of it at the
/// most, and on paper at 300 dots per inch the whole of it.
const TEXT: f32 = 40.0;

/// The label in a cell: where it is, and how wide its text is, of the units the
/// shader reads. 0 is no label.
pub fn label(cell: usize, text: &str) -> u32 {
    // Wide enough for any digit: the sheet is measured later, when it is drawn.
    let width = (text.chars().count() as f32 * TEXT * 0.62).min(CELL.width);
    (cell as u32 + 1) | (width as u32) << 16
}

/// The label of a length, where it has one.
pub fn length_label(plan: &Plan, length: u32) -> u32 {
    let at = plan.lengths().iter().position(|&l| l == length);
    at.map_or(0, |at| label(ROOMS.len() + at, &metres(length)))
}

pub fn sheet(plan: &Plan) -> GpuCanvas {
    let shown = plan.clone();
    GpuCanvas::new(
        CELL.width * COLUMNS as f32,
        CELL.height * ROWS as f32,
        move |canvas, ctx| {
            let style = TextStyle {
                size: TEXT,
                ..ctx.theme.typography.body.clone()
            };
            let names = ROOMS.iter().map(|room| room.name.to_string());
            let lengths: Vec<String> = shown.lengths().iter().map(|&l| metres(l)).collect();
            for (cell, text) in names.chain(lengths).enumerate() {
                let Some(backend) = canvas.text_backend().cloned() else {
                    return;
                };
                let text = backend.borrow_mut().layout_single_line(&text, &style, None);
                let (column, row) = ((cell % COLUMNS) as f32, (cell / COLUMNS) as f32);
                let at = Point::new(
                    column * CELL.width + (CELL.width - text.width) / 2.0,
                    row * CELL.height + (CELL.height - text.height) / 2.0,
                );
                // White: the shader gives the color, which is not the same on
                // paper.
                canvas.draw_text_layout(&text, at, Color::WHITE);
            }
        },
    )
    .redraw_on(plan.labels())
    .mipmaps(true)
}
