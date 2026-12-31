// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! [`AnchorLayer`]: real widgets held at points the application computes.
//!
//! Put it over a widget that draws a picture of its own, as the next child of
//! the same [`ZStack`](crate::primitives::ZStack): a
//! [`LiveImage`](crate::primitives::LiveImage), a chart, a map, a 3D view.
//! Each item is an ordinary widget with a function that says where its point is
//! now. The items are focusable, take text, open menus and reach screen
//! readers like any other widget, and they follow the picture.
//!
//! ```rust
//! # extern crate teksilo_widgets_base as teksilo_widgets;
//! # use teksilo_canvas::{Point, Size};
//! # use teksilo_core::signal::Signal;
//! # use teksilo_i18n::lit;
//! # use teksilo_tokens::SurfaceRole;
//! # use teksilo_widgets::primitives::{RectWidget, TextWidget, ZStack};
//! use teksilo_widgets::primitives::anchor_layer::{Anchor, AnchorLayer, AnchorOutside, AnchorPlacement};
//!
//! // The horizontal scroll of a map 4000 dp wide.
//! let scroll = Signal::new(0.0_f32);
//! let camera = scroll.clone();
//!
//! let _map = ZStack::new()
//!     .child(RectWidget::new().background(SurfaceRole::Sunken)) // the picture
//!     .child(
//!         AnchorLayer::new()
//!             .track(&scroll)
//!             .item(TextWidget::new(lit!("Harbour")), move |view: Size| {
//!                 let x = 1200.0 - camera.get();
//!                 if x < -4000.0 { Anchor::Hidden } else { Anchor::At(Point::new(x, view.height * 0.5)) }
//!             })
//!             .placement(AnchorPlacement::Above { gap: 6.0 })
//!             .outside(AnchorOutside::Hide),
//!     );
//! ```
//!
//! # When to use something else
//!
//! * A panel that stays in a corner is a second child of the `ZStack` with an
//!   alignment. It needs no layer.
//! * Notes, cards and nodes that live *in* a plane the user pans and zooms are
//!   items of a `SceneView`, which scales them too.
//! * Something shown for a moment beside a widget is a popover or a tooltip.
//! * Past a few hundred visible items, draw the labels and keep real widgets
//!   for those that need focus, text or a menu. Every visible item is laid out
//!   again each time a tracked signal changes.
//!
//! # Points
//!
//! A point is in the layer's own coordinates: `(0, 0)` is its top left corner
//! and the function receives its size. `x` runs to the right in every language,
//! as in the picture below; only [`AnchorPlacement::Leading`] and
//! [`AnchorPlacement::Trailing`] change side in a right-to-left layout. A point
//! that is not finite counts as [`Anchor::Hidden`].
//!
//! The functions run during layout. Name each signal they read with
//! [`track`](AnchorLayer::track): a change moves the items and never rebuilds
//! them, so their state, their focus and their text survive.
//!
//! # Items that are not shown
//!
//! An item whose point is [`Anchor::Hidden`], or that has left a layer it was
//! told to [`Hide`](AnchorOutside::Hide) outside of, is parked: not painted,
//! not clickable, out of the Tab order and unknown to screen readers. It keeps
//! its state and comes back with its point.
//!
//! An item the user is working in is never parked, because that would take away
//! the text being typed. While an item holds the keyboard focus, a pressed
//! pointer or a drag, or a menu or popover opened on it holds the focus, it is
//! held inside the layer instead, or at the last place its point was known when
//! the point is hidden.
//!
//! # Size, presses and stacking
//!
//! The layer fills what it is given and clips its items to it. It asks for
//! nothing on an axis left open, so in a `ZStack` the picture decides the size;
//! give it one with [`FixedSize`](crate::primitives::FixedSize) where it stands
//! alone. A press or a wheel turn that is not on an item goes to what is
//! underneath. Items are stacked in the order they were added, which is also
//! their Tab order.
//!
//! # Accessibility
//!
//! The layer adds no node of its own: screen readers find the shown items, in
//! order, where the layer is.

use std::cell::Cell;

use teksilo_canvas::{Point, Rect, Size, SizeProposal};
use teksilo_core::binding::{BindingLevel, BindingRegistry};
use teksilo_core::build_context::BuildContext;
use teksilo_core::signal::Signal;
use teksilo_core::widget::{LayoutContext, LayoutResponse, PendingChild, Widget, WidgetPlacement};
use teksilo_core::widget_builder::HandlerSet;
use teksilo_core::widget_id::WidgetId;

/// Where an item's point is now: the answer of the function given to
/// [`AnchorLayer::item`].
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum Anchor {
    /// At this point, in the layer's own coordinates. It may lie outside the
    /// layer; [`AnchorOutside`] says what happens then.
    At(Point),
    /// Nowhere: behind the camera, on another page, filtered out. The item is
    /// parked until a point comes back.
    Hidden,
}

/// Which side of its point an item stands on. `gap` is the distance between the
/// two, in logical pixels.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
#[non_exhaustive]
pub enum AnchorPlacement {
    /// Centred on the point.
    #[default]
    Center,
    /// Above the point, centred horizontally.
    Above { gap: f32 },
    /// Below the point, centred horizontally.
    Below { gap: f32 },
    /// On the leading side, centred vertically: left of the point, or right of
    /// it in a right-to-left layout.
    Leading { gap: f32 },
    /// On the trailing side, centred vertically: right of the point, or left of
    /// it in a right-to-left layout.
    Trailing { gap: f32 },
}

impl AnchorPlacement {
    /// Top left corner of an item of `size` whose point is `at`.
    fn origin(self, at: Point, size: Size, rtl: bool) -> Point {
        let centred_x = at.x - size.width * 0.5;
        let centred_y = at.y - size.height * 0.5;
        let left = |gap: f32| Point::new(at.x - gap - size.width, centred_y);
        let right = |gap: f32| Point::new(at.x + gap, centred_y);
        match self {
            Self::Center => Point::new(centred_x, centred_y),
            Self::Above { gap } => Point::new(centred_x, at.y - gap - size.height),
            Self::Below { gap } => Point::new(centred_x, at.y + gap),
            Self::Leading { gap } if rtl => right(gap),
            Self::Leading { gap } => left(gap),
            Self::Trailing { gap } if rtl => left(gap),
            Self::Trailing { gap } => right(gap),
        }
    }
}

/// What happens to an item whose place is outside the layer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum AnchorOutside {
    /// Moved back inside, so it waits at the edge nearest its point. An item
    /// larger than the layer shows its top and its leading edge.
    #[default]
    Clamp,
    /// Left where it is: the edge of the layer cuts it, and it is parked once
    /// nothing of it shows.
    Hide,
}

/// The binding of one tracked signal, its type erased.
type Track = Box<dyn Fn(WidgetId, &BindingRegistry)>;

struct Item {
    id: Option<WidgetId>,
    pending: Option<PendingChild>,
    project: Box<dyn Fn(Size) -> Anchor>,
    placement: AnchorPlacement,
    outside: AnchorOutside,
    /// The last point `project` answered, for an item held while its point is
    /// hidden.
    last_point: Cell<Option<Point>>,
}

/// Holds widgets at points the application computes, over another widget.
///
/// See the [module documentation](self) for an example and the rules.
#[derive(Default)]
pub struct AnchorLayer {
    items: Vec<Item>,
    tracks: Vec<Track>,
}

impl AnchorLayer {
    /// A layer with no item.
    pub fn new() -> Self {
        Self::default()
    }

    /// Place the items again whenever `signal` changes: a camera, a scroll
    /// offset, the axis range of a chart. Call it once per signal the items'
    /// functions read.
    pub fn track<T: Clone + 'static>(mut self, signal: &Signal<T>) -> Self {
        let signal = signal.clone();
        self.tracks.push(Box::new(move |id, registry| {
            signal.bind_to(id, registry, BindingLevel::Relayout);
        }));
        self
    }

    /// Add `widget`, held at the point `project` answers for the layer's
    /// current size. [`placement`](Self::placement) and
    /// [`outside`](Self::outside), called next, say how it stands there.
    ///
    /// The item takes its natural size, and is never offered more than the
    /// layer's width. `project` runs in every layout of the layer: keep it to
    /// arithmetic, and write to no signal from it. Do not also hide the item
    /// with `visible_when`: the layer decides which items are shown, so answer
    /// [`Anchor::Hidden`].
    pub fn item(
        mut self,
        widget: impl teksilo_core::IntoTeksiChild,
        project: impl Fn(Size) -> Anchor + 'static,
    ) -> Self {
        self.items.push(Item {
            id: None,
            pending: Some(teksilo_core::IntoTeksiChild::into_pending(widget)),
            project: Box::new(project),
            placement: AnchorPlacement::default(),
            outside: AnchorOutside::default(),
            last_point: Cell::new(None),
        });
        self
    }

    /// Which side of its point the item just added stands on. Default:
    /// [`AnchorPlacement::Center`].
    pub fn placement(mut self, placement: AnchorPlacement) -> Self {
        if let Some(item) = self.last_item("placement") {
            item.placement = placement;
        }
        self
    }

    /// What happens to the item just added outside the layer. Default:
    /// [`AnchorOutside::Clamp`].
    pub fn outside(mut self, outside: AnchorOutside) -> Self {
        if let Some(item) = self.last_item("outside") {
            item.outside = outside;
        }
        self
    }

    fn last_item(&mut self, setter: &str) -> Option<&mut Item> {
        debug_assert!(
            !self.items.is_empty(),
            "AnchorLayer::{setter} applies to the item added just before it: call item(..) first"
        );
        self.items.last_mut()
    }
}

/// The natural size of an item, awake or parked, wrapped to the layer's width.
fn measure(ctx: &LayoutContext, id: WidgetId, layer: Size) -> Size {
    // `child_size` answers `None` for a parked child, and is memoized for the
    // others.
    let ask = |proposal| {
        ctx.child_size(id, proposal)
            .or_else(|| ctx.measure_intrinsic(id, proposal))
            .unwrap_or(Size::ZERO)
    };
    let natural = ask(SizeProposal::unspecified());
    if natural.width > layer.width {
        ask(SizeProposal::with_width(layer.width))
    } else {
        natural
    }
}

/// `origin` moved so that an item of `size` lies inside a layer of `layer`. One
/// that does not fit shows its top and its leading edge.
fn clamp(origin: Point, size: Size, layer: Size, rtl: bool) -> Point {
    let room = layer.width - size.width;
    let x = if room >= 0.0 {
        origin.x.clamp(0.0, room)
    } else if rtl {
        room
    } else {
        0.0
    };
    Point::new(
        x,
        origin.y.clamp(0.0, (layer.height - size.height).max(0.0)),
    )
}

fn shows(origin: Point, size: Size, layer: Size) -> bool {
    origin.x < layer.width
        && origin.y < layer.height
        && origin.x + size.width > 0.0
        && origin.y + size.height > 0.0
}

impl std::fmt::Debug for AnchorLayer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AnchorLayer")
            .field("items", &self.items.len())
            .field("tracked", &self.tracks.len())
            .finish()
    }
}

impl Widget for AnchorLayer {
    fn build(&mut self, ctx: &mut BuildContext) -> Vec<WidgetId> {
        for track in &self.tracks {
            track(ctx.self_id(), ctx.binding_registry());
        }
        for item in &mut self.items {
            match item.pending.take() {
                Some(PendingChild::Id(id)) => item.id = Some(id),
                Some(PendingChild::Deferred(widget)) => item.id = Some(ctx.add_boxed(widget)),
                None => {}
            }
        }
        ctx.apply_self_handlers(HandlerSet::new().event_pass_through(true));
        self.children()
    }

    fn layout_response(&self, proposal: SizeProposal, _ctx: &LayoutContext) -> LayoutResponse {
        // Nothing on an open axis, as `RectWidget`: a `ZStack` takes its size
        // from its children's unspecified answers, and that size is the
        // picture's to decide, not a label's.
        proposal.resolve(0.0, 0.0).into()
    }

    fn place_children(
        &self,
        bounds: Rect,
        _proposal: SizeProposal,
        children: &mut [WidgetPlacement],
        ctx: &LayoutContext,
    ) {
        let layer = bounds.size();
        let rtl = ctx.is_rtl();
        // The widgets the user is working in, and their ancestors: almost
        // always none, or one short path.
        let mut held = Vec::new();
        ctx.for_each_interaction_ancestor(|id| held.push(id));

        // Both lists are in the order the items were added.
        let mut items = self.items.iter();
        for child in children.iter_mut() {
            let Some(item) = items.by_ref().find(|item| item.id == Some(child.id)) else {
                break;
            };
            let point = match (item.project)(layer) {
                Anchor::At(point) if point.x.is_finite() && point.y.is_finite() => Some(point),
                _ => None,
            };
            if point.is_some() {
                item.last_point.set(point);
            }
            let is_held = held.contains(&child.id);
            if point.is_none() && !is_held {
                child.origin = bounds.origin();
                child.size = Size::ZERO;
                child.dormant = true;
                continue;
            }
            // Focused before it ever had a point: the middle is as good a place
            // as any.
            let at = point
                .or(item.last_point.get())
                .unwrap_or(Point::new(layer.width * 0.5, layer.height * 0.5));
            let size = measure(ctx, child.id, layer);
            let free = item.placement.origin(at, size, rtl);
            let shown = shows(free, size, layer);
            // An item cut by the edge is left there even while it is held:
            // moving it under the press that just took hold of it would lose
            // the click.
            let stays =
                item.outside == AnchorOutside::Hide && point.is_some() && (shown || !is_held);
            let origin = if stays {
                free
            } else {
                clamp(free, size, layer, rtl)
            };
            child.origin = Point::new(bounds.x + origin.x, bounds.y + origin.y);
            child.size = size;
            child.dormant = stays && !shown;
        }
    }

    fn children(&self) -> Vec<WidgetId> {
        self.items.iter().filter_map(|item| item.id).collect()
    }

    fn clips_children(&self) -> bool {
        true
    }

    fn culls_children(&self) -> bool {
        true
    }

    /// The items were handed over once and cannot be built again: a rebuild
    /// keeps them, with their state.
    fn preserves_children_on_rebuild(&self) -> bool {
        true
    }
}

#[cfg(test)]
mod tests;
