// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! Where a widget's own coordinates are in the window, for a widget that has
//! to say so outside a handler.

use std::cell::Cell;
use std::rc::Rc;

use teksilo_canvas::{Canvas, Point, Rect, Transform2D};

/// The mapping between the space a widget's bounds are stated in and the
/// window's, kept current by the tree.
///
/// The two are the same until something above the widget carries a transform:
/// inside a `SceneView` a widget is laid out in scene coordinates, and a
/// rectangle it hands to the platform (the caret, for an input method) or to an
/// overlay (a selection handle) has to go through this first.
///
/// Installed with
/// [`BuildContext::window_space`](crate::build_context::BuildContext::window_space),
/// refreshed at the end of every layout pass, and an identity in a tree that
/// never declared a transform. Cloning shares it.
#[derive(Clone, Default)]
pub struct WindowSpace(Rc<Cell<Transform2D>>);

impl std::fmt::Debug for WindowSpace {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("WindowSpace").field(&self.0.get()).finish()
    }
}

impl WindowSpace {
    /// Take the tree's current answer.
    pub(crate) fn update(&self, to_window: Transform2D) {
        self.0.set(to_window);
    }

    /// The transform itself, from the widget's space to the window's.
    pub fn transform(&self) -> Transform2D {
        self.0.get()
    }

    /// A rectangle in the widget's space, in window coordinates (its bounding
    /// box, under a rotation).
    pub fn rect_to_window(&self, rect: Rect) -> Rect {
        let to_window = self.transform();
        if to_window.is_identity() {
            rect
        } else {
            to_window.apply_rect(rect)
        }
    }

    /// A point in the widget's space, in window coordinates.
    pub fn point_to_window(&self, point: Point) -> Point {
        self.transform().apply_point(point)
    }

    /// Run `draw`, which paints in the widget's own space, on a canvas whose
    /// coordinates are the window's: an overlay showing the widget's content
    /// again (the text magnifier).
    pub fn draw_in_window(&self, canvas: &mut Canvas, draw: impl FnOnce(&mut Canvas)) {
        let to_window = self.transform();
        if to_window.is_identity() {
            draw(canvas);
            return;
        }
        canvas.save();
        canvas.apply_transform(to_window);
        draw(canvas);
        canvas.restore();
    }

    /// A window point in the widget's space. Under a singular transform, which
    /// collapses the widget, the point as it is.
    pub fn point_from_window(&self, point: Point) -> Point {
        self.transform()
            .inverse()
            .map_or(point, |inverse| inverse.apply_point(point))
    }
}
