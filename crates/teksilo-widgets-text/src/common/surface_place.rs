// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! Noticing that a text surface has moved in the window.
//!
//! A selection handle, the selection toolbar and the input method's area are
//! published in window coordinates, when the caret or the selection moves.
//! The text also moves when neither does: a scroll area around it is scrolled,
//! a `SceneView` above it is panned, its own content is scrolled. No handler
//! of the surface runs then, so it compares its place after each layout pass
//! (`BuildContext::after_layout`) and publishes again when it differs.

use std::cell::Cell;

use teksilo_canvas::Rect;
use teksilo_core::window_space::Place;

/// Everything that decides where a character of a laid-out surface is drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SurfacePlace {
    /// The transforms and clips above the surface.
    pub space: Place,
    /// The text's viewport, in the surface's own space.
    pub viewport: Rect,
    /// The surface's own scroll, horizontal then vertical.
    pub scroll: (f32, f32),
}

/// The place a surface last published its geometry for.
#[derive(Debug, Default)]
pub struct PlaceWatch {
    seen: Cell<Option<SurfacePlace>>,
    /// The place a frame was asked for because the text had not been laid out
    /// at it yet.
    waiting: Cell<Option<SurfacePlace>>,
}

impl PlaceWatch {
    /// Whether the surface has moved since the last call that said so, or
    /// since the first.
    ///
    /// `laid_out` is false while the text waits for paint to lay it out at a
    /// new width: its geometry is still the old width's, so the answer is no,
    /// and `request_frame` is called, once for each place, for the pass that
    /// can answer. Out of sight it need not be: there is nothing to place, and
    /// nothing paints it. `published` says whether the surface has anything in window
    /// coordinates to keep in step; without it a move is noted and needs
    /// nothing.
    pub fn moved(
        &self,
        now: SurfacePlace,
        published: bool,
        laid_out: bool,
        request_frame: impl FnOnce(),
    ) -> bool {
        if self.seen.get() == Some(now) {
            return false;
        }
        let shows = now.viewport.width > 0.0 && now.viewport.height > 0.0 && !now.space.is_hidden();
        if published && !laid_out && shows {
            if self.waiting.replace(Some(now)) != Some(now) {
                request_frame();
            }
            return false;
        }
        self.waiting.set(None);
        self.seen.replace(Some(now)).is_some() && published
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(y: f32) -> SurfacePlace {
        SurfacePlace {
            space: Place::default(),
            viewport: Rect::new(0.0, y, 100.0, 20.0),
            scroll: (0.0, 0.0),
        }
    }

    #[test]
    fn a_move_is_said_once() {
        let watch = PlaceWatch::default();
        let quiet = || panic!("no frame is needed");
        assert!(!watch.moved(at(0.0), true, true, quiet), "the first place");
        assert!(watch.moved(at(5.0), true, true, quiet));
        assert!(!watch.moved(at(5.0), true, true, quiet));
        assert!(!watch.moved(at(9.0), false, true, quiet), "nothing to move");
        assert!(!watch.moved(at(9.0), true, true, quiet));
    }

    #[test]
    fn a_move_waits_for_the_text_to_be_laid_out_and_asks_for_one_frame() {
        let watch = PlaceWatch::default();
        let frames = Cell::new(0);
        let ask = || frames.set(frames.get() + 1);
        watch.moved(at(0.0), true, true, ask);
        assert!(!watch.moved(at(5.0), true, false, ask));
        assert!(!watch.moved(at(5.0), true, false, ask));
        assert_eq!(frames.get(), 1);
        assert!(watch.moved(at(5.0), true, true, ask));
    }

    #[test]
    fn a_move_out_of_sight_waits_for_nothing() {
        let watch = PlaceWatch::default();
        watch.moved(at(0.0), true, true, || {});
        let mut gone = at(0.0);
        gone.viewport.width = 0.0;
        assert!(watch.moved(gone, true, false, || panic!("no frame is needed")));
    }
}
