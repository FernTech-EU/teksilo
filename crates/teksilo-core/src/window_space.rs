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
///
/// It also knows what of the window the widget's ancestors leave visible
/// ([`visible_part`](Self::visible_part)).
#[derive(Clone, Default)]
pub struct WindowSpace(Rc<Cell<Place>>);

/// Where a widget is: what [`WindowSpace`] holds, comparable from one pass to
/// the next.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Place {
    to_window: Transform2D,
    /// The part of the window every clipping ancestor lets through; `None`
    /// with no such ancestor.
    clip: Option<Rect>,
}

impl Place {
    /// Whether the widget's ancestors let nothing through, or it is dormant.
    pub fn is_hidden(&self) -> bool {
        self.clip
            .is_some_and(|clip| clip.width <= 0.0 || clip.height <= 0.0)
    }
}

/// What a widget asked to run after a layout pass. See
/// [`BuildContext::after_layout`](crate::build_context::BuildContext::after_layout).
#[derive(Clone)]
pub(crate) struct AfterLayoutHook {
    pub(crate) wants: Rc<dyn Fn() -> bool>,
    pub(crate) run: Rc<dyn Fn(&mut crate::widget::EventContext<'_>)>,
}

impl std::fmt::Debug for WindowSpace {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("WindowSpace").field(&self.0.get()).finish()
    }
}

impl WindowSpace {
    /// Take the tree's current answer.
    pub(crate) fn update(&self, to_window: Transform2D, clip: Option<Rect>) {
        self.0.set(Place { to_window, clip });
    }

    /// The widget went dormant: nothing of it shows.
    pub(crate) fn hide(&self) {
        let to_window = self.transform();
        self.update(to_window, Some(Rect::ZERO));
    }

    /// The mapping and the clip, to compare with an earlier answer.
    pub fn place(&self) -> Place {
        self.0.get()
    }

    /// The part of `window`, a window rectangle, that the widget's ancestors
    /// let through: a scroll area hides what is scrolled out of it. An empty
    /// rectangle when they hide all of it.
    pub fn visible_part(&self, window: Rect) -> Rect {
        match self.0.get().clip {
            Some(clip) => overlap(window, clip),
            None => window,
        }
    }

    /// The transform itself, from the widget's space to the window's.
    pub fn transform(&self) -> Transform2D {
        self.0.get().to_window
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

/// What `a` and `b` share, with no extent when they do not meet.
pub(crate) fn overlap(a: Rect, b: Rect) -> Rect {
    let (x, y) = (a.x.max(b.x), a.y.max(b.y));
    Rect::new(
        x,
        y,
        (a.right().min(b.right()) - x).max(0.0),
        (a.bottom().min(b.bottom()) - y).max(0.0),
    )
}

#[cfg(test)]
mod tests {
    use teksilo_canvas::SizeProposal;

    use super::*;
    use crate::build_context::BuildContext;
    use crate::signal::Signal;
    use crate::widget::{LayoutContext, LayoutResponse, Widget};
    use crate::widget_id::WidgetId;
    use crate::widget_tree::WidgetTree;

    /// Publishes where it is after each pass that moved it, in a signal its
    /// own layout reads.
    #[derive(Debug)]
    struct Publisher {
        published: Signal<f32>,
        runs: Rc<Cell<u32>>,
        /// What the last layout read of `published`.
        laid_out: Rc<Cell<f32>>,
    }

    impl Widget for Publisher {
        fn build(&mut self, ctx: &mut BuildContext) -> Vec<WidgetId> {
            let space = ctx.window_space();
            self.published.bind_to(
                ctx.self_id(),
                ctx.binding_registry(),
                crate::binding::BindingLevel::Relayout,
            );
            let seen = Cell::new(Place::default());
            let wants = {
                let space = space.clone();
                move || seen.replace(space.place()) != space.place()
            };
            let (published, runs) = (self.published.clone(), self.runs.clone());
            ctx.after_layout(wants, move |_| {
                runs.set(runs.get() + 1);
                published.set(space.point_to_window(Point::ZERO).x);
            });
            vec![]
        }

        fn layout_response(&self, p: SizeProposal, _: &LayoutContext) -> LayoutResponse {
            self.laid_out.set(self.published.get());
            p.resolve(10.0, 10.0).into()
        }
    }

    fn publisher(tree: &mut WidgetTree) -> (WidgetId, Rc<Cell<u32>>, Rc<Cell<f32>>) {
        let runs = Rc::new(Cell::new(0));
        let laid_out = Rc::new(Cell::new(0.0));
        let id = tree.add(Publisher {
            published: Signal::new(0.0),
            runs: runs.clone(),
            laid_out: laid_out.clone(),
        });
        (id, runs, laid_out)
    }

    #[test]
    fn what_a_hook_publishes_is_laid_out_in_the_same_pass() {
        let mut tree = WidgetTree::new();
        let (id, runs, laid_out) = publisher(&mut tree);
        let window = SizeProposal::exact(200.0, 100.0);
        tree.layout(window);
        assert_eq!(runs.get(), 0, "it is where it was");
        tree.set_transform(id, Transform2D::translate(30.0, 0.0));
        tree.layout(window);
        assert_eq!(runs.get(), 1);
        assert_eq!(laid_out.get(), 30.0);
        tree.layout(window);
        assert_eq!(runs.get(), 1, "once for a move");
    }

    /// Going dormant is a move, out of sight: said once, like any other.
    #[test]
    fn a_hook_hears_its_widget_go_dormant_and_ends_with_it() {
        let mut tree = WidgetTree::new();
        let (id, runs, _) = publisher(&mut tree);
        let window = SizeProposal::exact(200.0, 100.0);
        tree.layout(window);
        tree.set_dormant(id);
        tree.layout(window);
        tree.layout(window);
        assert_eq!(runs.get(), 1);
        tree.destroy_subtree(id);
        assert!(tree.arena.after_layout.is_empty());
    }

    #[test]
    fn the_visible_part_is_what_every_clip_lets_through() {
        let space = WindowSpace::default();
        let bounds = Rect::new(10.0, 10.0, 50.0, 20.0);
        assert_eq!(space.visible_part(bounds), bounds, "nothing clips");
        space.update(
            Transform2D::IDENTITY,
            Some(Rect::new(0.0, 0.0, 30.0, 100.0)),
        );
        assert_eq!(
            space.visible_part(bounds),
            Rect::new(10.0, 10.0, 20.0, 20.0)
        );
        space.update(
            Transform2D::IDENTITY,
            Some(Rect::new(90.0, 0.0, 30.0, 100.0)),
        );
        assert_eq!(space.visible_part(bounds).width, 0.0);
    }
}
