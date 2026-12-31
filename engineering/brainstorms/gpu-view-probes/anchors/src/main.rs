// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

use std::time::Instant;
use teksilo_canvas::{Point, Rect, Size, SizeProposal, Transform2D};
use teksilo_core::binding::BindingLevel;
use teksilo_core::build_context::BuildContext;
use teksilo_core::signal::Signal;
use teksilo_core::widget::{LayoutContext, LayoutResponse, Widget, WidgetPlacement};
use teksilo_core::widget_tree::WidgetTree;
use teksilo_core::WidgetId;
use teksilo_i18n::lit;
use teksilo_widgets::primitives::{HStack, VStack, TextWidget};
use teksilo_widgets::{Button, ComboBox, Panel};

const VP: SizeProposal = SizeProposal { width: Some(1600.0), height: Some(1000.0) };

/// N real widgets at projected points. `by_transform`: moved by a node transform, else by layout.
#[derive(Debug)]
struct Anchors { n: usize, angle: Signal<f32>, by_transform: bool, ids: Vec<WidgetId> }

fn project(i: usize, n: usize, angle: f32) -> Point {
    // a helix seen by a perspective camera orbiting it
    let t = i as f32 / n as f32 * 40.0;
    let (x, y, z) = (t.cos() * 2.0, i as f32 / n as f32 * 3.0 - 1.5, t.sin() * 2.0);
    let (s, c) = angle.sin_cos();
    let (xr, zr) = (x * c - z * s, x * s + z * c + 6.0);
    Point::new(550.0 + xr / zr * 900.0, 450.0 + y / zr * 900.0)
}

impl Widget for Anchors {
    fn build(&mut self, ctx: &mut BuildContext) -> Vec<WidgetId> {
        let id = ctx.self_id();
        self.ids.clear();
        for i in 0..self.n {
            let card = Panel::new().child(HStack::new().spacing(4.0)
                .child(TextWidget::new(lit!(format!("P{i} 12.5 mm"))))
                .child(Button::new(lit!("Edit"))));
            let c = ctx.add(card);
            if self.by_transform {
                let n = self.n;
                ctx.set_transform(c, self.angle.map(move |a| { let p = project(i, n, *a); Transform2D::translate(p.x, p.y) }));
            }
            self.ids.push(c);
        }
        if !self.by_transform {
            self.angle.bind_to(id, ctx.binding_registry(), BindingLevel::Relayout);
        }
        self.ids.clone()
    }
    fn layout_response(&self, p: SizeProposal, _c: &LayoutContext) -> LayoutResponse {
        LayoutResponse::flexible(p.resolve(100.0, 100.0), 1.0)
    }
    fn place_children(&self, b: Rect, _p: SizeProposal, ch: &mut [WidgetPlacement], ctx: &LayoutContext) {
        for (i, c) in ch.iter_mut().enumerate() {
            let s = ctx.child_size(c.id, SizeProposal { width: None, height: None }).unwrap_or(Size::new(0.0, 0.0));
            let p = if self.by_transform { Point::new(0.0, 0.0) } else { project(i, self.n, self.angle.get()) };
            c.origin = Point::new(b.x + p.x, b.y + p.y);
            c.size = s;
        }
    }
    fn children(&self) -> Vec<WidgetId> { self.ids.clone() }
    fn clips_children(&self) -> bool { true }
}

fn backend() -> std::rc::Rc<std::cell::RefCell<dyn teksilo_canvas::TextBackend>> { teksilo_text::SharedTypesetter::new_with_default_font().as_text_backend() }

fn bench(n: usize, sidebar: usize, by_transform: bool) {
    let angle = Signal::new(0.0f32);
    let mut tree = WidgetTree::new().with_text_backend(backend());
    let mut side = VStack::new().spacing(2.0);
    for i in 0..sidebar {
        side = side.child(HStack::new().spacing(4.0)
            .child(TextWidget::new(lit!(format!("Property {i}")))).child(Button::new(lit!("..."))));
    }
    tree.add(HStack::new().child(side).child(Anchors { n, angle: angle.clone(), by_transform, ids: vec![] }));
    tree.layout(VP); tree.render(); 
    let (mut l, mut r) = (vec![], vec![]);
    for f in 0..300 {
        angle.set(f as f32 * 0.02 + 0.01);
        let t = Instant::now(); tree.layout(VP); l.push(t.elapsed().as_secs_f64() * 1e6);
        let t = Instant::now(); let fr = tree.render(); r.push(t.elapsed().as_secs_f64() * 1e6);
        std::hint::black_box(fr.draw_order.len());
    }
    l.sort_by(f64::total_cmp); r.sort_by(f64::total_cmp);
    println!("anchors={n:4} sidebar_rows={sidebar:4} via={:9} layout p50={:7.0} p99={:7.0} | render-walk p50={:7.0} p99={:7.0} us",
        if by_transform { "transform" } else { "layout" }, l[150], l[297], r[150], r[297]);
}

fn overlay_in_scene(pan: f32) {
    use teksilo_scene::{Scene, SceneView};
    let mut scene = Scene::new();
    let sel = Signal::new(Some("One".to_string()));
    scene.add_widget(ComboBox::new(["One", "Two", "Three"], sel), Rect::new(100.0, 100.0, 200.0, 32.0));
    let mut tree = WidgetTree::new().with_text_backend(backend());
    let root = tree.add(SceneView::new(scene).initial_pan(pan, 0.0));
    tree.layout(VP); tree.render();
    let stops = tree.tab_stops_within(root);
    let combo = *stops.last().unwrap();
    let on_screen = tree.local_to_window(combo, Point::new(0.0, 0.0));
    tree.tap_with(teksilo_tokens::PointerKind::Mouse, tree.local_to_window(combo, Point::new(100.0, 16.0)));
    tree.layout(VP);
    for o in tree.active_overlays() {
        println!("scene pan={pan}: combo drawn at ({:.0},{:.0}); its list opened at {:?}", on_screen.x, on_screen.y, tree.overlay_content_bounds(o));
    }
    if tree.active_overlays().is_empty() { println!("pan={pan}: no overlay; combo at {on_screen:?} stops={}", stops.len()); }
}

fn main() {
    overlay_in_scene(0.0);
    overlay_in_scene(400.0); if std::env::args().count() < 2 { return; }
    overlay_in_scene(-60.0);
}
