// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

use accesskit::{Action, Role};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::time::Instant;
use teksilo_canvas::{Canvas, Point, Rect, SizeProposal};
use teksilo_core::accessibility::{SyntheticKind, audit, synthetic_node_id};
use teksilo_core::event::EventResponse;
use teksilo_core::widget_tree::WidgetTree;
use teksilo_core::*;
use teksilo_gpu::{GpuFrame, GpuRenderer, GpuSetup, GpuView, Next, wgpu};
use teksilo_i18n::lit;
use teksilo_tokens::Color;
use teksilo_widgets::Button;
use teksilo_widgets::primitives::anchor_layer::{Anchor, AnchorLayer};
use teksilo_widgets::primitives::{HStack, TextWidget, VStack};

const VP: SizeProposal = SizeProposal {
    width: Some(1600.0),
    height: Some(1000.0),
};
struct Nothing;
impl GpuRenderer for Nothing {
    type Resources = ();
    fn setup(&mut self, _: &GpuSetup<'_>) {}
    fn render(&mut self, _: &mut (), f: &mut GpuFrame<'_>) -> Next {
        f.begin(wgpu::Color::BLACK);
        Next::Idle
    }
}
fn backend() -> Rc<RefCell<dyn teksilo_canvas::TextBackend>> {
    teksilo_text::SharedTypesetter::new_with_default_font().as_text_backend()
}
fn p50(v: &mut [f64]) -> (f64, f64) {
    v.sort_by(f64::total_cmp);
    (v[v.len() / 2], v[v.len() * 99 / 100])
}
fn us(t: Instant) -> f64 {
    t.elapsed().as_secs_f64() * 1e6
}

/// 1: can an application declare the objects of its picture today?
fn a11y(objects: u64, sidebar: usize, role: Option<Role>) {
    let hits = Rc::new(RefCell::new(vec![]));
    let h = hits.clone();
    let moved = Signal::new(0.0f32);
    let m = moved.clone();
    let mut view = GpuView::new(Nothing)
        .label("Plan")
        .focusable(true)
        .on_access_action_request(move |a, id, _, _| {
            h.borrow_mut().push((a, id));
            EventResponse::Handled
        })
        .access_customize(move |b| {
            for i in 0..objects {
                let id = b.push_scene_child(i, SyntheticKind::SceneItem, |c| {
                    c.set_role(Role::Button);
                    c.set_name(format!("Wall {i}, 4 m"));
                    c.add_action(Action::Click);
                });
                b.set_child_bounds_local(
                    id,
                    Rect::new(
                        (i % 40) as f32 * 20.0 + m.get(),
                        (i / 40) as f32 * 20.0,
                        18.0,
                        18.0,
                    ),
                );
            }
        });
    if let Some(r) = role {
        view = view.access_role(r);
    }
    let mut tree = WidgetTree::new().with_text_backend(backend());
    let mut side = VStack::new();
    for i in 0..sidebar {
        side = side.child(
            HStack::new()
                .child(TextWidget::new(lit!(format!("Property {i}"))))
                .child(Button::new(lit!("..."))),
        );
    }
    let view = tree.add(view);
    tree.add(HStack::new().child(side).child(view));
    tree.layout(VP);
    let up = tree.sync_accessibility();
    let named = up
        .nodes
        .iter()
        .filter(|(_, n)| n.label().is_some_and(|l| l.starts_with("Wall")))
        .count();
    let heard = audit::nodes_in_filtered_tree(&up);
    let first = synthetic_node_id(view, 0, SyntheticKind::SceneItem);
    let b = up
        .nodes
        .iter()
        .find(|(id, _)| *id == first)
        .and_then(|(_, n)| n.bounds());
    let ok = tree.dispatch_access_action(
        first,
        Action::Click,
        None,
        &mut teksilo_core::window::NoopWindowOps,
    );
    moved.set(100.0);
    tree.layout(VP);
    let same = tree
        .sync_accessibility()
        .nodes
        .iter()
        .find(|(id, _)| *id == first)
        .and_then(|(_, n)| n.bounds())
        == b;
    tree.request_accessibility_update();
    let b2 = tree
        .sync_accessibility()
        .nodes
        .iter()
        .find(|(id, _)| *id == first)
        .and_then(|(_, n)| n.bounds());
    let mut t = vec![];
    for i in 0..60 {
        moved.set(i as f32);
        tree.request_accessibility_update();
        let s = Instant::now();
        std::hint::black_box(tree.sync_accessibility());
        t.push(us(s));
    }
    let (m50, m99) = p50(&mut t);
    println!(
        "a11y role={role:?} objects={objects} sidebar={sidebar}: emitted={named} heard={} first bounds={b:?} action handled={ok:?} routed={:?} stale without request={same} after request x0={:?} | re-walk p50={m50:.0} p99={m99:.0} us",
        heard.contains(&first),
        hits.borrow().first().map(|h| h.1 == first),
        b2.map(|b| b.x0)
    );
}

/// 2: labels an application draws in a widget over the view, one camera frame each.
struct Labels {
    n: usize,
    cam: Signal<f32>,
}
impl std::fmt::Debug for Labels {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Labels")
    }
}
impl Widget for Labels {
    fn build(&mut self, ctx: &mut BuildContext) -> Vec<WidgetId> {
        self.cam.bind_to(
            ctx.self_id(),
            ctx.binding_registry(),
            BindingLevel::RepaintOnly,
        );
        vec![]
    }
    fn layout_response(&self, p: SizeProposal, _: &LayoutContext) -> LayoutResponse {
        p.resolve(100.0, 100.0).into()
    }
    fn paint(&self, b: Rect, canvas: &mut Canvas, ctx: &PaintContext) {
        let style = &ctx.theme.typography.body;
        for i in 0..self.n {
            let at = Rect::new(
                b.x + (i % 50) as f32 * 30.0 + self.cam.get(),
                b.y + (i / 50) as f32 * 9.0,
                200.0,
                20.0,
            );
            canvas.draw_text(&format!("Room {i}"), at, style, Color::BLACK);
        }
    }
}
fn labels(n: usize) {
    let cam = Signal::new(0.0f32);
    let mut tree = WidgetTree::new().with_text_backend(backend());
    tree.add(Labels {
        n,
        cam: cam.clone(),
    });
    tree.layout(VP);
    let s = Instant::now();
    let g = tree.render().glyphs.len();
    let first = us(s);
    let mut t = vec![];
    for i in 0..120 {
        cam.set(i as f32 * 0.37 + 0.1);
        let s = Instant::now();
        tree.layout(VP);
        std::hint::black_box(tree.render().glyphs.len());
        t.push(us(s));
    }
    let (a, b) = p50(&mut t);
    println!(
        "labels n={n}: glyph quads={g} first={first:.0} us, camera frame p50={a:.0} p99={b:.0} us"
    );
}

/// 3: anchored items that come, go and change order, written by the app over today's AnchorLayer.
struct Keyed {
    keys: Signal<Vec<u32>>,
    ids: HashMap<u32, WidgetId>,
    built: Rc<Cell<u32>>,
    layer: Option<WidgetId>,
}
impl std::fmt::Debug for Keyed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Keyed")
    }
}
impl Widget for Keyed {
    fn build(&mut self, ctx: &mut BuildContext) -> Vec<WidgetId> {
        self.keys
            .bind_to(ctx.self_id(), ctx.binding_registry(), BindingLevel::Rebuild);
        let keys = self.keys.get();
        let mut layer = AnchorLayer::new();
        for k in &keys {
            let built = self.built.clone();
            let id = *self.ids.entry(*k).or_insert_with(|| {
                built.set(built.get() + 1);
                ctx.add(Button::new(lit!(format!("Node {k}"))))
            });
            let x = *k as f32 * 100.0;
            layer = layer.item(id, move |_| Anchor::At(Point::new(x + 60.0, 50.0)));
        }
        self.ids.retain(|k, _| keys.contains(k));
        let id = ctx.add(layer);
        self.layer = Some(id);
        vec![id]
    }
    fn layout_response(&self, p: SizeProposal, _: &LayoutContext) -> LayoutResponse {
        p.resolve(100.0, 100.0).into()
    }
    fn place_children(
        &self,
        b: Rect,
        _: SizeProposal,
        c: &mut [WidgetPlacement],
        _: &LayoutContext,
    ) {
        for c in c {
            c.origin = b.origin();
            c.size = b.size();
        }
    }
    fn children(&self) -> Vec<WidgetId> {
        self.layer.into_iter().collect()
    }
    fn preserves_children_on_rebuild(&self) -> bool {
        true
    }
}
fn keyed() {
    let keys = Signal::new(vec![1, 2, 3]);
    let built = Rc::new(Cell::new(0));
    let mut tree = WidgetTree::new().with_text_backend(backend());
    let root = tree.add(Keyed {
        keys: keys.clone(),
        ids: HashMap::new(),
        built: built.clone(),
        layer: None,
    });
    tree.layout(VP);
    tree.render();
    let stops = tree.tab_stops_within(root);
    tree.focus(stops[1]); // node 2
    keys.set(vec![3, 4, 2]); // 1 leaves, 4 comes, order changes
    tree.layout(VP);
    tree.render();
    let after = tree.tab_stops_within(root);
    println!(
        "keyed anchors: built={} stops before={stops:?} after={after:?} focus kept={}",
        built.get(),
        tree.focused() == Some(stops[1])
    );
}

fn main() {
    for role in [None, Some(Role::Group)] {
        a11y(3, 0, role);
    }
    for (o, s) in [(100, 300), (1000, 300), (5000, 300)] {
        a11y(o, s, Some(Role::Group));
    }
    for n in [100, 1000, 5000] {
        labels(n);
    }
    keyed();
}
