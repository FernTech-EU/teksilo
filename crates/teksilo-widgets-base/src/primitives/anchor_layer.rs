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
//! use teksilo_widgets::primitives::anchor_layer::{
//!     Anchor, AnchorItem, AnchorLayer, AnchorOutside, AnchorPlacement,
//! };
//!
//! // The horizontal scroll of a map 4000 dp wide.
//! let scroll = Signal::new(0.0_f32);
//! let camera = scroll.clone();
//!
//! let _map = ZStack::new()
//!     .child(RectWidget::new().background(SurfaceRole::Sunken)) // the picture
//!     .child(
//!         AnchorLayer::new().track(&scroll).item(
//!             AnchorItem::new(TextWidget::new(lit!("Harbour")), move |view: Size| {
//!                 let x = 1200.0 - camera.get();
//!                 if x < -4000.0 { Anchor::Hidden } else { Anchor::At(Point::new(x, view.height * 0.5)) }
//!             })
//!             .placement(AnchorPlacement::Above { gap: 6.0 })
//!             .outside(AnchorOutside::Hide),
//!         ),
//!     );
//! ```
//!
//! # A set that changes
//!
//! [`items`](AnchorLayer::items) holds one item per key of a signal: the ships
//! in view, the nodes of a graph. Change the list and widgets come and go with
//! their keys, while those that stay keep their state and the focus.
//!
//! ```rust
//! # extern crate teksilo_widgets_base as teksilo_widgets;
//! # use std::{cell::RefCell, collections::HashMap, rc::Rc};
//! # use teksilo_canvas::Point;
//! # use teksilo_core::signal::Signal;
//! # use teksilo_i18n::lit;
//! # use teksilo_widgets::primitives::TextWidget;
//! use teksilo_widgets::primitives::anchor_layer::{Anchor, AnchorItem, AnchorLayer};
//!
//! # struct Ship { name: String, at: Point }
//! // `moved` is bumped each time ships have moved.
//! fn ships(shown: &Signal<Vec<u32>>, fleet: Rc<RefCell<HashMap<u32, Ship>>>, moved: &Signal<u64>) -> AnchorLayer {
//!     AnchorLayer::new().track(moved).items(shown, move |&key| {
//!         let name = fleet.borrow()[&key].name.clone();
//!         let fleet = fleet.clone();
//!         AnchorItem::new(TextWidget::new(lit!(name)), move |_| {
//!             fleet.borrow().get(&key).map_or(Anchor::Hidden, |ship| Anchor::At(ship.at))
//!         })
//!     })
//! }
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
//! underneath. Items are stacked in the order they were added, the last one on
//! top, which is also their Tab order and the order they are read in. In
//! [`items`](AnchorLayer::items) the order of the keys counts: put a key last to
//! bring its item to the front. Do it when the user picks an item or the camera
//! has settled, not at each step, or the Tab order moves under them.
//!
//! # Accessibility
//!
//! The layer adds no node of its own: screen readers find the shown items, in
//! order, where the layer is.

use std::cell::Cell;
use std::collections::{HashMap, HashSet};
use std::hash::Hash;

use teksilo_canvas::{Point, Rect, Size, SizeProposal};
use teksilo_core::binding::{BindingLevel, BindingRegistry};
use teksilo_core::build_context::BuildContext;
use teksilo_core::signal::Signal;
use teksilo_core::widget::{LayoutContext, LayoutResponse, PendingChild, Widget, WidgetPlacement};
use teksilo_core::widget_builder::HandlerSet;
use teksilo_core::widget_id::WidgetId;

/// Where an item's point is now: the answer of the function given to
/// [`AnchorItem::new`].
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

/// A widget and the function that says where its point is, for an
/// [`AnchorLayer`].
pub struct AnchorItem {
    id: Option<WidgetId>,
    pending: Option<PendingChild>,
    project: Box<dyn Fn(Size) -> Anchor>,
    placement: AnchorPlacement,
    outside: AnchorOutside,
    /// The last point `project` answered, for an item held while its point is
    /// hidden.
    last_point: Cell<Option<Point>>,
}

impl AnchorItem {
    /// `widget`, held at the point `project` answers for the layer's current
    /// size.
    ///
    /// The widget takes its natural size, and is never offered more than the
    /// layer's width. `project` runs in every layout of the layer: keep it to
    /// arithmetic, and write to no signal from it. Do not also hide the widget
    /// with `visible_when`: the layer decides which items are shown, so answer
    /// [`Anchor::Hidden`].
    pub fn new(
        widget: impl teksilo_core::IntoTeksiChild,
        project: impl Fn(Size) -> Anchor + 'static,
    ) -> Self {
        Self {
            id: None,
            pending: Some(teksilo_core::IntoTeksiChild::into_pending(widget)),
            project: Box::new(project),
            placement: AnchorPlacement::default(),
            outside: AnchorOutside::default(),
            last_point: Cell::new(None),
        }
    }

    /// Which side of its point the widget stands on. Default:
    /// [`AnchorPlacement::Center`].
    pub fn placement(mut self, placement: AnchorPlacement) -> Self {
        self.placement = placement;
        self
    }

    /// What happens to the widget outside the layer. Default:
    /// [`AnchorOutside::Clamp`].
    pub fn outside(mut self, outside: AnchorOutside) -> Self {
        self.outside = outside;
        self
    }

    fn mount(&mut self, ctx: &mut BuildContext) {
        match self.pending.take() {
            Some(PendingChild::Id(id)) => self.id = Some(id),
            Some(PendingChild::Deferred(widget)) => self.id = Some(ctx.add_boxed(widget)),
            None => {}
        }
    }
}

impl std::fmt::Debug for AnchorItem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AnchorItem")
            .field("id", &self.id)
            .field("placement", &self.placement)
            .field("outside", &self.outside)
            .finish_non_exhaustive()
    }
}

/// The items one call added, and what brings them up to date in a build.
struct Group {
    items: Vec<AnchorItem>,
    update: Update,
}

type Update = Box<dyn FnMut(&mut Vec<AnchorItem>, &mut BuildContext)>;

/// Holds widgets at points the application computes, over another widget.
///
/// See the [module documentation](self) for an example and the rules.
#[derive(Default)]
pub struct AnchorLayer {
    groups: Vec<Group>,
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

    /// Add one item, there for as long as the layer.
    pub fn item(mut self, item: AnchorItem) -> Self {
        self.groups.push(Group {
            items: vec![item],
            update: Box::new(|items, ctx| items.iter_mut().for_each(|item| item.mount(ctx))),
        });
        self
    }

    /// Add one item per key of `keys`, in that order, and follow its changes.
    ///
    /// `make` runs once for a new key. A key that stays keeps its widget, with
    /// its state and the focus, wherever it moves in the list; a key that goes
    /// takes its widget with it, even one that has the focus. While a pointer is
    /// pressed on an item, the changes wait for its release. `make` is not run
    /// again when the content behind a key changes: let the widget read it from
    /// signals, or put a version in the key to have another widget.
    ///
    /// Each key is there once. A second one is reported in a debug build and
    /// left out.
    pub fn items<K: Clone + Eq + Hash + 'static>(
        mut self,
        keys: &Signal<Vec<K>>,
        make: impl Fn(&K) -> AnchorItem + 'static,
    ) -> Self {
        let keys = keys.clone();
        // The key of each item, in the same order.
        let mut current: Vec<K> = Vec::new();
        self.groups.push(Group {
            items: Vec::new(),
            update: Box::new(move |items, ctx| {
                keys.bind_to(ctx.self_id(), ctx.binding_registry(), BindingLevel::Rebuild);
                let mut kept: HashMap<K, AnchorItem> =
                    current.drain(..).zip(items.drain(..)).collect();
                let mut seen = HashSet::new();
                for key in keys.get() {
                    if !seen.insert(key.clone()) {
                        debug_assert!(false, "AnchorLayer::items: a key is there twice");
                        continue;
                    }
                    let mut item = kept.remove(&key).unwrap_or_else(|| make(&key));
                    item.mount(ctx);
                    items.push(item);
                    current.push(key);
                }
            }),
        });
        self
    }

    fn all_items(&self) -> impl Iterator<Item = &AnchorItem> {
        self.groups.iter().flat_map(|group| &group.items)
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
            .field("items", &self.all_items().count())
            .field("tracked", &self.tracks.len())
            .finish()
    }
}

impl Widget for AnchorLayer {
    fn build(&mut self, ctx: &mut BuildContext) -> Vec<WidgetId> {
        for track in &self.tracks {
            track(ctx.self_id(), ctx.binding_registry());
        }
        for group in &mut self.groups {
            (group.update)(&mut group.items, ctx);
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

        // Both lists are in the order of `children`.
        let mut items = self.all_items();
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
        self.all_items().filter_map(|item| item.id).collect()
    }

    fn clips_children(&self) -> bool {
        true
    }

    fn culls_children(&self) -> bool {
        true
    }

    /// An item is handed over once and cannot be built again: a rebuild, which
    /// a change of keys asks for, keeps those that stay, with their state.
    fn preserves_children_on_rebuild(&self) -> bool {
        true
    }
}

#[cfg(test)]
mod tests;
