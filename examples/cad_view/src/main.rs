// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! `GpuView` demo: a part drawn with wgpu, edited with widgets.
//!
//! Run with `cargo run -p cad-view`.
//!
//! - The part, a flange, is drawn into a [`GpuView`] by the application's own
//!   renderer (`render.rs`), with the camera, the lines, the lit mesh and the
//!   grid of `teksilo::gpu::kit`: 4 samples, a reversed depth, the theme's
//!   colors.
//! - Drag to orbit, drag with the middle or the right button to pan, turn the
//!   wheel or pinch to zoom at the pointer. A mouse drag does not stop at the
//!   edge of the screen, and Escape ends it. With the view focused: arrows
//!   orbit, `+` and `-` zoom, `F` fits the part.
//! - Enter goes into the part: the arrows then travel from one feature to the
//!   next, Enter selects the one they are on and Escape comes back to the
//!   camera. The features are [`AccessObjects`], so a screen reader reads them.
//! - Click a face to select what it belongs to. The dimensions of the
//!   selection stand on the part as real fields, held there by an
//!   [`AnchorLayer`]: click one, type, press Enter, and the part follows.
//! - A right click opens a menu. The panel in the corner does all of it
//!   without a pointer.
//!
//! The renderer runs when the camera, the part, the selection or the theme
//! changes and at no other time: leave the window alone with the caret
//! blinking in a field and the part is not drawn again
//! (`TEKSILO_IDLE_TRACE=1` shows the wakes).

mod part;
mod render;

use std::cell::RefCell;
use std::rc::Rc;

use teksilo::core::accesskit::{self, Live, Role};
use teksilo::core::event::{EventResponse, WidgetEvent};
use teksilo::core::widget_builder::ContextMenuTrigger;
use teksilo::gpu::kit::{Flight, Orbit, OrbitInput, Palette};
use teksilo::gpu::{GpuDepth, GpuStatus, GpuView, GpuViewHandle};
use teksilo::prelude::*;
use teksilo::tokens::Alignment;
use teksilo::widgets::{
    Anchor, AnchorItem, AnchorLayer, AnchorOutside, Button, Center, Checkbox, Divider, Expand,
    FixedSize, MaxSize, MenuItem, MenuList, Padding, Panel, RadioButton, RadioGroup, SpinBox,
    TextWidget, VStack, Wrap, ZStack,
};

use part::{Dimension, Feature, Mesh, Part};
use render::{PartRenderer, styled};

/// What the window shows and edits. `Clone` shares it.
#[derive(Clone)]
pub struct Document {
    dimensions: [Signal<f64>; Dimension::ALL.len()],
    camera: Signal<Orbit>,
    /// An index into [`Feature::ALL`], as a radio group holds it.
    selected: Signal<usize>,
    hovered: Signal<Option<Feature>>,
    show_edges: Signal<bool>,
    show_grid: Signal<bool>,
    mesh: Rc<RefCell<Option<(Part, Mesh)>>>,
}

/// The key of the list the features are in.
const FEATURES: u64 = u64::MAX;

impl Document {
    fn new() -> Self {
        Self {
            dimensions: Dimension::ALL.map(|d| Signal::new(d.initial())),
            camera: Signal::new(isometric()),
            selected: Signal::new(0),
            hovered: Signal::new(None),
            show_edges: Signal::new(true),
            show_grid: Signal::new(true),
            mesh: Rc::default(),
        }
    }

    fn part(&self) -> Part {
        Part(self.dimensions.each_ref().map(|d| d.get() as f32))
    }

    fn selected(&self) -> Feature {
        Feature::ALL[self.selected.get()]
    }

    /// The mesh of the part as it is now, made again when a dimension changed.
    fn with_mesh<R>(&self, f: impl FnOnce(&Mesh) -> R) -> R {
        let part = self.part();
        let mut cached = self.mesh.borrow_mut();
        if cached.as_ref().is_none_or(|(of, _)| *of != part) {
            *cached = Some((part, Mesh::new(&part)));
        }
        f(&cached.as_ref().expect("just made").1)
    }

    fn feature_at(&self, at: Point, size: Size) -> Option<Feature> {
        self.pick(at, size).map(|(feature, _)| feature)
    }

    fn pick(&self, at: Point, size: Size) -> Option<(Feature, [f64; 3])> {
        let ray = self.camera.get().ray(at, size);
        self.with_mesh(|mesh| mesh.pick(&ray))
    }

    /// The features, for a screen reader and the keyboard. The key of one is its
    /// index in [`Feature::ALL`].
    fn objects(&self) -> AccessObjects {
        let doc = self.clone();
        let mut objects = AccessObjects::new(move |view| {
            let size = Size::new(view.width, view.height);
            let features = Feature::ALL.map(|f| doc.object(f, size).within(FEATURES));
            // Orca says "not selected" only of what is in a list of choices.
            let list = AccessObject::new(FEATURES, Role::ListBox, "Features");
            std::iter::once(list).chain(features).collect()
        })
        .follow(&self.camera)
        .update_on(&self.selected);
        for value in &self.dimensions {
            objects = objects.update_on(value);
        }
        let doc = self.clone();
        // They offer nothing but a click.
        objects.on_action(move |key, _click, _| doc.selected.set(key as usize))
    }

    fn object(&self, feature: Feature, size: Size) -> AccessObject {
        let part = self.part();
        let value: Vec<String> = Dimension::ALL
            .into_iter()
            .filter(|d| d.feature() == feature)
            .map(|d| format!("{} {:.1} mm", d.name(), part.get(d)))
            .collect();
        let object = AccessObject::new(feature as u64, Role::ListBoxOption, feature.name())
            .value(value.join(", "))
            .selected(self.selected() == feature)
            .action(accesskit::Action::Click);
        match self.on_screen(feature, size) {
            Some(bounds) => object.bounds(bounds),
            None => object,
        }
    }

    /// The box around what the view shows of `feature`.
    fn on_screen(&self, feature: Feature, size: Size) -> Option<Rect> {
        let camera = self.camera.get();
        self.with_mesh(|mesh| {
            let mut corners = mesh.vertices.iter();
            let of_it = corners.by_ref().filter(|v| v.feature == feature as u32);
            camera.on_screen(of_it.map(|v| v.position.as_dvec3()), size)
        })
    }

    fn hover(&self, feature: Option<Feature>) {
        if self.hovered.get() != feature {
            self.hovered.set(feature);
        }
    }
}

fn isometric() -> Orbit {
    Orbit::new([0.0; 3], 500.0).range(40.0..=4000.0)
}

/// Turns the camera to a named view.
#[derive(Clone)]
struct Views {
    document: Document,
    view: GpuViewHandle,
    flight: Flight,
}

impl Views {
    /// Look from `yaw` and `pitch`, or from where the camera is, at the whole
    /// part.
    fn fit(&self, from: Option<(f64, f64)>) {
        let mut to = self.document.camera.get();
        if let Some((yaw, pitch)) = from {
            (to.yaw, to.pitch) = (yaw, pitch);
        }
        let (center, radius) = self.document.part().bounds();
        // Room for the dimensions around the part.
        let radius = f64::from(radius) * 1.25;
        self.flight
            .to(to.fit(center.as_dvec3(), radius, self.view.size()));
    }

    fn named(&self, name: &str) {
        use std::f64::consts::FRAC_PI_2;
        match name {
            "Front" => self.fit(Some((-FRAC_PI_2, 0.0))),
            "Top" => self.fit(Some((-FRAC_PI_2, FRAC_PI_2))),
            "Isometric" => {
                let iso = isometric();
                self.fit(Some((iso.yaw, iso.pitch)));
            }
            _ => self.fit(None),
        }
    }
}

const VIEWS: [&str; 4] = ["Fit", "Front", "Top", "Isometric"];

/// The picture, and what the pointer and the keyboard do on it.
fn part_view(
    view: GpuView,
    handle: &GpuViewHandle,
    document: &Document,
    views: &Views,
    objects: &AccessObjects,
) -> impl Widget {
    let (doc, entered) = (document.clone(), document.clone());
    let input = OrbitInput::new(&document.camera, handle)
        .zoom_to(move |at, size| doc.pick(at, size).map(|(_, point)| point))
        .objects(objects, move || Some(entered.selected.get() as u64));

    let (doc, tap_view) = (document.clone(), handle.clone());
    let select = move |tap: &TapEvent, _: &mut EventContext| {
        if let Some(feature) = doc.feature_at(tap.position, tap_view.size()) {
            doc.selected.set(feature as usize);
        }
    };

    let (doc, hover_view) = (document.clone(), handle.clone());
    let hover = move |event: &WidgetEvent, _: &mut EventContext| {
        if let WidgetEvent::PointerMove {
            position, pointer, ..
        } = event
            && pointer.kind.hovers()
            // A drag is not about what it passes over.
            && pointer.buttons.is_empty()
        {
            doc.hover(doc.feature_at(*position, hover_view.size()));
        }
        EventResponse::Ignored
    };
    let doc = document.clone();
    let leave = move |over: bool, _: &mut EventContext| {
        if !over {
            doc.hover(None);
        }
    };

    let (input_keys, key_views) = (input.clone(), views.clone());
    let keys = move |event: &WidgetEvent, ctx: &mut EventContext| match event {
        WidgetEvent::KeyDown {
            key: Key::F,
            modifiers: Modifiers::NONE,
            ..
        } => {
            key_views.named("Fit");
            EventResponse::Handled
        }
        _ => input_keys.key(event, ctx),
    };

    let (doc, menu_view, menu_views) = (document.clone(), handle.clone(), views.clone());
    let features = objects.clone();
    let menu = move |at: Point, ctx: &mut EventContext| {
        let feature = if ctx.context_menu_trigger() == Some(ContextMenuTrigger::Pointer) {
            // A menu is opened at a point of the window.
            ctx.to_local(at)
                .and_then(|at| doc.feature_at(at, menu_view.size()))
                .map(|feature| feature as usize)
        } else {
            features.current().get().map(|key| key as usize)
        };
        if let Some(feature) = feature {
            doc.selected.set(feature);
        }
        let mut menu = MenuList::new();
        for name in VIEWS {
            let views = menu_views.clone();
            menu = menu.item(MenuItem::new(lit!(name)).on_activate_fn(move |_| views.named(name)));
        }
        Some(Box::new(
            menu.separator()
                .item(MenuItem::new(lit!("Edges")).checked(doc.show_edges.clone()))
                .item(MenuItem::new(lit!("Grid")).checked(doc.show_grid.clone())),
        ) as Box<dyn Widget>)
    };

    input
        .attach(view)
        .access_description(lit!(
            "Arrows turn the part. Enter goes into it, where arrows move from feature to \
             feature, Enter or Space selects and Escape comes back."
        ))
        .on_tap(select)
        .on_pointer_event(hover)
        .on_hover(leave)
        .on_key(keys)
        .context_menu(menu)
}

/// The dimensions of the selected feature, each a field on its line.
fn dimension_fields(document: &Document) -> AnchorLayer {
    let mut layer = AnchorLayer::new()
        .track(&document.camera)
        .track(&document.selected);
    for value in &document.dimensions {
        layer = layer.track(value);
    }
    for dimension in Dimension::ALL {
        let (min, max) = dimension.range();
        let field = SpinBox::new(document.dimensions[dimension as usize].clone(), min, max)
            .decimals(1)
            .suffix(" mm")
            .show_buttons(false)
            .width(86.0)
            .label(lit!(dimension.name()));
        let doc = document.clone();
        layer = layer.item(
            AnchorItem::new(field, move |size| {
                if doc.selected() != dimension.feature() {
                    return Anchor::Hidden;
                }
                let anchor = doc.part().anchor(dimension);
                match doc.camera.get().project(anchor.as_dvec3(), size) {
                    Some(at) => Anchor::At(at),
                    None => Anchor::Hidden,
                }
            })
            .outside(AnchorOutside::Hide),
        );
    }
    layer
}

/// The panel in the corner.
fn panel(document: &Document, views: &Views, dark: &Signal<bool>) -> impl Widget {
    let features = Feature::ALL
        .map(|f| RadioButton::new(f as usize, document.selected.clone()).label(lit!(f.name())));
    let buttons = VIEWS.map(|name| {
        let views = views.clone();
        Button::new(lit!(name)).on_activate_fn(move |_| views.named(name))
    });
    Panel::new().child(
        FixedSize::new().width(210.0).child(
            VStack::new()
                .spacing(10.0)
                .child(TextWidget::new(lit!("Flange")).style(TextStyleRole::BodyBold))
                .child(RadioGroup::new().label(lit!("Selection")).radios(features))
                .child(Divider::horizontal())
                .child(Wrap::new().spacing(6.0).line_spacing(6.0).children(buttons))
                .child(Divider::horizontal())
                .child(Checkbox::new(document.show_edges.clone()).label(lit!("Edges")))
                .child(Checkbox::new(document.show_grid.clone()).label(lit!("Grid")))
                .child(
                    Checkbox::new(dark.clone())
                        .label(lit!("Dark theme"))
                        .on_change(|dark, ctx| {
                            ctx.set_theme(if dark { intui::dark() } else { intui::light() })
                        }),
                ),
        ),
    )
}

/// What takes the part's place when it cannot be drawn.
fn failure(view: &GpuViewHandle) -> impl Widget {
    let reason = view.status().map(|status| match status {
        GpuStatus::Failed(reason) => format!("The part is not drawn: {reason}."),
        _ => String::new(),
    });
    let redraw = view.redraw();
    let content = VStack::new()
        .spacing(10.0)
        .child(TextWidget::new(lit!("")).text(reason))
        .child(Button::new(lit!("Draw it again")).on_activate_fn(move |_| redraw.request()))
        .access_live(Live::Polite);
    // Over the panel in a small window. What is beside the message lets the
    // pointer through to what is under it.
    let message = Panel::new().child(MaxSize::width(380.0).child(content));
    Center::new().child(message).event_pass_through(true)
}

/// The window's content.
struct CadWindow {
    document: Document,
    /// The view, for the tests.
    #[cfg(test)]
    view: Rc<std::cell::OnceCell<GpuViewHandle>>,
    root: Option<WidgetId>,
}

impl CadWindow {
    fn new(document: Document) -> Self {
        Self {
            document,
            #[cfg(test)]
            view: Default::default(),
            root: None,
        }
    }
}

impl std::fmt::Debug for CadWindow {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("CadWindow")
    }
}

impl Widget for CadWindow {
    fn build(&mut self, ctx: &mut BuildContext) -> Vec<WidgetId> {
        let document = self.document.clone();
        let palette = Palette::signal(ctx).map(styled);
        let objects = document.objects();
        let current = objects.current();
        let renderer = PartRenderer {
            document: document.clone(),
            palette: palette.clone(),
            current: current.clone(),
        };
        let mut view = GpuView::new(renderer)
            .label(lit!("Flange, 3D view"))
            .depth(GpuDepth::Depth32Float)
            .samples(4)
            .redraw_on(&palette)
            .redraw_on(&document.camera)
            .redraw_on(&document.selected)
            .redraw_on(&document.hovered)
            .redraw_on(&current)
            .redraw_on(&document.show_edges)
            .redraw_on(&document.show_grid);
        for dimension in &document.dimensions {
            view = view.redraw_on(dimension);
        }
        let handle = view.handle();
        let views = Views {
            document: document.clone(),
            view: handle.clone(),
            flight: Flight::new(&document.camera, ctx),
        };
        let dark = ctx.signal(true);

        #[cfg(test)]
        let _ = self.view.set(handle.clone());

        let failure = Expand::new().child(failure(&handle));
        let failure = ctx.add(failure.event_pass_through(true));
        let layers = ZStack::new()
            .alignment(Alignment::TOP_TRAILING)
            .child(part_view(view, &handle, &document, &views, &objects))
            .child(dimension_fields(&document))
            .child(Padding::uniform(16.0).child(panel(&document, &views, &dark)))
            .child(failure);
        let failed = handle.status().map(|s| matches!(s, GpuStatus::Failed(_)));
        ctx.visible_when(failure, failed);
        // A stack is as large as its content. `Expand` gives it the window.
        let root = ctx.add(Expand::new().child(layers));
        self.root = Some(root);
        vec![root]
    }

    fn layout_response(&self, proposal: SizeProposal, ctx: &LayoutContext) -> LayoutResponse {
        self.root
            .and_then(|id| ctx.child_size(id, proposal))
            .unwrap_or_else(|| proposal.resolve(0.0, 0.0))
            .into()
    }

    fn children(&self) -> Vec<WidgetId> {
        self.root.into_iter().collect()
    }
}

fn main() {
    TeksiloAppBuilder::new()
        .install_automation_bridge_in_debug()
        .install_inspector_in_debug()
        .theme(intui::dark())
        .initial_window(
            WindowConfig::new()
                .title("Teksilo CAD view")
                .size(1100, 720)
                .root(|tree, _state| tree.add(CadWindow::new(Document::new()))),
        )
        .run();
}

#[cfg(test)]
mod tests {
    use glam::DVec3;
    use teksilo::core::event::{PointerButton, ScrollDelta};

    use super::*;
    use teksilo::core::WidgetTree;
    use teksilo::core::accessibility::audit::logical_bounds;

    fn window() -> (WidgetTree, Document) {
        let document = Document::new();
        let mut tree = WidgetTree::new();
        tree.add(CadWindow::new(document.clone()));
        tree.layout(SizeProposal::exact(1100.0, 720.0));
        // The view's size is known once it is drawn.
        tree.render();
        (tree, document)
    }

    fn on_screen(document: &Document, point: DVec3) -> Point {
        let camera = document.camera.get();
        let at = camera.project(point, Size::new(1100.0, 720.0));
        at.expect("in front of the camera")
    }

    /// In a window as narrow as the panel allows, the message that the part is
    /// not drawn is over the panel, and its button works; beside it, the panel
    /// works too.
    #[test]
    fn the_failure_is_read_in_a_narrow_window() {
        let window = CadWindow::new(Document::new());
        let view = window.view.clone();
        let mut tree = WidgetTree::new();
        tree.add(window);
        let size = SizeProposal::exact(300.0, 480.0);
        tree.layout(size);
        let failed = GpuStatus::Failed("the driver stopped".into());
        view.get().expect("built").status().set(failed);
        tree.layout(size);
        tree.render();
        for name in ["Draw it again", "Grid"] {
            let update = tree.sync_accessibility();
            let (id, _) = update
                .nodes
                .iter()
                .find(|(_, node)| node.label() == Some(name))
                .expect(name);
            let bounds = logical_bounds(&update)[id];
            assert!(
                bounds.x >= 0.0 && bounds.right() <= 300.0,
                "{name}: {bounds:?}"
            );
            tree.pointer_down_button(bounds.center(), PointerButton::Primary);
            tree.pointer_up_button(bounds.center(), PointerButton::Primary);
            assert_eq!(
                tree.sync_accessibility().focus,
                *id,
                "{name} is under something"
            );
        }
    }

    /// A point of the plate's top that nothing hides.
    const ON_THE_PLATE: DVec3 = DVec3::new(60.0, 0.0, 14.0);

    #[test]
    fn a_wheel_zooms_at_the_pointer() {
        let (mut tree, document) = window();
        let at = on_screen(&document, ON_THE_PLATE);
        tree.dispatch_event(WidgetEvent::pointer_move(at));
        let before = document.camera.get();
        tree.dispatch_event(WidgetEvent::scroll(
            ScrollDelta::Lines { x: 0.0, y: 3.0 },
            Modifiers::NONE,
        ));
        assert!(document.camera.get() != before, "it zoomed");
        let after = on_screen(&document, ON_THE_PLATE);
        assert!(
            (after.x - at.x).abs() < 0.5 && (after.y - at.y).abs() < 0.5,
            "{at:?} went to {after:?}"
        );
    }

    /// Over a hole, its far wall is what the pointer shows, not the plate's
    /// middle behind it.
    #[test]
    fn zooming_on_and_on_never_enters_the_part() {
        let (mut tree, document) = window();
        let start = document.camera.get();
        let size = Size::new(1100.0, 720.0);
        let mut hole = Vec::new();
        for y in (0..720).step_by(8) {
            for x in (0..1100).step_by(8) {
                let at = Point::new(x as f32, y as f32);
                if document.feature_at(at, size) == Some(Feature::Holes) {
                    hole.push(at);
                }
            }
        }
        assert!(hole.len() > 4, "the holes show");
        let plate = on_screen(&document, ON_THE_PLATE);
        for at in hole.into_iter().chain([plate]) {
            document.camera.set(start);
            tree.render();
            tree.dispatch_event(WidgetEvent::pointer_move(at));
            for notch in 0..20 {
                let (_, seen) = document.pick(at, size).expect("the part is there");
                let eye = DVec3::from(document.camera.get().eye());
                assert!(
                    eye.distance(seen.into()) > 5.0,
                    "{at:?} after {notch}: in the part"
                );
                tree.dispatch_event(WidgetEvent::scroll(
                    ScrollDelta::Lines { x: 0.0, y: -3.0 },
                    Modifiers::NONE,
                ));
            }
            assert!(document.camera.get().distance < start.distance / 2.0);
        }
    }

    #[test]
    fn a_feature_is_lit_only_while_the_pointer_is_on_the_picture() {
        let (mut tree, document) = window();
        tree.dispatch_event(WidgetEvent::pointer_move(on_screen(
            &document,
            ON_THE_PLATE,
        )));
        assert_eq!(document.hovered.get(), Some(Feature::Plate));
        // The panel, over the picture.
        tree.dispatch_event(WidgetEvent::pointer_move(Point::new(960.0, 40.0)));
        assert_eq!(document.hovered.get(), None);
    }

    #[test]
    fn the_right_button_pans_and_its_click_opens_the_menu() {
        let (mut tree, document) = window();
        let at = on_screen(&document, ON_THE_PLATE);
        let before = document.camera.get();
        let right = PointerButton::Secondary;
        tree.pointer_down_button(at, right);
        for x in [20.0, 40.0] {
            tree.pointer_move(Point::new(at.x + x, at.y));
        }
        tree.pointer_up_button(Point::new(at.x + 40.0, at.y), right);
        let after = document.camera.get();
        assert!(after.target != before.target, "it panned");
        assert_eq!((after.yaw, after.pitch), (before.yaw, before.pitch));
        assert!(tree.active_overlays().is_empty());

        document.selected.set(Feature::Bore as usize);
        let at = on_screen(&document, ON_THE_PLATE);
        tree.pointer_down_button(at, right);
        tree.pointer_up_button(at, right);
        assert_eq!(tree.active_overlays().len(), 1);
        assert_eq!(document.selected(), Feature::Plate);
    }

    #[test]
    fn the_keyboard_goes_into_the_part_and_comes_back() {
        let (mut tree, document) = window();
        tree.sync_accessibility();
        tree.press_key(Key::Tab, Modifiers::NONE);
        let press = |tree: &mut WidgetTree, key| {
            tree.press_key(key, Modifiers::NONE);
            tree.layout(SizeProposal::exact(1100.0, 720.0));
            read(tree)
        };
        assert_eq!(read(&mut tree), None, "the camera's");
        let camera = document.camera.get();
        press(&mut tree, Key::ArrowLeft);
        assert!(document.camera.get() != camera);

        let camera = document.camera.get();
        let plate = press(&mut tree, Key::Enter);
        assert_eq!(plate.as_deref(), Some("Plate"));
        let mut met = vec!["Plate".to_string()];
        for _ in 0..3 {
            met.extend(press(&mut tree, Key::PageDown));
        }
        assert_eq!(met, ["Plate", "Boss", "Bore", "Holes"]);
        press(&mut tree, Key::ArrowUp);
        assert!(document.camera.get() == camera, "the arrows travel");
        press(&mut tree, Key::End);
        press(&mut tree, Key::Enter);
        assert_eq!(document.selected(), Feature::Holes);
        assert_eq!(press(&mut tree, Key::Escape), None);
        press(&mut tree, Key::ArrowLeft);
        assert!(document.camera.get() != camera, "and turn it again");

        // Leaving by Tab leaves the part too.
        press(&mut tree, Key::Enter);
        assert_eq!(press(&mut tree, Key::Tab), None);
    }

    /// The name of the feature a screen reader is on in the view.
    fn read(tree: &mut WidgetTree) -> Option<String> {
        let update = tree.sync_accessibility();
        let node = |id| &update.nodes.iter().find(|(n, _)| *n == id).unwrap().1;
        let on = node(update.focus).active_descendant()?;
        Some(node(on).label().unwrap().to_string())
    }

    #[test]
    fn every_feature_is_read_with_its_dimensions_and_its_place() {
        let (mut tree, document) = window();
        let update = tree.sync_accessibility();
        let bounds = teksilo::core::accessibility::audit::logical_bounds(&update);
        for (feature, value) in [
            (
                Feature::Plate,
                "Length 160.0 mm, Width 120.0 mm, Thickness 14.0 mm",
            ),
            (Feature::Holes, "Hole diameter 12.0 mm"),
        ] {
            let (id, node) = update
                .nodes
                .iter()
                .find(|(_, n)| n.role() == Role::ListBoxOption && n.label() == Some(feature.name()))
                .expect("listed");
            assert_eq!(node.value(), Some(value));
            assert_eq!(node.is_selected(), Some(feature == document.selected()));
            assert!(bounds[id].contains(on_screen(&document, DVec3::new(0.0, 0.0, 14.0))));
        }
    }
}
