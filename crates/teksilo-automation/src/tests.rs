// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! Toolkit unit tests, all driven through [`execute`]. Every test that
//! snapshots the tree validates the produced `TreeUpdate` with the real
//! `accesskit_consumer`, exactly as teksilo-core's own AT tests do.

use std::time::Duration;

use teksilo_canvas::SizeProposal;
use teksilo_core::WidgetTree;
use teksilo_core::accesskit;
use teksilo_core::binding::BindingLevel;
use teksilo_core::build_context::BuildContext;
use teksilo_core::event::{EventResponse, Key, ScrollDelta, WidgetEvent};
use teksilo_core::gesture::TapEvent;
use teksilo_core::signal::Signal;
use teksilo_core::widget::{LayoutContext, LayoutResponse, Widget, WidgetPlacement};
use teksilo_core::widget_builder::{HandlerSet, WidgetBuilder};
use teksilo_core::widget_id::WidgetId;

use crate::dto::*;
use crate::executor::execute;
use crate::recording_ops::RecordingWindowOps;

// ---------------------------------------------------------------------------
// A configurable probe widget — the unit-test fixture. The toolkit depends
// only on teksilo-core, so it can't reach `teksilo-widgets`; this minimal
// widget exercises every path: role/label/value round-trip, reactive
// (AccessibilityOnly) bindings, AT actions (Click / SetValue), live
// regions, typed text, taps, and an optional window-opening action.
// ---------------------------------------------------------------------------

/// Held modifiers as `ctrl+shift`, or `none`. One formatter, so a press and a
/// scroll cannot describe the same modifiers two different ways.
fn mods_tag(modifiers: &teksilo_core::event::Modifiers) -> String {
    let mut out = String::new();
    for (on, tag) in [
        (modifiers.ctrl(), "ctrl"),
        (modifiers.shift(), "shift"),
        (modifiers.alt(), "alt"),
        (modifiers.super_key(), "meta"),
    ] {
        if on {
            if !out.is_empty() {
                out.push('+');
            }
            out.push_str(tag);
        }
    }
    if out.is_empty() {
        out.push_str("none");
    }
    out
}

struct Probe {
    role: accesskit::Role,
    label: Signal<String>,
    value: Option<Signal<String>>,
    live: Option<accesskit::Live>,
    focusable: bool,
    accept_set_value: bool,
    opens_window: bool,
    /// Open a window from `on_long_press` rather than from a click/tap. The
    /// fixture for "a clock jump recognizes a gesture whose handler reaches the
    /// multi-window API".
    opens_window_on_long_press: bool,
    tristate_mixed: bool,
    /// Attach a `.context_menu(..)` factory that mounts a `Role::Menu` child
    /// labelled "context-menu" — the fixture for right-click / ShowContextMenu.
    has_context_menu: bool,
    /// When true, also advertise + explicitly handle `Action::ShowContextMenu`
    /// (bumping `clicks`) so a test can prove the widget's own handler wins over
    /// the factory fallback.
    handles_show_context_menu: bool,
    clicks: Signal<u64>,
    taps: Signal<u64>,
    typed: Signal<String>,
    /// Each received KeyDown, tagged `named:<Display>` or `char:<c>` so a test
    /// can tell `Key::S` (a named variant) from `Key::Character('s')`.
    received: Signal<Vec<String>>,
    /// Every key press *and release*, in order: `down:<Display>:<mods>:<text>`
    /// (`-` for no text) and `up:<Display>:<mods>`. A press without its release
    /// is a key held down, which only a log of both halves can show.
    keys: Signal<Vec<String>>,
    /// Each received `Scroll`, as `<dx>,<dy>,<mods>` — so a test can prove the
    /// modifiers a caller asked for actually reached the widget, and not just
    /// the delta.
    scrolls: Signal<Vec<String>>,
    /// The modifiers on each `PointerDown`, same formatting as `scrolls`, for
    /// the same reason: a Ctrl-click is its own gesture and a probe that cannot
    /// prove the Ctrl arrived is asserting against a plain click.
    presses: Signal<Vec<String>>,
}

impl std::fmt::Debug for Probe {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Probe").field("role", &self.role).finish()
    }
}

/// The window an `opens_window()` probe asks for, whichever route reached it.
fn probe_child_window() -> teksilo_core::window::WindowConfig {
    teksilo_core::window::WindowConfig::new()
        .title("probe child")
        .id("probe-child")
        .size(200, 100)
}

impl Probe {
    fn new(role: accesskit::Role, label: &str) -> Self {
        Self {
            role,
            label: Signal::new(label.to_string()),
            value: None,
            live: None,
            focusable: true,
            accept_set_value: false,
            opens_window: false,
            opens_window_on_long_press: false,
            tristate_mixed: false,
            has_context_menu: false,
            handles_show_context_menu: false,
            clicks: Signal::new(0),
            taps: Signal::new(0),
            typed: Signal::new(String::new()),
            received: Signal::new(Vec::new()),
            keys: Signal::new(Vec::new()),
            scrolls: Signal::new(Vec::new()),
            presses: Signal::new(Vec::new()),
        }
    }
    fn value(mut self, v: Signal<String>) -> Self {
        self.value = Some(v);
        self.accept_set_value = true;
        self
    }
    fn live(mut self, l: accesskit::Live) -> Self {
        self.live = Some(l);
        self
    }
    fn opens_window(mut self) -> Self {
        self.opens_window = true;
        self
    }
    /// Open a window when a long press is *recognized* — which happens on a
    /// clock tick, not on an incoming event.
    fn opens_window_on_long_press(mut self) -> Self {
        self.opens_window_on_long_press = true;
        self
    }
    /// Emit `Toggled::Mixed` (tristate / indeterminate).
    fn mixed(mut self) -> Self {
        self.tristate_mixed = true;
        self
    }
    /// Attach a context-menu factory (see [`Probe::has_context_menu`]).
    fn with_context_menu(mut self) -> Self {
        self.has_context_menu = true;
        self
    }
    /// Advertise + explicitly handle `Action::ShowContextMenu` in the widget's
    /// own handler (see [`Probe::handles_show_context_menu`]).
    fn handling_show_context_menu(mut self) -> Self {
        self.handles_show_context_menu = true;
        self
    }
}

impl Widget for Probe {
    fn build(&mut self, ctx: &mut BuildContext) -> Vec<WidgetId> {
        let self_id = ctx.self_id();
        {
            let registry = ctx.binding_registry();
            self.label
                .bind_to(self_id, registry, BindingLevel::AccessibilityOnly);
            if let Some(v) = &self.value {
                v.bind_to(self_id, registry, BindingLevel::AccessibilityOnly);
            }
        }

        let clicks = self.clicks.clone();
        let value_sig = self.value.clone();
        let accept_set = self.accept_set_value;
        let opens_window = self.opens_window;
        // The same "this command opens a window" behaviour, reachable through
        // the two *synthetic input* routes as well as the AT action — that is
        // what proves the executor keeps its real `WindowOps` on every path and
        // not just the AT one (see `executor`'s "Synthetic input" section).
        let opens_on_tap = self.opens_window;
        let opens_on_key = self.opens_window;
        let handles_show = self.handles_show_context_menu;
        let opens_on_long_press = self.opens_window_on_long_press;
        let taps = self.taps.clone();
        let typed = self.typed.clone();
        let received = self.received.clone();
        let keys = self.keys.clone();
        let scrolls = self.scrolls.clone();
        let presses = self.presses.clone();

        let mut handlers = HandlerSet::new();
        if self.focusable {
            handlers = handlers.focusable(true);
        }
        handlers = handlers
            .on_access_action_request(move |action, _node, data, ctx| match action {
                accesskit::Action::Click => {
                    clicks.set(clicks.get() + 1);
                    if opens_window {
                        ctx.open_window(probe_child_window());
                    }
                    EventResponse::Handled
                }
                accesskit::Action::SetValue if accept_set => {
                    if let Some(accesskit::ActionData::Value(s)) = data
                        && let Some(v) = &value_sig
                    {
                        v.set(s.to_string());
                    }
                    EventResponse::Handled
                }
                accesskit::Action::ShowContextMenu if handles_show => {
                    // Prove the widget's own handler wins over the factory
                    // fallback: bump `clicks` and claim the action.
                    clicks.set(clicks.get() + 1);
                    EventResponse::Handled
                }
                _ => EventResponse::Ignored,
            })
            .on_tap(move |_e: &TapEvent, ctx| {
                taps.set(taps.get() + 1);
                if opens_on_tap {
                    ctx.open_window(probe_child_window());
                }
            })
            .on_key(move |event, ctx| match event {
                WidgetEvent::KeyDown {
                    key,
                    modifiers,
                    text,
                } => {
                    if opens_on_key {
                        ctx.open_window(probe_child_window());
                    }
                    let mut log = received.get();
                    log.push(match key {
                        Key::Character(c) => format!("char:{c}"),
                        other => format!("named:{other}"),
                    });
                    received.set(log);
                    record(
                        &keys,
                        format!(
                            "down:{key}:{}:{}",
                            mods_tag(modifiers),
                            text.as_deref().unwrap_or("-")
                        ),
                    );
                    // What a text field inserts: the press's text, not its key.
                    if let Some(text) = text {
                        let mut s = typed.get();
                        s.push_str(text);
                        typed.set(s);
                    }
                    EventResponse::Handled
                }
                WidgetEvent::KeyUp { key, modifiers } => {
                    record(&keys, format!("up:{key}:{}", mods_tag(modifiers)));
                    EventResponse::Handled
                }
                _ => EventResponse::Ignored,
            })
            .on_pointer_event(move |event, _ctx| {
                if let WidgetEvent::PointerDown { modifiers, .. } = event {
                    let mut log = presses.get();
                    log.push(mods_tag(modifiers));
                    presses.set(log);
                }
                EventResponse::Ignored
            })
            .on_scroll(move |event, _ctx| {
                if let WidgetEvent::Scroll {
                    delta, modifiers, ..
                } = event
                {
                    let (dx, dy) = match delta {
                        teksilo_core::event::ScrollDelta::Pixels { x, y }
                        | teksilo_core::event::ScrollDelta::Lines { x, y } => (*x, *y),
                    };
                    let mods = mods_tag(modifiers);
                    let mut log = scrolls.get();
                    log.push(format!("{dx},{dy},{mods}"));
                    scrolls.set(log);
                    return EventResponse::Handled;
                }
                EventResponse::Ignored
            });
        if opens_on_long_press {
            handlers = handlers.on_long_press(move |_e: &TapEvent, ctx| {
                ctx.open_window(probe_child_window());
            });
        }
        if self.has_context_menu {
            handlers = handlers.context_menu(|_pos, _ctx| {
                Some(Box::new(Probe::new(accesskit::Role::Menu, "context-menu")) as Box<dyn Widget>)
            });
        }
        ctx.apply_self_handlers(handlers);
        Vec::new()
    }

    fn layout_response(&self, proposal: SizeProposal, _ctx: &LayoutContext) -> LayoutResponse {
        proposal.resolve(120.0, 30.0).into()
    }

    fn accessibility(&self, builder: &mut teksilo_core::AccessNodeBuilder) {
        builder.set_role(self.role);
        builder.set_name(self.label.get());
        if let Some(v) = &self.value {
            builder.set_value(v.get());
        }
        if let Some(live) = self.live {
            builder.set_live(live);
        }
        if self.tristate_mixed {
            builder.inner_mut().set_toggled(accesskit::Toggled::Mixed);
        }
        builder.add_action(accesskit::Action::Focus);
        builder.add_action(accesskit::Action::Click);
        if self.accept_set_value {
            builder.add_action(accesskit::Action::SetValue);
        }
        if self.handles_show_context_menu {
            builder.add_action(accesskit::Action::ShowContextMenu);
        }
    }
}

/// A minimal presentational container: holds one child, emits NO AT role (so
/// the accessibility walk prunes it), but is a real arena widget with bounds.
/// Used to prove `layout_tree` sees what the AT tree doesn't.
#[derive(Debug)]
struct Container {
    pending: Option<Box<dyn Widget>>,
    child_id: Option<WidgetId>,
}

impl Container {
    fn new(child: impl Widget + 'static) -> Self {
        Self {
            pending: Some(Box::new(child)),
            child_id: None,
        }
    }
}

impl Widget for Container {
    fn build(&mut self, ctx: &mut BuildContext) -> Vec<WidgetId> {
        if let Some(child) = self.pending.take() {
            self.child_id = Some(ctx.add_boxed(child));
        }
        self.child_id.into_iter().collect()
    }
    fn layout_response(&self, proposal: SizeProposal, _ctx: &LayoutContext) -> LayoutResponse {
        proposal.resolve(200.0, 100.0).into()
    }
    fn place_children(
        &self,
        bounds: teksilo_canvas::Rect,
        _proposal: SizeProposal,
        children: &mut [WidgetPlacement],
        _ctx: &LayoutContext,
    ) {
        for child in children.iter_mut() {
            child.origin = bounds.origin();
            child.size = bounds.size();
        }
    }
    fn children(&self) -> Vec<WidgetId> {
        self.child_id.into_iter().collect()
    }
    // No `accessibility` override → bare presentational node, pruned from the AT tree.
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

fn node_ref(id: WidgetId) -> NodeRef {
    teksilo_core::accessibility::widget_id_to_node_id(id).0
}

/// Validate a fresh `TreeUpdate` with the real AccessKit consumer — the
/// same conformance gate teksilo-core's own AT tests use.
fn assert_valid(tree: &mut WidgetTree) {
    let update = tree.sync_accessibility();
    let _consumer = accesskit_consumer::Tree::new(update, false);
}

fn laid_out(probe: Probe) -> (WidgetTree, WidgetId) {
    let mut tree = WidgetTree::new();
    let id = tree.add(probe);
    tree.layout(SizeProposal::exact(400.0, 300.0));
    (tree, id)
}

fn default_settle() -> SettleSpec {
    SettleSpec::default()
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[test]
fn snapshot_round_trips_role_and_label() {
    let (mut tree, id) = laid_out(Probe::new(accesskit::Role::Button, "Save"));
    assert_valid(&mut tree);
    let mut ops = RecordingWindowOps::new();
    let reply = execute(
        &mut tree,
        &mut ops,
        &AutomationOp::SnapshotTree { max_depth: None },
        &default_settle(),
    );
    let AutomationReply::Ok { data } = reply else {
        panic!("expected ok, got {reply:?}");
    };
    let nodes = data["nodes"].as_array().unwrap();
    let probe = nodes
        .iter()
        .find(|n| n["id"].as_u64() == Some(node_ref(id)))
        .expect("probe node present");
    assert_eq!(probe["role"], "Button");
    assert_eq!(probe["label"], "Save");
    assert!(
        probe["actions"]
            .as_array()
            .unwrap()
            .iter()
            .any(|a| a == "click")
    );
}

#[test]
fn read_node_returns_semantic_node() {
    let (mut tree, id) = laid_out(Probe::new(accesskit::Role::Button, "Open"));
    let mut ops = RecordingWindowOps::new();
    let reply = execute(
        &mut tree,
        &mut ops,
        &AutomationOp::ReadNode { node: node_ref(id) },
        &default_settle(),
    );
    let AutomationReply::Ok { data } = reply else {
        panic!("{reply:?}");
    };
    let sn: SemanticNode = serde_json::from_value(data).unwrap();
    assert_eq!(sn.role, "Button");
    assert_eq!(sn.label.as_deref(), Some("Open"));
}

#[test]
fn read_missing_node_is_not_found() {
    let (mut tree, _id) = laid_out(Probe::new(accesskit::Role::Button, "X"));
    let mut ops = RecordingWindowOps::new();
    let reply = execute(
        &mut tree,
        &mut ops,
        &AutomationOp::ReadNode { node: 999_999 },
        &default_settle(),
    );
    assert!(matches!(reply, AutomationReply::Err { code, .. } if code == codes::NOT_FOUND));
}

#[test]
fn layout_tree_includes_widgets_the_at_tree_prunes() {
    // A presentational Container wrapping a Button: the Container has no AT
    // role (pruned from the AT tree) but is a real arena widget.
    let mut tree = WidgetTree::new();
    let _root = tree.add(Container::new(Probe::new(accesskit::Role::Button, "Inner")));
    tree.layout(SizeProposal::exact(400.0, 300.0));
    let mut ops = RecordingWindowOps::new();

    let reply = execute(
        &mut tree,
        &mut ops,
        &AutomationOp::LayoutTree {
            max_depth: None,
            include_debug: false,
        },
        &default_settle(),
    );
    let AutomationReply::Ok { data } = reply else {
        panic!("{reply:?}");
    };
    let nodes: Vec<LayoutNode> = serde_json::from_value(data["nodes"].clone()).unwrap();
    let types: Vec<&str> = nodes.iter().map(|n| n.type_name.as_str()).collect();
    assert!(
        types.iter().any(|t| t.contains("Container")),
        "the presentational Container is in the layout tree: {types:?}"
    );
    assert!(
        types.iter().any(|t| t.contains("Probe")),
        "the Button is too: {types:?}"
    );
    // Every node carries real bounds (the Container is 400x300 — the root fills
    // the proposal — and is active).
    let container = nodes
        .iter()
        .find(|n| n.type_name.contains("Container"))
        .unwrap();
    assert!(container.active);
    assert!(container.bounds.width > 0.0 && container.bounds.height > 0.0);
    assert!(
        !container.children.is_empty(),
        "Container has the Button as a child"
    );

    // Contrast: the Container is absent from the AT snapshot (no role).
    let at = execute(
        &mut tree,
        &mut ops,
        &AutomationOp::SnapshotTree { max_depth: None },
        &default_settle(),
    );
    let AutomationReply::Ok { data: at } = at else {
        panic!();
    };
    let at_roles: Vec<&str> = at["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|n| n["role"].as_str())
        .collect();
    assert!(at_roles.contains(&"Button"), "Button is in the AT tree");
}

/// A widget's declared cursor is on its layout node, absent when it declares
/// none and `default` when it declares the default: the three are different
/// answers. Its `Debug` text, which the same reply carries, must not print the
/// emptied handler set the mount left behind as if it were the declaration.
#[test]
fn inspect_node_reports_the_cursor_a_widget_declares() {
    use teksilo_core::widget::CursorIcon;
    let inspect = |tree: &mut WidgetTree, id| {
        let reply = run(tree, &AutomationOp::InspectNode { node: node_ref(id) });
        let AutomationReply::Ok { data } = reply else {
            panic!("{reply:?}");
        };
        let raw = data.clone();
        (serde_json::from_value::<LayoutNode>(data).unwrap(), raw)
    };

    let mut tree = WidgetTree::new();
    let id = tree.add(Probe::new(accesskit::Role::Button, "Grip").cursor(CursorIcon::ColResize));
    tree.layout(SizeProposal::exact(400.0, 300.0));
    let (node, _) = inspect(&mut tree, id);
    assert_eq!(node.cursor.as_deref(), Some("col_resize"));
    let debug = node.debug.expect("inspect_node carries the debug repr");
    assert!(
        debug.contains("moved to the tree") && !debug.contains("cursor: None"),
        "a mounted wrapper must not claim it declares no cursor: {debug}"
    );

    let mut tree = WidgetTree::new();
    let id = tree.add(Probe::new(accesskit::Role::Button, "Plain").cursor(CursorIcon::Default));
    tree.layout(SizeProposal::exact(400.0, 300.0));
    assert_eq!(inspect(&mut tree, id).0.cursor.as_deref(), Some("default"));

    let (mut tree, id) = laid_out(Probe::new(accesskit::Role::Button, "None"));
    let (node, raw) = inspect(&mut tree, id);
    assert_eq!(node.cursor, None);
    assert!(
        raw.get("cursor").is_none(),
        "an undeclared cursor is left out of the reply, not sent as null: {raw}"
    );

    // layout_tree carries it too.
    let mut tree = WidgetTree::new();
    tree.add(Probe::new(accesskit::Role::Button, "Grip").cursor(CursorIcon::RowResize));
    tree.layout(SizeProposal::exact(400.0, 300.0));
    let AutomationReply::Ok { data } = run(
        &mut tree,
        &AutomationOp::LayoutTree {
            max_depth: None,
            include_debug: false,
        },
    ) else {
        panic!("layout_tree failed");
    };
    let nodes: Vec<LayoutNode> = serde_json::from_value(data["nodes"].clone()).unwrap();
    assert!(
        nodes
            .iter()
            .any(|n| n.cursor.as_deref() == Some("row_resize")),
        "{nodes:?}"
    );
}

/// `query_pointers` says what the window's cursor is now, on the report of the
/// pointer it follows: the mouse. A touch contact never owns the cursor.
#[test]
fn query_pointers_reports_the_current_cursor_on_the_hover_owner() {
    use PointerAction::{Down, Move};
    use PointerButtonDto::Primary;
    use teksilo_core::widget::CursorIcon;
    let mut tree = WidgetTree::new();
    tree.add(Probe::new(accesskit::Role::Button, "Grip").cursor(CursorIcon::ColResize));
    tree.layout(SizeProposal::exact(400.0, 300.0));

    let mouse_cursor = |tree: &mut WidgetTree| {
        query_pointers(tree)
            .into_iter()
            .find(|p| p.kind == PointerKindDto::Mouse)
            .expect("the mouse is live")
            .cursor
    };
    let mouse = |x| pointer_op(PointerKindDto::Mouse, Move, Primary, x);
    assert!(run(&mut tree, &mouse(200.0)).is_ok());
    assert_eq!(mouse_cursor(&mut tree).as_deref(), Some("col_resize"));
    assert!(run(&mut tree, &mouse(900.0)).is_ok());
    assert_eq!(mouse_cursor(&mut tree).as_deref(), Some("default"));

    assert!(run(&mut tree, &mouse(200.0)).is_ok());
    assert!(
        run(
            &mut tree,
            &pointer_op(PointerKindDto::Touch, Down, Primary, 200.0)
        )
        .is_ok()
    );
    let touch = query_pointers(&mut tree)
        .into_iter()
        .find(|p| p.kind == PointerKindDto::Touch)
        .expect("the finger is live");
    assert_eq!(touch.cursor, None, "a contact does not own the cursor");
}

#[test]
fn inspect_node_returns_type_bounds_and_debug() {
    let (mut tree, id) = laid_out(Probe::new(accesskit::Role::Button, "Inspect"));
    let mut ops = RecordingWindowOps::new();
    let reply = execute(
        &mut tree,
        &mut ops,
        &AutomationOp::InspectNode { node: node_ref(id) },
        &default_settle(),
    );
    let AutomationReply::Ok { data } = reply else {
        panic!("{reply:?}");
    };
    let ln: LayoutNode = serde_json::from_value(data).unwrap();
    assert_eq!(ln.id, node_ref(id));
    assert!(ln.type_name.contains("Probe"), "type: {}", ln.type_name);
    assert!(ln.active);
    // The Debug repr (the inspector's Properties data) is present.
    assert!(ln.debug.as_deref().unwrap_or("").contains("Probe"));

    // A made-up id resolves to nothing.
    let missing = execute(
        &mut tree,
        &mut ops,
        &AutomationOp::InspectNode { node: 7 },
        &default_settle(),
    );
    assert!(matches!(missing, AutomationReply::Err { code, .. } if code == codes::NOT_FOUND));
}

#[test]
fn find_node_by_role_and_label() {
    let (mut tree, id) = laid_out(Probe::new(accesskit::Role::Button, "Find Me"));
    let mut ops = RecordingWindowOps::new();
    for op in [
        AutomationOp::FindNode {
            role: Some("Button".into()),
            label: None,
            language: None,
        },
        AutomationOp::FindNode {
            role: None,
            label: Some("Find Me".into()),
            language: None,
        },
        AutomationOp::FindNode {
            role: Some("button".into()), // case-insensitive
            label: Some("Find Me".into()),
            language: None,
        },
    ] {
        let reply = execute(&mut tree, &mut ops, &op, &default_settle());
        let AutomationReply::Ok { data } = reply else {
            panic!("{op:?} -> err");
        };
        assert_eq!(data["node"].as_u64(), Some(node_ref(id)), "for {op:?}");
    }
}

#[test]
fn find_node_no_match_is_null() {
    let (mut tree, _id) = laid_out(Probe::new(accesskit::Role::Button, "X"));
    let mut ops = RecordingWindowOps::new();
    let reply = execute(
        &mut tree,
        &mut ops,
        &AutomationOp::FindNode {
            role: Some("Slider".into()),
            label: None,
            language: None,
        },
        &default_settle(),
    );
    let AutomationReply::Ok { data } = reply else {
        panic!("{reply:?}");
    };
    assert!(data["node"].is_null());
}

#[test]
fn assert_node_role_pass_and_fail() {
    let (mut tree, id) = laid_out(Probe::new(accesskit::Role::Button, "B"));
    let mut ops = RecordingWindowOps::new();
    let pass = execute(
        &mut tree,
        &mut ops,
        &AutomationOp::AssertNode {
            node: node_ref(id),
            assertion: Assertion::RoleEquals {
                value: "Button".into(),
            },
        },
        &default_settle(),
    );
    let AutomationReply::Ok { data } = pass else {
        panic!();
    };
    let res: AssertionResult = serde_json::from_value(data).unwrap();
    assert!(res.passed);

    let fail = execute(
        &mut tree,
        &mut ops,
        &AutomationOp::AssertNode {
            node: node_ref(id),
            assertion: Assertion::RoleEquals {
                value: "Slider".into(),
            },
        },
        &default_settle(),
    );
    // A false assertion is a failure, not a successful report of one. The
    // detail survives into the message, because "role is 'Button', expected
    // 'Slider'" is the whole value of the failure.
    let AutomationReply::Err { code, message } = fail else {
        panic!("a false assertion must be an Err, got {fail:?}");
    };
    assert_eq!(code, codes::ASSERTION_FAILED);
    assert!(
        message.contains("Button") && message.contains("Slider"),
        "the message must carry actual and expected: {message}"
    );
}

/// The distinction the error code exists for. "The button is not focused" and
/// "there is no such button" are different bugs, and a caller that sees one
/// message for both chases the wrong one.
#[test]
fn a_missing_node_is_not_found_rather_than_a_failed_assertion() {
    let (mut tree, _id) = laid_out(Probe::new(accesskit::Role::Button, "B"));
    let mut ops = RecordingWindowOps::new();
    let reply = execute(
        &mut tree,
        &mut ops,
        &AutomationOp::AssertNode {
            node: 12345,
            assertion: Assertion::RoleEquals {
                value: "Button".into(),
            },
        },
        &default_settle(),
    );
    let AutomationReply::Err { code, .. } = reply else {
        panic!("{reply:?}");
    };
    assert_eq!(
        code,
        codes::NOT_FOUND,
        "asserting a property of a node that does not exist is a bad node \
         reference, not a property mismatch"
    );
}

#[test]
fn assert_exists_on_missing_node_fails_gracefully() {
    let (mut tree, _id) = laid_out(Probe::new(accesskit::Role::Button, "B"));
    let mut ops = RecordingWindowOps::new();
    let reply = execute(
        &mut tree,
        &mut ops,
        &AutomationOp::AssertNode {
            node: 12345,
            assertion: Assertion::Exists,
        },
        &default_settle(),
    );
    // Asking whether something exists and being told it does not is an answer,
    // so this is a failed assertion rather than a bad node reference.
    let AutomationReply::Err { code, .. } = reply else {
        panic!("{reply:?}");
    };
    assert_eq!(code, codes::ASSERTION_FAILED);
}

#[test]
fn invoke_click_fires_handler() {
    let probe = Probe::new(accesskit::Role::Button, "Click");
    let clicks = probe.clicks.clone();
    let (mut tree, id) = laid_out(probe);
    let mut ops = RecordingWindowOps::new();
    let reply = execute(
        &mut tree,
        &mut ops,
        &AutomationOp::InvokeAction {
            node: node_ref(id),
            action: "click".into(),
        },
        &default_settle(),
    );
    assert!(reply.is_ok(), "{reply:?}");
    assert_eq!(clicks.get(), 1);
}

#[test]
fn invoke_unknown_action_is_unknown_name() {
    let (mut tree, id) = laid_out(Probe::new(accesskit::Role::Button, "B"));
    let mut ops = RecordingWindowOps::new();
    let reply = execute(
        &mut tree,
        &mut ops,
        &AutomationOp::InvokeAction {
            node: node_ref(id),
            action: "frobnicate".into(),
        },
        &default_settle(),
    );
    assert!(matches!(reply, AutomationReply::Err { code, .. } if code == codes::UNKNOWN_NAME));
}

#[test]
fn invoke_on_missing_node_is_not_found() {
    let (mut tree, _id) = laid_out(Probe::new(accesskit::Role::Button, "B"));
    let mut ops = RecordingWindowOps::new();
    let reply = execute(
        &mut tree,
        &mut ops,
        &AutomationOp::InvokeAction {
            node: 424242,
            action: "click".into(),
        },
        &default_settle(),
    );
    assert!(matches!(reply, AutomationReply::Err { code, .. } if code == codes::NOT_FOUND));
}

#[test]
fn set_value_updates_and_resnapshots() {
    let value = Signal::new("before".to_string());
    let probe = Probe::new(accesskit::Role::TextInput, "Field").value(value.clone());
    let (mut tree, id) = laid_out(probe);
    let mut ops = RecordingWindowOps::new();
    let reply = execute(
        &mut tree,
        &mut ops,
        &AutomationOp::SetValue {
            node: node_ref(id),
            value: "after".into(),
        },
        &default_settle(),
    );
    assert!(reply.is_ok(), "{reply:?}");
    assert_eq!(value.get(), "after");

    // Re-snapshot reflects the new value.
    let reply = execute(
        &mut tree,
        &mut ops,
        &AutomationOp::ReadNode { node: node_ref(id) },
        &default_settle(),
    );
    let AutomationReply::Ok { data } = reply else {
        panic!();
    };
    let sn: SemanticNode = serde_json::from_value(data).unwrap();
    assert_eq!(sn.value.as_deref(), Some("after"));
}

#[test]
fn focus_then_type_text_routes_to_target() {
    let probe = Probe::new(accesskit::Role::TextInput, "Field");
    let typed = probe.typed.clone();
    let (mut tree, id) = laid_out(probe);
    let mut ops = RecordingWindowOps::new();
    let reply = execute(
        &mut tree,
        &mut ops,
        &AutomationOp::TypeText {
            node: node_ref(id),
            text: "hi".into(),
        },
        &default_settle(),
    );
    assert!(reply.is_ok(), "{reply:?}");
    assert_eq!(typed.get(), "hi");
}

/// The shape of `RichTextEditor`, `CodeEditor` and `LogView`: the composite
/// takes focus and the keys, and hands its accessibility node to a body inside
/// it that is not focusable, so the body is the node published as the focus.
#[derive(Debug)]
struct TextSurface {
    body: Option<WidgetId>,
    typed: Signal<String>,
    blurs: Signal<u32>,
}

impl Widget for TextSurface {
    fn build(&mut self, ctx: &mut BuildContext) -> Vec<WidgetId> {
        let typed = self.typed.clone();
        let blurs = self.blurs.clone();
        ctx.apply_self_handlers(
            HandlerSet::new()
                .focusable(true)
                .on_focus(move |gained, _ctx| {
                    if !gained {
                        blurs.set(blurs.get() + 1);
                    }
                })
                .on_key(move |event, _ctx| {
                    // An editor inserts the press's text, whatever the key.
                    if let WidgetEvent::KeyDown {
                        text: Some(text), ..
                    } = event
                    {
                        let mut s = typed.get();
                        s.push_str(text);
                        typed.set(s);
                        return EventResponse::Handled;
                    }
                    EventResponse::Ignored
                }),
        );
        let body = ctx.add(TextBody);
        self.body = Some(body);
        vec![body]
    }
    fn layout_response(&self, proposal: SizeProposal, _ctx: &LayoutContext) -> LayoutResponse {
        proposal.resolve(200.0, 100.0).into()
    }
    fn place_children(
        &self,
        bounds: teksilo_canvas::Rect,
        _proposal: SizeProposal,
        children: &mut [WidgetPlacement],
        _ctx: &LayoutContext,
    ) {
        for child in children.iter_mut() {
            child.origin = bounds.origin();
            child.size = bounds.size();
        }
    }
    fn children(&self) -> Vec<WidgetId> {
        self.body.into_iter().collect()
    }
    fn accessibility(&self, builder: &mut teksilo_core::accessibility::AccessNodeBuilder) {
        builder.set_role(accesskit::Role::GenericContainer);
    }
    fn accessibility_proxy(&self) -> Option<WidgetId> {
        self.body
    }
}

/// The text body: the role and the focus action, on a widget that is not
/// focusable.
#[derive(Debug)]
struct TextBody;

impl Widget for TextBody {
    fn layout_response(&self, proposal: SizeProposal, _ctx: &LayoutContext) -> LayoutResponse {
        proposal.resolve(0.0, 0.0).into()
    }
    fn accessibility(&self, builder: &mut teksilo_core::accessibility::AccessNodeBuilder) {
        builder.set_role(accesskit::Role::MultilineTextInput);
        builder.add_action(accesskit::Action::Focus);
    }
}

/// **Typing into an editor's text node keeps the keyboard on the editor.**
///
/// The node a caller finds as focused, or by the editor's name, is the body.
/// Focusing that body directly parked the keyboard on a widget that takes no
/// focus: the keys still bubbled up to the editor, but the editor was blurred,
/// so its caret, input method and focus ring went away.
#[test]
fn typing_into_the_node_published_as_focus_keeps_the_keyboard_on_the_editor() {
    let typed = Signal::new(String::new());
    let blurs = Signal::new(0_u32);
    let mut tree = WidgetTree::new();
    let id = tree.add(TextSurface {
        body: None,
        typed: typed.clone(),
        blurs: blurs.clone(),
    });
    tree.layout(SizeProposal::exact(400.0, 300.0));
    tree.focus(id);
    let focus = tree.sync_accessibility().focus;
    assert_ne!(
        focus,
        teksilo_core::accessibility::widget_id_to_node_id(id),
        "the editor's focus is published on its body"
    );

    let ops = [
        AutomationOp::TypeText {
            node: focus.0,
            text: "hi".into(),
        },
        AutomationOp::TypeIme {
            node: focus.0,
            preedit: None,
            commit: Some("!".into()),
            origin: Default::default(),
        },
    ];
    for op in &ops {
        let reply = run(&mut tree, op);
        assert!(reply.is_ok(), "{reply:?}");
        assert_eq!(
            (tree.focused(), blurs.get()),
            (Some(id), 0),
            "{op:?} must leave the keyboard on the editor the body stands for"
        );
    }
    assert_eq!(typed.get(), "hi");
}

/// **A misspelled argument is refused, not quietly reinterpreted.**
///
/// serde's default is to ignore a field it does not recognise and take the
/// `#[serde(default)]` for the one that was meant. On `InjectPointer` that
/// default is `Click`, so `{"x":.., "y":.., "kind":"move"}` -- `kind` where
/// `action` was meant -- asked to hover and clicked instead, on every control
/// it pointed at. It toggled real settings in a real config while a probe
/// reported nothing wrong, because from serde's side nothing was.
#[test]
fn an_unknown_argument_is_refused_rather_than_defaulted() {
    let good = serde_json::json!({
        "InjectPointer": { "x": 1.0, "y": 2.0, "action": "move" }
    });
    let parsed: AutomationOp = serde_json::from_value(good).expect("a well-formed op parses");
    assert!(matches!(
        parsed,
        AutomationOp::InjectPointer {
            action: PointerAction::Move,
            ..
        }
    ));

    // A field the op does not declare — the shape of the original defect,
    // where a probe meant to hover and clicked instead. This test used to use
    // `kind`, which became a real field when the touch and pen ops landed. Its
    // replacement must be undeclared AND not a near-miss of an English word:
    // the repo's `typos` gate reads test fixtures too, and a plausible
    // misspelling there either fails the gate or has to be excused repo-wide.
    let typo = serde_json::json!({
        "InjectPointer": { "x": 1.0, "y": 2.0, "nosuchfield": "secondary" }
    });
    let err = serde_json::from_value::<AutomationOp>(typo)
        .expect_err("a field nobody declared must not be silently dropped");
    assert!(
        err.to_string().contains("nosuchfield"),
        "and the error must name the offending field, got: {err}"
    );
}

/// A double-click is one op, because two `Click` ops cannot be one: the round
/// trip and the settle between them are longer than the recogniser's window.
#[test]
fn inject_pointer_double_click_is_seen_as_a_double_tap() {
    let probe = Probe::new(accesskit::Role::Button, "Tappable");
    let taps = probe.taps.clone();
    let (mut tree, id) = laid_out(probe);
    let bounds = tree.bounds(id);
    let mut ops = RecordingWindowOps::new();
    let reply = execute(
        &mut tree,
        &mut ops,
        &AutomationOp::InjectPointer {
            node: None,
            x: Some(bounds.x + bounds.width * 0.5),
            y: Some(bounds.y + bounds.height * 0.5),
            source: None,
            action: PointerAction::DoubleClick,
            button: PointerButtonDto::Primary,
            kind: PointerKindDto::Mouse,
            pointer_id: None,
            pressure: None,
            tilt: None,
            ctrl: false,
            shift: false,
            alt: false,
            meta: false,
            command: false,
        },
        &default_settle(),
    );
    assert!(reply.is_ok(), "double click ok: {reply:?}");
    assert_eq!(
        taps.get(),
        2,
        "both presses must reach the widget, back to back"
    );
}

/// Modifiers reach the synthesised press. Ctrl-click to extend a selection is
/// its own gesture, and the corkboard probe spent its life passing an
/// undeclared `modifiers` field that serde dropped on the floor -- asserting
/// against a plain click while believing it held Ctrl.
#[test]
fn inject_pointer_carries_its_modifiers() {
    let probe = Probe::new(accesskit::Role::Button, "Tappable");
    let presses = probe.presses.clone();
    let (mut tree, id) = laid_out(probe);
    let bounds = tree.bounds(id);
    let mut ops = RecordingWindowOps::new();
    let reply = execute(
        &mut tree,
        &mut ops,
        &AutomationOp::InjectPointer {
            node: None,
            x: Some(bounds.x + bounds.width * 0.5),
            y: Some(bounds.y + bounds.height * 0.5),
            source: None,
            action: PointerAction::Click,
            button: PointerButtonDto::Primary,
            kind: PointerKindDto::Mouse,
            pointer_id: None,
            pressure: None,
            tilt: None,
            ctrl: true,
            shift: false,
            alt: false,
            meta: false,
            command: false,
        },
        &default_settle(),
    );
    assert!(reply.is_ok(), "ctrl-click ok: {reply:?}");
    assert_eq!(
        presses.get(),
        vec!["ctrl".to_string()],
        "the press must carry Ctrl"
    );
}

#[test]
fn inject_pointer_click_taps_widget() {
    let probe = Probe::new(accesskit::Role::Button, "Tappable");
    let taps = probe.taps.clone();
    let (mut tree, id) = laid_out(probe);
    let bounds = tree.bounds(id);
    let (cx, cy) = (
        bounds.x + bounds.width * 0.5,
        bounds.y + bounds.height * 0.5,
    );
    let mut ops = RecordingWindowOps::new();
    let reply = execute(
        &mut tree,
        &mut ops,
        &AutomationOp::InjectPointer {
            node: None,
            x: Some(cx),
            y: Some(cy),
            source: None,
            action: PointerAction::Click,
            button: PointerButtonDto::Primary,
            kind: PointerKindDto::Mouse,
            pointer_id: None,
            pressure: None,
            tilt: None,
            ctrl: false,
            shift: false,
            alt: false,
            meta: false,
            command: false,
        },
        &default_settle(),
    );
    assert!(reply.is_ok(), "{reply:?}");
    assert_eq!(taps.get(), 1);
}

#[test]
fn inject_key_letter_maps_to_named_variant() {
    // Regression: a single ASCII letter must become `Key::S` (named), not
    // `Key::Character('s')`, or it would never fire a letter shortcut.
    let probe = Probe::new(accesskit::Role::Button, "B");
    let received = probe.received.clone();
    let (mut tree, id) = laid_out(probe);
    tree.focus(id);
    let mut ops = RecordingWindowOps::new();

    let mk = |key: &str| AutomationOp::InjectKey {
        key: key.into(),
        text: None,
        phase: KeyPhase::Press,
        ctrl: false,
        shift: false,
        alt: false,
        meta: false,
        command: false,
    };
    execute(&mut tree, &mut ops, &mk("s"), &default_settle());
    execute(&mut tree, &mut ops, &mk("/"), &default_settle());

    let log = received.get();
    assert!(
        log.contains(&"named:S".to_string()),
        "letter → Key::S, got {log:?}"
    );
    assert!(
        log.contains(&"char:/".to_string()),
        "non-letter → Character, got {log:?}"
    );
}

#[test]
fn assert_toggled_false_fails_on_mixed() {
    // Regression: `Toggled { value: false }` must FAIL on a tristate/Mixed
    // node, not silently pass by collapsing Mixed into false.
    let (mut tree, id) = laid_out(Probe::new(accesskit::Role::CheckBox, "cb").mixed());
    let mut ops = RecordingWindowOps::new();
    for value in [false, true] {
        let reply = execute(
            &mut tree,
            &mut ops,
            &AutomationOp::AssertNode {
                node: node_ref(id),
                assertion: Assertion::Toggled { value },
            },
            &default_settle(),
        );
        let AutomationReply::Err { code, message } = reply else {
            panic!("Mixed must not satisfy Toggled {{ value: {value} }}: {reply:?}");
        };
        assert_eq!(code, codes::ASSERTION_FAILED);
        assert!(
            message.contains("mixed"),
            "the message must name the tristate state: {message}"
        );
    }
}

/// A modifier-held wheel is a *different gesture* from a plain one, and
/// `WidgetEvent::Scroll` carries modifiers precisely so an app can tell them
/// apart (Ctrl-wheel-to-zoom is the motivating case named in its own doc).
/// The op hardcoded `Modifiers::NONE`, so it was the one input the bridge could
/// describe but not perform: a probe could confirm that a plain wheel scrolls
/// and never that Ctrl+wheel zooms.
#[test]
fn scroll_carries_the_modifiers_it_was_given() {
    let probe = Probe::new(accesskit::Role::GenericContainer, "S");
    let scrolls = probe.scrolls.clone();
    let (mut tree, id) = laid_out(probe);
    let mut ops = RecordingWindowOps::new();
    let node = node_ref(id);

    let mk = |ctrl, shift, alt, meta| AutomationOp::Scroll {
        at: None,
        lines: false,
        node,
        dx: 0.0,
        dy: -48.0,
        ctrl,
        shift,
        alt,
        meta,
        command: false,
    };
    execute(
        &mut tree,
        &mut ops,
        &mk(true, false, false, false),
        &default_settle(),
    );
    execute(
        &mut tree,
        &mut ops,
        &mk(false, true, false, false),
        &default_settle(),
    );
    execute(
        &mut tree,
        &mut ops,
        &mk(false, false, true, true),
        &default_settle(),
    );

    let log = scrolls.get();
    assert_eq!(
        log,
        vec![
            "0,-48,ctrl".to_string(),
            "0,-48,shift".to_string(),
            "0,-48,alt+meta".to_string(),
        ],
        "each modifier must reach the widget as asked, got {log:?}"
    );
}

/// `command` is the platform's *primary accelerator*, `ctrl` is literal Control,
/// and the two are only the same key off macOS.
///
/// This is the difference between a cross-platform agent script and one that
/// silently does nothing: a Teksilo shortcut declared `Ctrl+S` resolves to the
/// Command chord on macOS, so a probe sending literal Control there matches no
/// binding — and reports success, because the key really was injected. Asserting
/// against `Modifiers::COMMAND` rather than a hardcoded `ctrl` keeps this test
/// meaningful on all three platforms: it is the same constant the shortcut
/// registry resolves declarations through.
#[test]
fn command_modifier_is_the_platform_accelerator_and_ctrl_stays_literal() {
    let probe = Probe::new(accesskit::Role::GenericContainer, "S");
    let scrolls = probe.scrolls.clone();
    let (mut tree, id) = laid_out(probe);
    let mut ops = RecordingWindowOps::new();
    let node = node_ref(id);

    let mk = |ctrl, command| AutomationOp::Scroll {
        at: None,
        lines: false,
        node,
        dx: 0.0,
        dy: -1.0,
        ctrl,
        shift: false,
        alt: false,
        meta: false,
        command,
    };
    execute(&mut tree, &mut ops, &mk(false, true), &default_settle());
    execute(&mut tree, &mut ops, &mk(true, false), &default_settle());

    let log = scrolls.get();
    // What the accelerator spells on *this* host, taken from the same constant
    // the rest of the framework resolves `Ctrl`-declared shortcuts through.
    let accel = if teksilo_core::event::Modifiers::COMMAND
        .contains(teksilo_core::event::Modifiers::SUPER)
    {
        "meta"
    } else {
        "ctrl"
    };
    assert_eq!(
        log,
        vec![format!("0,-1,{accel}"), "0,-1,ctrl".to_string()],
        "command must resolve to the platform accelerator and ctrl stay literal, got {log:?}"
    );
}

/// Omitting `command` leaves every existing probe unchanged — it is
/// `#[serde(default)]`, so an op authored before it existed still deserializes.
#[test]
fn command_defaults_to_off_and_is_optional_on_the_wire() {
    // The externally-tagged wire form, with `command` simply absent.
    let json = r#"{"InjectKey":{"key":"s","ctrl":true}}"#;
    let op: AutomationOp = serde_json::from_str(json).expect("legacy op still parses");
    let AutomationOp::InjectKey { ctrl, command, .. } = op else {
        panic!("expected inject_key");
    };
    assert!(ctrl, "ctrl round-trips");
    assert!(!command, "command defaults to false when absent");
}

/// The default stays a bare wheel, so every existing probe keeps working
/// unchanged — the fields are `#[serde(default)]` for exactly this.
#[test]
fn scroll_without_modifiers_is_still_a_plain_wheel() {
    let probe = Probe::new(accesskit::Role::GenericContainer, "S");
    let scrolls = probe.scrolls.clone();
    let (mut tree, id) = laid_out(probe);
    let mut ops = RecordingWindowOps::new();
    let node = node_ref(id);

    execute(
        &mut tree,
        &mut ops,
        &AutomationOp::Scroll {
            at: None,
            lines: false,
            node,
            dx: 0.0,
            dy: 120.0,
            ctrl: false,
            shift: false,
            alt: false,
            meta: false,
            command: false,
        },
        &default_settle(),
    );

    assert_eq!(scrolls.get(), vec!["0,120,none".to_string()]);
}

/// A focused `Probe` and the log of every key half it receives.
fn focused_key_probe() -> (WidgetTree, WidgetId, Signal<Vec<String>>, Signal<String>) {
    let probe = Probe::new(accesskit::Role::TextInput, "Field");
    let keys = probe.keys.clone();
    let typed = probe.typed.clone();
    let (mut tree, id) = laid_out(probe);
    tree.focus(id);
    (tree, id, keys, typed)
}

/// An `InjectKey` with no modifiers.
fn key_op(key: &str, text: Option<&str>, phase: KeyPhase) -> AutomationOp {
    AutomationOp::InjectKey {
        key: key.into(),
        text: text.map(str::to_string),
        phase,
        ctrl: false,
        shift: false,
        alt: false,
        meta: false,
        command: false,
    }
}

/// Spec I.3. `type_text` types as a keyboard does: each character is a key
/// pressed and released, a letter as its named key with Shift for a capital,
/// a space as Space, each press carrying the character as its text. It sent a
/// `Key::Character` press and no release, so a widget tracking held keys saw
/// every key stay down, and a letter shortcut or a widget matching `Key::A`
/// never saw a letter at all.
#[test]
fn type_text_presses_and_releases_each_key_as_a_keyboard_does() {
    let (mut tree, id, keys, typed) = focused_key_probe();
    let reply = run(
        &mut tree,
        &AutomationOp::TypeText {
            node: node_ref(id),
            text: "aB c".into(),
        },
    );
    assert!(reply.is_ok(), "{reply:?}");
    assert_eq!(
        keys.get(),
        [
            "down:A:none:a",
            "up:A:none",
            "down:B:shift:B",
            "up:B:shift",
            "down:Space:none: ",
            "up:Space:none",
            "down:C:none:c",
            "up:C:none",
        ]
    );
    assert_eq!(typed.get(), "aB c", "a field inserts what was typed");
}

/// Spec I.3. `phase: down` and `phase: up` in separate ops send exactly one
/// press and one release, with the key held in between, and `text` reaches
/// the press. That is how a probe holds a key across other input.
#[test]
fn inject_key_can_hold_a_key_across_ops() {
    let (mut tree, _id, keys, typed) = focused_key_probe();
    assert!(run(&mut tree, &key_op("a", Some("a"), KeyPhase::Down)).is_ok());
    assert_eq!(keys.get(), ["down:A:none:a"], "the press alone");
    assert!(run(&mut tree, &key_op("a", None, KeyPhase::Up)).is_ok());
    assert_eq!(
        keys.get(),
        ["down:A:none:a", "up:A:none"],
        "and its release, in a later op"
    );
    assert_eq!(typed.get(), "a", "the press carried its text");
}

/// Without `text`, a press carries what the platform attaches to that key:
/// nothing for a character key, the control character of a named one. That
/// is what every `inject_key` sent before `text` existed.
#[test]
fn inject_key_without_text_keeps_the_platform_default() {
    let (mut tree, _id, keys, typed) = focused_key_probe();
    assert!(run(&mut tree, &key_op("a", None, KeyPhase::Press)).is_ok());
    assert!(run(&mut tree, &key_op("enter", None, KeyPhase::Press)).is_ok());
    assert_eq!(
        keys.get(),
        [
            "down:A:none:-",
            "up:A:none",
            "down:Enter:none:\r",
            "up:Enter:none"
        ]
    );
    assert_eq!(typed.get(), "\r");
}

/// A release carries no text, so asking for one is refused rather than
/// dropped — and nothing is dispatched.
#[test]
fn a_key_release_refuses_text() {
    let (mut tree, _id, keys, _typed) = focused_key_probe();
    match run(&mut tree, &key_op("a", Some("a"), KeyPhase::Up)) {
        AutomationReply::Err { code, .. } => assert_eq!(code, codes::BAD_ARGUMENT),
        other => panic!("expected BAD_ARGUMENT, got {other:?}"),
    }
    assert!(keys.get().is_empty(), "{:?}", keys.get());
}

/// Every named key resolves from the name its `Display` gives — the name
/// `get_shortcuts` reports a chord by — and from the spelled-out names for the
/// three that had none (spec I.3: `insert`, `f13`..`f24`, `contextmenu`).
#[test]
fn every_named_key_resolves_from_its_display_name() {
    let named = [
        Key::Space,
        Key::Enter,
        Key::Escape,
        Key::Tab,
        Key::Backspace,
        Key::Delete,
        Key::Insert,
        Key::ArrowUp,
        Key::ArrowDown,
        Key::ArrowLeft,
        Key::ArrowRight,
        Key::Home,
        Key::End,
        Key::PageUp,
        Key::PageDown,
        Key::A,
        Key::M,
        Key::Z,
        Key::F1,
        Key::F2,
        Key::F3,
        Key::F4,
        Key::F5,
        Key::F6,
        Key::F7,
        Key::F8,
        Key::F9,
        Key::F10,
        Key::F11,
        Key::F12,
        Key::F13,
        Key::F14,
        Key::F15,
        Key::F16,
        Key::F17,
        Key::F18,
        Key::F19,
        Key::F20,
        Key::F21,
        Key::F22,
        Key::F23,
        Key::F24,
        Key::CapsLock,
        Key::ContextMenu,
    ];
    let probe = Probe::new(accesskit::Role::Button, "B");
    let received = probe.received.clone();
    let (mut tree, id) = laid_out(probe);
    let spelled = [
        ("insert", Key::Insert),
        ("f13", Key::F13),
        ("f24", Key::F24),
        ("contextmenu", Key::ContextMenu),
    ];
    let names = named
        .iter()
        .map(|key| (key.to_string(), *key))
        .chain(spelled.iter().map(|(name, key)| (name.to_string(), *key)));
    for (name, key) in names {
        // Each key may move focus (Tab) or open nothing; refocus so every
        // press reaches the probe.
        tree.focus(id);
        let reply = run(&mut tree, &key_op(&name, None, KeyPhase::Press));
        assert!(reply.is_ok(), "{name:?} must resolve: {reply:?}");
        assert_eq!(
            received.get().last(),
            Some(&format!("named:{key}")),
            "{name:?} must reach the widget as {key:?}"
        );
    }
}

#[test]
fn inject_key_unknown_is_unknown_name() {
    let (mut tree, _id) = laid_out(Probe::new(accesskit::Role::Button, "B"));
    let mut ops = RecordingWindowOps::new();
    let reply = execute(
        &mut tree,
        &mut ops,
        &AutomationOp::InjectKey {
            key: "NopeKey".into(),
            text: None,
            phase: KeyPhase::Press,
            ctrl: false,
            shift: false,
            alt: false,
            meta: false,
            command: false,
        },
        &default_settle(),
    );
    assert!(matches!(reply, AutomationReply::Err { code, .. } if code == codes::UNKNOWN_NAME));
}

#[test]
fn settle_terminates_on_static_tree() {
    let (mut tree, _id) = laid_out(Probe::new(accesskit::Role::Button, "B"));
    let mut ops = RecordingWindowOps::new();
    let reply = execute(
        &mut tree,
        &mut ops,
        &AutomationOp::Settle,
        &default_settle(),
    );
    assert!(reply.is_ok(), "settle should not time out on a static tree");
}

#[test]
fn pull_announcements_captures_changes_and_dedups() {
    let label = Signal::new("Ready".to_string());
    let probe = Probe::new(accesskit::Role::Label, "Ready").live(accesskit::Live::Polite);
    // Reuse the probe's own label signal so we can mutate the announced text.
    let probe = Probe {
        label: label.clone(),
        ..probe
    };
    let (mut tree, _id) = laid_out(probe);
    let mut ops = RecordingWindowOps::new();

    // Prime: drain whatever the first sync produced.
    let _ = execute(
        &mut tree,
        &mut ops,
        &AutomationOp::PullAnnouncements { since_seq: 0 },
        &default_settle(),
    );
    let baseline = pull(&mut tree, &mut ops, 0)
        .last()
        .map(|a| a.seq)
        .unwrap_or(0);

    // Change the announced text → one new announcement.
    label.set("Saved".to_string());
    let _ = execute(
        &mut tree,
        &mut ops,
        &AutomationOp::Settle,
        &default_settle(),
    );
    let after_first = pull(&mut tree, &mut ops, baseline);
    assert_eq!(after_first.len(), 1, "one announcement after a change");
    assert_eq!(after_first[0].text, "Saved");
    let seq1 = after_first[0].seq;

    // No change → no new announcement (dedup).
    label.set("Saved".to_string());
    let _ = execute(
        &mut tree,
        &mut ops,
        &AutomationOp::Settle,
        &default_settle(),
    );
    assert!(
        pull(&mut tree, &mut ops, seq1).is_empty(),
        "identical text must not re-announce"
    );

    // New change → another announcement.
    label.set("Closed".to_string());
    let _ = execute(
        &mut tree,
        &mut ops,
        &AutomationOp::Settle,
        &default_settle(),
    );
    let after_second = pull(&mut tree, &mut ops, seq1);
    assert_eq!(after_second.len(), 1);
    assert_eq!(after_second[0].text, "Closed");
    let seq2 = after_second[0].seq;

    // Regression: clearing the live region then re-setting the SAME text must
    // re-announce (the cleared state must not leave a stale dedup entry).
    label.set(String::new());
    let _ = execute(
        &mut tree,
        &mut ops,
        &AutomationOp::Settle,
        &default_settle(),
    );
    assert!(
        pull(&mut tree, &mut ops, seq2).is_empty(),
        "empty text does not announce"
    );
    label.set("Closed".to_string());
    let _ = execute(
        &mut tree,
        &mut ops,
        &AutomationOp::Settle,
        &default_settle(),
    );
    let after_reappear = pull(&mut tree, &mut ops, seq2);
    assert_eq!(
        after_reappear.len(),
        1,
        "same text after a clear re-announces"
    );
    assert_eq!(after_reappear[0].text, "Closed");
}

fn pull(tree: &mut WidgetTree, ops: &mut RecordingWindowOps, since: u64) -> Vec<AnnouncementDto> {
    let reply = execute(
        tree,
        ops,
        &AutomationOp::PullAnnouncements { since_seq: since },
        &default_settle(),
    );
    let AutomationReply::Ok { data } = reply else {
        panic!("{reply:?}");
    };
    serde_json::from_value(data).unwrap()
}

/// A `Status` carrying its text as a value is silent on every platform: the
/// adapters announce a name, and a `Status` takes its name from its label. The
/// bridge used to report the value, so a probe waiting for that text passed
/// over a status nobody heard.
///
/// A second `Status`, named by its label, changes in the same step and is the
/// control: it is heard, so the silence of the first is the rule at work and
/// not a bridge that reports nothing.
#[test]
fn pull_announcements_leaves_out_a_status_no_platform_speaks() {
    let text = Signal::new(String::new());
    let silent = Probe::new(accesskit::Role::Status, "Statut")
        .value(text.clone())
        .live(accesskit::Live::Polite);
    let heard_probe = Probe::new(accesskit::Role::Status, "Prêt").live(accesskit::Live::Polite);
    let name = heard_probe.label.clone();
    let mut tree = WidgetTree::new();
    tree.add(silent);
    tree.add(heard_probe);
    tree.layout(SizeProposal::exact(400.0, 300.0));
    let mut ops = RecordingWindowOps::new();
    let baseline = pull(&mut tree, &mut ops, 0)
        .last()
        .map(|a| a.seq)
        .unwrap_or(0);

    text.set("Évènement enregistré".to_string());
    name.set("Enregistré".to_string());
    let _ = execute(
        &mut tree,
        &mut ops,
        &AutomationOp::Settle,
        &default_settle(),
    );
    let heard: Vec<String> = pull(&mut tree, &mut ops, baseline)
        .into_iter()
        .map(|a| a.text)
        .collect();
    assert_eq!(
        heard,
        vec!["Enregistré"],
        "a value is not a Status's name, so no adapter announces it; a label is"
    );
}

#[test]
fn wait_for_condition_succeeds_and_times_out() {
    let (mut tree, id) = laid_out(Probe::new(accesskit::Role::Button, "Wait"));
    let mut ops = RecordingWindowOps::new();

    // Already-true condition resolves immediately.
    let ok = execute(
        &mut tree,
        &mut ops,
        &AutomationOp::WaitForCondition {
            condition: WaitCondition::NodeExists {
                role: Some("Button".into()),
                label: None,
            },
        },
        &SettleSpec {
            settle_timeout_ms: 200,
            ..Default::default()
        },
    );
    assert!(ok.is_ok(), "{ok:?}");

    // Impossible condition times out.
    let timeout = execute(
        &mut tree,
        &mut ops,
        &AutomationOp::WaitForCondition {
            condition: WaitCondition::NodeValue {
                node: node_ref(id),
                expected: "never".into(),
            },
        },
        &SettleSpec {
            settle_timeout_ms: 80,
            ..Default::default()
        },
    );
    assert!(matches!(timeout, AutomationReply::Err { code, .. } if code == codes::WAIT_TIMEOUT));
}

// ---------------------------------------------------------------------------
// What the time-moving ops do, now that they all go through one door
// ---------------------------------------------------------------------------
//
// `AdvanceClock`, `Settle` and `WaitForCondition` are the three ops that move
// the clock, and each one changed behaviour when they were folded onto
// `WidgetTree::advance_time_with_ops`. Each change is named and asserted here,
// because none of them is visible from the ops' replies: a `Settle` that
// silently stopped ripening dwells, or a wait whose per-poll step doubled,
// still answers `Ok`.

/// A tooltip whose dwell is `delay`, hovered but not yet ripe.
///
/// The fixture for "something becomes true only after N ms of *simulated*
/// time". A dwell is the cheapest such thing the toolkit can reach: it needs
/// no animation registration, and it is one of the passes the folded
/// `advance_time` is claimed to run.
fn hovered_tooltip(delay: Duration) -> WidgetTree {
    let mut tree = WidgetTree::new();
    let anchor = tree.add(Probe::new(accesskit::Role::Button, "Anchor"));
    let tip = tree.add(Probe::new(accesskit::Role::Tooltip, "the tip"));
    tree.layout(SizeProposal::exact(400.0, 300.0));
    tree.attach_tooltip(anchor, tip, delay);
    tree.pointer_move(tree.bounds(anchor).center());
    assert!(
        tree.active_overlays().is_empty(),
        "the dwell has not run yet"
    );
    tree
}

/// `wait_for_condition` spends its budget as simulated time, one 16 ms frame
/// per poll — so a budget of N ms buys N ms of simulated time, not two N.
///
/// The pair of arms is the assertion. A condition that ripens strictly between
/// the two budgets is red if the per-poll advance moves at all: double it and
/// the short arm stops timing out, halve it and the long arm stops resolving.
/// The existing `wait_for_condition_succeeds_and_times_out` cannot see any of
/// that — its conditions are true immediately or never.
#[test]
fn a_wait_spends_its_budget_as_simulated_time_one_frame_per_poll() {
    // The dwell sits between the two budgets below, so which arm it lands in
    // is decided by how much simulated time a poll buys.
    let dwell = Duration::from_millis(128);
    let condition = WaitCondition::NodeExists {
        role: None,
        label: Some("the tip".into()),
    };

    let mut tree = hovered_tooltip(dwell);
    let mut ops = RecordingWindowOps::new();
    let resolved = execute(
        &mut tree,
        &mut ops,
        &AutomationOp::WaitForCondition {
            condition: condition.clone(),
        },
        &SettleSpec {
            settle_timeout_ms: 160,
            ..Default::default()
        },
    );
    assert!(
        resolved.is_ok(),
        "160 ms of budget must buy 160 ms of simulated time: {resolved:?}"
    );

    let mut tree = hovered_tooltip(dwell);
    let mut ops = RecordingWindowOps::new();
    let timed_out = execute(
        &mut tree,
        &mut ops,
        &AutomationOp::WaitForCondition { condition },
        &SettleSpec {
            settle_timeout_ms: 80,
            ..Default::default()
        },
    );
    assert!(
        matches!(&timed_out, AutomationReply::Err { code, .. } if code == codes::WAIT_TIMEOUT),
        "half the budget must buy half the simulated time: {timed_out:?}"
    );
}

/// A settle ripens what the clock owns — here a tooltip dwell — and moves the
/// simulated clock by exactly `clock_millis` plus one 16 ms step per animation
/// frame it ran.
///
/// Both halves are behaviour the fold introduced. The settle used to move the
/// clock through a door that reached the animation scheduler and nothing else,
/// so a dwell, a delayed overlay, a pointer-leave grace and a long press could
/// all sit unresolved through any number of settles; and the jump and the
/// frames used to be two calls, which advanced the clock twice.
#[test]
fn a_settle_ripens_a_dwell_and_advances_by_exactly_what_it_says() {
    // (a) the clock jump: it ripens the dwell, and it is the *whole* advance
    //     when nothing is animating.
    let jump = Duration::from_millis(200);
    let mut tree = hovered_tooltip(Duration::from_millis(128));
    let mut ops = RecordingWindowOps::new();
    let before = tree.simulated_now();
    let reply = execute(
        &mut tree,
        &mut ops,
        &AutomationOp::Settle,
        &SettleSpec {
            clock_millis: jump.as_millis() as u64,
            ..Default::default()
        },
    );
    assert!(reply.is_ok(), "{reply:?}");
    assert_eq!(
        tree.active_overlays().len(),
        1,
        "the settle's clock jump ran the dwell to term"
    );
    assert_eq!(
        tree.simulated_now().duration_since(before),
        jump,
        "nothing was animating, so the jump is the whole advance"
    );

    // (b) the animation frames: one 16 ms step each, on top of the jump.
    let frame = Duration::from_millis(16);
    let mut tree = WidgetTree::new();
    let owner = tree.add(Probe::new(accesskit::Role::Button, "Animated"));
    tree.layout(SizeProposal::exact(400.0, 300.0));
    let animated = Signal::<f32>::new_animated(0.0);
    tree.register_animated_signal(&animated, owner);
    let easing = tree.theme().motion.easing_standard;
    // Deliberately off a frame boundary, so how many frames it needs does not
    // turn on whether the scheduler retires an animation at `elapsed == d` or
    // at `elapsed > d`: 72 ms is done at the 80 ms tick either way. The
    // settle's own jump is the first 16 ms step — that is where a pending
    // `animate_to` is promoted and started — leaving four for the loop.
    let anim_frames = 4;
    animated.animate_to(1.0, frame * 4 + frame / 2, easing);

    let before = tree.simulated_now();
    let reply = execute(
        &mut tree,
        &mut ops,
        &AutomationOp::Settle,
        &SettleSpec {
            clock_millis: frame.as_millis() as u64,
            ..Default::default()
        },
    );
    assert!(reply.is_ok(), "{reply:?}");
    assert!(
        !tree.has_active_animations(),
        "the settle ran the animation out"
    );
    assert_eq!(
        tree.simulated_now().duration_since(before),
        frame + frame * anim_frames,
        "clock_millis plus one 16 ms step per animation frame"
    );
}

/// A clock jump runs over the caller's window sink.
///
/// The hazard the fold created: `AdvanceClock` used to move a scheduler and
/// nothing else, and now it recognizes gestures — so a long press that ripens
/// inside the jump runs its handler, and that handler may call
/// `ctx.open_window`. Dispatched standalone that is a panic on
/// `NoopWindowOps`, which is precisely why `advance_time_with_ops` exists.
/// Nothing else in the workspace exercises `AdvanceClock` at all.
#[test]
fn a_clock_jump_recognizes_a_long_press_over_the_callers_window_sink() {
    let probe = Probe::new(accesskit::Role::Button, "Hold me").opens_window_on_long_press();
    let (mut tree, _id) = laid_out(probe);
    let mut ops = RecordingWindowOps::new();

    // A finger/mouse goes down and stays down: nothing has been recognized,
    // and no further event will arrive to recognize it.
    let hold = tree.theme().input.gestures.mouse.long_press;
    tree.pointer_down_button(
        tree.bounds(_id).center(),
        teksilo_core::event::PointerButton::Primary,
    );
    assert!(ops.opened.is_empty(), "a press alone opens nothing");

    let reply = execute(
        &mut tree,
        &mut ops,
        &AutomationOp::AdvanceClock {
            millis: hold.as_millis() as u64,
        },
        &default_settle(),
    );
    assert!(reply.is_ok(), "{reply:?}");
    assert_eq!(
        ops.opened.len(),
        1,
        "the jump recognized the hold and its handler reached the window sink"
    );
    assert_eq!(ops.opened[0].string_id.as_deref(), Some("probe-child"));

    // …and the op gave the input timeline back. Advancing the clock freezes it
    // — that is what makes the jump deterministic — and on a live attached
    // window a timeline left frozen never measures another gesture.
    assert_wall_clock_resumed(&mut tree);
}

/// The reading of a tree's input timeline moves with the wall clock again.
///
/// A frozen timeline answers the same instant however long you wait, so a real
/// window's every later keystroke, tap and hold is stamped one moment.
fn assert_wall_clock_resumed(tree: &mut WidgetTree) {
    let a = tree.input_now();
    std::thread::sleep(Duration::from_millis(5));
    let b = tree.input_now();
    assert!(
        b > a,
        "the input timeline is still frozen at {a:?} after 5 ms of real time"
    );
}

/// `run_settle` is `pub` and is called directly by the headless tree-thread and
/// the live bridge, not only through [`execute`] — so it hands the input
/// timeline back itself.
#[test]
fn a_settle_called_directly_hands_the_input_timeline_back() {
    let (mut tree, _id) = laid_out(Probe::new(accesskit::Role::Button, "Direct"));
    let mut ops = RecordingWindowOps::new();
    let timed_out = crate::run_settle(
        &mut tree,
        &mut ops,
        &SettleSpec {
            clock_millis: 100,
            ..Default::default()
        },
    );
    assert!(timed_out.is_none(), "{timed_out:?}");
    assert_wall_clock_resumed(&mut tree);
}

/// …and the *animation* clock too: an animation still in flight when the op
/// returns goes on running on the window's own frames.
///
/// The two ways the axis can be wrong are both fatal to a live attached app,
/// and each is what the other's fix looks like from the wrong side. Left on
/// the simulated clock, an attached app's animations only ever move when an
/// op advances them — every transition on screen freezes between operations.
/// Handed back without rebasing what the scheduler stored, the first real
/// frame measures each animation from a start on the abandoned axis and
/// completes it outright.
#[test]
fn an_animation_goes_on_running_after_an_op_returns() {
    let mut tree = WidgetTree::new();
    let owner = tree.add(Probe::new(accesskit::Role::Button, "Animated"));
    tree.layout(SizeProposal::exact(400.0, 300.0));

    // The tree spends real time alive before anything simulates it, and more
    // of it than the op will advance. That is the *live* condition, and it is
    // what separates the two failures: with the wall clock ahead of the
    // simulated one, an un-rebased hand-back hands the animation an elapsed
    // time longer than its whole duration.
    std::thread::sleep(Duration::from_millis(300));

    let animated = Signal::<f32>::new_animated(0.0);
    tree.register_animated_signal(&animated, owner);
    // The theme's own easing, so this asserts nothing about the shape of the
    // curve — only that the animation is somewhere in the middle of it, keeps
    // moving, and is not retired.
    let easing = tree.theme().motion.easing_standard;
    animated.animate_to(1.0, Duration::from_millis(400), easing);

    // `AdvanceClock` runs no settle, so the 100 ms it reports is the whole
    // advance: a quarter of the way in, with the animation still live.
    let mut ops = RecordingWindowOps::new();
    let reply = execute(
        &mut tree,
        &mut ops,
        &AutomationOp::AdvanceClock { millis: 100 },
        &default_settle(),
    );
    assert!(reply.is_ok(), "{reply:?}");
    let at_reply = animated.get();
    assert!(
        at_reply > 0.0 && at_reply < 0.9,
        "100 ms of 400 leaves it part-way: {at_reply}"
    );
    assert!(
        tree.has_active_animations(),
        "100 ms of 400 does not retire it"
    );

    // The op has returned and the window is painting its own frames again.
    std::thread::sleep(Duration::from_millis(100));
    tree.layout(SizeProposal::exact(400.0, 300.0));
    let after = animated.get();
    assert!(
        after > at_reply + 0.02,
        "frozen: 100 ms of real frames moved it from {at_reply} to {after}"
    );
    assert!(
        tree.has_active_animations(),
        "snapped to its end: 100 ms of a 400 ms animation retired it ({at_reply} -> {after})"
    );
}

#[test]
fn recording_window_ops_captures_open_without_panic() {
    let probe = Probe::new(accesskit::Role::Button, "New Window").opens_window();
    let (mut tree, id) = laid_out(probe);
    let mut ops = RecordingWindowOps::new();
    let reply = execute(
        &mut tree,
        &mut ops,
        &AutomationOp::InvokeAction {
            node: node_ref(id),
            action: "click".into(),
        },
        &default_settle(),
    );
    assert!(reply.is_ok(), "{reply:?}");
    assert_eq!(
        ops.opened.len(),
        1,
        "open_window must be recorded, not panic"
    );
    assert_eq!(ops.opened[0].title, "probe child");
    assert_eq!(ops.opened[0].string_id.as_deref(), Some("probe-child"));
}

// ---------------------------------------------------------------------------
// Synthetic input must carry the caller's `WindowOps`
// ---------------------------------------------------------------------------
//
// The regression: `InjectPointer`/`InjectKey`/`TypeText`/`DragNode` went through
// `WidgetTree`'s test API, which dispatches with a `NoopWindowOps` — whose
// `open_window` *panics*. Against a live app the executor is handed the real
// ops and threw them away, so an injected click or keystroke on any command
// that opens a window killed the whole application. The AT-action path above
// never had the bug; these two are its synthetic-input counterparts.
//
// `RecordingWindowOps` is what makes the failure legible here: with the bug, the
// panic came from `NoopWindowOps` deep inside the tree; without it, the request
// lands in `ops.opened` where it can be asserted.

#[test]
fn an_injected_click_reaches_the_callers_window_ops() {
    let probe = Probe::new(accesskit::Role::Button, "New Window").opens_window();
    let (mut tree, id) = laid_out(probe);
    let bounds = tree.bounds(id);
    let mut ops = RecordingWindowOps::new();

    let reply = execute(
        &mut tree,
        &mut ops,
        &AutomationOp::InjectPointer {
            node: None,
            x: Some(bounds.center().x),
            y: Some(bounds.center().y),
            source: None,
            action: PointerAction::Click,
            button: Default::default(),
            kind: PointerKindDto::Mouse,
            pointer_id: None,
            pressure: None,
            tilt: None,
            ctrl: false,
            shift: false,
            alt: false,
            meta: false,
            command: false,
        },
        &default_settle(),
    );

    assert!(reply.is_ok(), "{reply:?}");
    assert_eq!(
        ops.opened.len(),
        1,
        "a synthetic click must reach the caller's WindowOps, not a NoopWindowOps"
    );
    assert_eq!(ops.opened[0].string_id.as_deref(), Some("probe-child"));
}

#[test]
fn an_injected_key_reaches_the_callers_window_ops() {
    // `Probe` is focusable by default, which key routing needs.
    let probe = Probe::new(accesskit::Role::Button, "New Window").opens_window();
    let (mut tree, id) = laid_out(probe);
    let mut ops = RecordingWindowOps::new();
    // Key events route by focus, so focus the probe first — through the
    // executor, so this exercises the real op sequence a probe script uses.
    let focused = execute(
        &mut tree,
        &mut ops,
        &AutomationOp::FocusNode { node: node_ref(id) },
        &default_settle(),
    );
    assert!(focused.is_ok(), "{focused:?}");

    let reply = execute(
        &mut tree,
        &mut ops,
        &AutomationOp::InjectKey {
            key: "n".into(),
            text: None,
            phase: KeyPhase::Press,
            ctrl: true,
            shift: true,
            alt: false,
            meta: false,
            command: false,
        },
        &default_settle(),
    );

    assert!(reply.is_ok(), "{reply:?}");
    assert_eq!(
        ops.opened.len(),
        1,
        "an injected keystroke must reach the caller's WindowOps, not a NoopWindowOps"
    );
    assert_eq!(ops.opened[0].string_id.as_deref(), Some("probe-child"));
}

#[test]
fn list_live_regions_finds_polite_node() {
    let probe = Probe::new(accesskit::Role::Label, "Status").live(accesskit::Live::Polite);
    let (mut tree, id) = laid_out(probe);
    let mut ops = RecordingWindowOps::new();
    let reply = execute(
        &mut tree,
        &mut ops,
        &AutomationOp::ListLiveRegions,
        &default_settle(),
    );
    let AutomationReply::Ok { data } = reply else {
        panic!("{reply:?}");
    };
    let regions: Vec<SemanticNode> = serde_json::from_value(data).unwrap();
    assert!(regions.iter().any(|n| n.id == node_ref(id)));
    assert_eq!(regions[0].live.as_deref(), Some("polite"));
}

/// Only the regions a platform adapter walks. The framework's two announcer
/// nodes are always in the tree and hidden while idle, and a region an
/// application hid is no region either; listing them told a caller that
/// something could speak when nothing could.
#[test]
fn list_live_regions_leaves_out_what_no_reader_reaches() {
    let mut tree = WidgetTree::new();
    let shown = tree.add(Probe::new(accesskit::Role::Status, "Prêt").live(accesskit::Live::Polite));
    let hidden = tree.add(
        Probe::new(accesskit::Role::Status, "Caché")
            .live(accesskit::Live::Polite)
            .access_hidden(true),
    );
    tree.layout(SizeProposal::exact(400.0, 300.0));
    let mut ops = RecordingWindowOps::new();
    let reply = execute(
        &mut tree,
        &mut ops,
        &AutomationOp::ListLiveRegions,
        &default_settle(),
    );
    let AutomationReply::Ok { data } = reply else {
        panic!("{reply:?}");
    };
    let regions: Vec<SemanticNode> = serde_json::from_value(data).unwrap();
    let ids: Vec<u64> = regions.iter().map(|n| n.id).collect();
    assert_eq!(
        ids,
        vec![node_ref(shown)],
        "only the region a reader can reach; the hidden one is {}",
        node_ref(hidden)
    );
}

#[test]
fn get_overlays_empty_on_plain_tree() {
    let (mut tree, _id) = laid_out(Probe::new(accesskit::Role::Button, "B"));
    let mut ops = RecordingWindowOps::new();
    let reply = execute(
        &mut tree,
        &mut ops,
        &AutomationOp::GetOverlays,
        &default_settle(),
    );
    let AutomationReply::Ok { data } = reply else {
        panic!("{reply:?}");
    };
    assert_eq!(data["count"].as_u64(), Some(0));
}

#[test]
fn list_windows_and_screenshot_defer_to_host() {
    let (mut tree, _id) = laid_out(Probe::new(accesskit::Role::Button, "B"));
    let mut ops = RecordingWindowOps::new();
    for op in [
        AutomationOp::ListWindows,
        AutomationOp::Screenshot { node: None },
    ] {
        let reply = execute(&mut tree, &mut ops, &op, &default_settle());
        assert!(
            matches!(reply, AutomationReply::Err { ref code, .. } if code == codes::HOST_REQUIRED),
            "{op:?} -> {reply:?}"
        );
    }
}

#[test]
fn dto_round_trips_through_json() {
    // The socket protocol depends on every op + reply round-tripping.
    let req = AutomationRequest {
        window_id: Some(7),
        op: AutomationOp::SetValue {
            node: 42,
            value: "x".into(),
        },
        settle: SettleSpec::default(),
    };
    let json = serde_json::to_string(&req).unwrap();
    let back: AutomationRequest = serde_json::from_str(&json).unwrap();
    assert_eq!(back.window_id, Some(7));
    assert_eq!(back.op, req.op);

    let reply = AutomationReply::ok(serde_json::json!({"k": 1}));
    let s = serde_json::to_string(&reply).unwrap();
    let back: AutomationReply = serde_json::from_str(&s).unwrap();
    assert_eq!(back, reply);
}

// ---------------------------------------------------------------------------
// Right-click / context menus
// ---------------------------------------------------------------------------

/// Run `GetOverlays` and return the active-overlay count.
fn overlay_count(tree: &mut WidgetTree, ops: &mut RecordingWindowOps) -> u64 {
    let reply = execute(tree, ops, &AutomationOp::GetOverlays, &default_settle());
    let AutomationReply::Ok { data } = reply else {
        panic!("get_overlays: {reply:?}");
    };
    data["count"].as_u64().expect("count field")
}

#[test]
fn right_click_opens_the_context_menu_factory() {
    let (mut tree, id) = laid_out(Probe::new(accesskit::Role::Button, "Row").with_context_menu());
    let mut ops = RecordingWindowOps::new();

    assert_eq!(overlay_count(&mut tree, &mut ops), 0, "no overlay before");

    let reply = execute(
        &mut tree,
        &mut ops,
        &AutomationOp::RightClick { node: node_ref(id) },
        &default_settle(),
    );
    assert!(reply.is_ok(), "right_click ok: {reply:?}");

    assert_eq!(
        overlay_count(&mut tree, &mut ops),
        1,
        "context menu overlay opened by right_click"
    );
    assert_valid(&mut tree);

    // The mounted menu is visible in the AT snapshot.
    let found = execute(
        &mut tree,
        &mut ops,
        &AutomationOp::FindNode {
            role: Some("Menu".into()),
            label: None,
            language: None,
        },
        &default_settle(),
    );
    let AutomationReply::Ok { data } = found else {
        panic!("{found:?}");
    };
    assert!(data["node"].as_u64().is_some(), "menu node found: {data}");
}

#[test]
fn right_click_on_missing_node_is_not_found() {
    let (mut tree, _id) = laid_out(Probe::new(accesskit::Role::Button, "Row").with_context_menu());
    let mut ops = RecordingWindowOps::new();
    let reply = execute(
        &mut tree,
        &mut ops,
        &AutomationOp::RightClick { node: 999_999 },
        &default_settle(),
    );
    assert!(
        matches!(reply, AutomationReply::Err { ref code, .. } if code == codes::NOT_FOUND),
        "expected NOT_FOUND, got {reply:?}"
    );
}

#[test]
fn show_context_menu_action_opens_the_factory_menu() {
    // The framework a11y route: `invoke_action(node, "show_context_menu")` on a
    // widget that wires its menu via `.context_menu(..)` (and does NOT handle the
    // AT action itself) now opens the menu — it used to be a silent no-op.
    let (mut tree, id) = laid_out(Probe::new(accesskit::Role::Button, "Row").with_context_menu());
    let mut ops = RecordingWindowOps::new();

    let reply = execute(
        &mut tree,
        &mut ops,
        &AutomationOp::InvokeAction {
            node: node_ref(id),
            action: "show_context_menu".into(),
        },
        &default_settle(),
    );
    assert!(reply.is_ok(), "invoke show_context_menu ok: {reply:?}");
    assert_eq!(
        overlay_count(&mut tree, &mut ops),
        1,
        "show_context_menu AT action opened the factory menu"
    );
}

#[test]
fn show_context_menu_prefers_the_widgets_own_handler() {
    // A widget that explicitly handles `Action::ShowContextMenu` wins over the
    // factory fallback: its handler fires and NO factory overlay is mounted.
    let probe = Probe::new(accesskit::Role::Button, "Row")
        .with_context_menu()
        .handling_show_context_menu();
    let clicks = probe.clicks.clone();
    let mut tree = WidgetTree::new();
    let id = tree.add(probe);
    tree.layout(SizeProposal::exact(400.0, 300.0));
    let mut ops = RecordingWindowOps::new();

    let reply = execute(
        &mut tree,
        &mut ops,
        &AutomationOp::InvokeAction {
            node: node_ref(id),
            action: "show_context_menu".into(),
        },
        &default_settle(),
    );
    assert!(reply.is_ok(), "{reply:?}");
    assert_eq!(clicks.get(), 1, "the widget's own handler fired");
    assert_eq!(
        overlay_count(&mut tree, &mut ops),
        0,
        "handler consumed the action — factory fallback skipped"
    );
}

#[test]
fn tool_catalog_has_36_entries() {
    assert_eq!(crate::mcp_schema::TOOL_COUNT, 36);
    // Names are unique.
    let mut names: Vec<&str> = crate::mcp_schema::TOOL_CATALOG
        .iter()
        .map(|t| t.name)
        .collect();
    names.sort_unstable();
    let unique = {
        let mut n = names.clone();
        n.dedup();
        n.len()
    };
    assert_eq!(unique, names.len(), "tool names must be unique");
}

// ===========================================================================
// P36 — touch, pen, pinch, fling and the pointer queries
// ===========================================================================

// ---------------------------------------------------------------------------
// Fixtures
// ---------------------------------------------------------------------------

/// A leaf that fills whatever it is proposed and emits an AT node, so a test
/// can both press it by coordinate and name it by `find_node`.
///
/// Everything it observes goes into one ordered log, because the ops under test
/// are *sequences*: "both fingers landed before either moved" is a statement
/// about order, and a set of counters cannot make it.
#[derive(Debug)]
struct InputProbe {
    label: &'static str,
    log: Signal<Vec<String>>,
    /// Open a window from `on_long_press` — the witness that a touch op keeps
    /// the caller's real `WindowOps` (see `an_injected_touch_reaches_the_
    /// callers_window_ops`).
    opens_window_on_long_press: bool,
    /// Take every contact (`MultiContact::All`) rather than the first, so a
    /// second finger, or a pen over a finger, reaches the log at all.
    all_contacts: bool,
}

impl InputProbe {
    fn new(label: &'static str) -> Self {
        Self {
            label,
            log: Signal::new(Vec::new()),
            opens_window_on_long_press: false,
            all_contacts: false,
        }
    }
    fn opening_a_window_on_long_press(mut self) -> Self {
        self.opens_window_on_long_press = true;
        self
    }
    fn taking_every_contact(mut self) -> Self {
        self.all_contacts = true;
        self
    }
    fn log(&self) -> Signal<Vec<String>> {
        self.log.clone()
    }
}

/// The held buttons as initials, `P` `S` `M` `B` `F` in that order, or `-` for
/// none. Initials rather than `Debug`, which prints the raw bit field.
fn buttons_tag(mask: teksilo_core::event::ButtonMask) -> String {
    use teksilo_core::event::PointerButton as B;
    let tag: String = [
        (B::Primary, 'P'),
        (B::Secondary, 'S'),
        (B::Middle, 'M'),
        (B::Back, 'B'),
        (B::Forward, 'F'),
    ]
    .into_iter()
    .filter(|(button, _)| mask.contains(*button))
    .map(|(_, initial)| initial)
    .collect();
    if tag.is_empty() { "-".to_string() } else { tag }
}

/// Push one line onto a probe's log. A free fn so every handler records through
/// one door and the log's shape is decided in one place.
fn record(log: &Signal<Vec<String>>, line: String) {
    let mut v = log.get();
    v.push(line);
    log.set(v);
}

impl Widget for InputProbe {
    fn build(&mut self, ctx: &mut BuildContext) -> Vec<WidgetId> {
        let pointer_log = self.log.clone();
        let scroll_log = self.log.clone();
        let cancel_log = self.log.clone();
        let press_log = self.log.clone();
        let opens = self.opens_window_on_long_press;
        let handlers = HandlerSet::new()
            .on_pointer_event(move |event, ctx| {
                let phase = match event {
                    WidgetEvent::PointerDown { .. } => "down",
                    WidgetEvent::PointerMove { .. } => "move",
                    WidgetEvent::PointerUp { .. } => "up",
                    _ => return EventResponse::Ignored,
                };
                let p = ctx.pointer();
                let kind = match p.kind {
                    teksilo_tokens::PointerKind::Touch => "touch",
                    teksilo_tokens::PointerKind::Pen(_) => "pen",
                    _ => "mouse",
                };
                // `phase:kind:id:pressure:tilt:buttons:primary:position:stamp`,
                // in that order and with the timestamp last, so a reader that
                // only wants the first three fields can split on ':' and index.
                let position = match event {
                    WidgetEvent::PointerDown { position, .. }
                    | WidgetEvent::PointerMove { position, .. }
                    | WidgetEvent::PointerUp { position, .. } => *position,
                    _ => unreachable!("filtered above"),
                };
                record(
                    &pointer_log,
                    format!(
                        "{phase}:{kind}:id{}:p{}:t{}:b{}:{}:at{},{}:n{}",
                        p.id.get(),
                        p.axes
                            .pressure
                            .map(|v| format!("{v:.2}"))
                            .unwrap_or_else(|| "-".into()),
                        p.axes
                            .tilt
                            .map(|(x, y)| format!("{x:.1}/{y:.1}"))
                            .unwrap_or_else(|| "-".into()),
                        buttons_tag(p.buttons),
                        if p.primary { "primary" } else { "secondary" },
                        position.x,
                        position.y,
                        p.time.as_duration().as_nanos(),
                    ),
                );
                EventResponse::Ignored
            })
            .on_scroll(move |event, ctx| {
                // `scroll:source:delta`, the delta as `lines` or `pixels`.
                let delta = match event {
                    WidgetEvent::Scroll {
                        delta: ScrollDelta::Lines { .. },
                        ..
                    } => "lines",
                    _ => "pixels",
                };
                record(
                    &scroll_log,
                    format!("scroll:{:?}:{delta}", ctx.scroll_source()),
                );
                EventResponse::Handled
            })
            .on_pointer_cancel(move |_pointer, reason, _ctx| {
                record(&cancel_log, format!("cancel:{reason:?}"));
            })
            .on_long_press(move |_e: &TapEvent, ctx| {
                record(&press_log, "long_press".to_string());
                if opens {
                    ctx.open_window(probe_child_window());
                }
            });
        let handlers = if self.all_contacts {
            handlers.multi_contact(teksilo_core::MultiContact::All)
        } else {
            handlers
        };
        ctx.apply_self_handlers(handlers);
        Vec::new()
    }

    fn layout_response(&self, proposal: SizeProposal, _ctx: &LayoutContext) -> LayoutResponse {
        proposal.resolve(0.0, 0.0).into()
    }

    fn accessibility(&self, builder: &mut teksilo_core::AccessNodeBuilder) {
        builder.set_role(accesskit::Role::Button);
        builder.set_name(self.label.to_string());
        builder.add_action(accesskit::Action::Click);
    }
}

/// A leaf that fills its proposal and installs nothing at all — what a press
/// lands on in the arbitration fixture. Restated here (rather than reached for)
/// for the same reason `teksilo-core`'s own `tests/it/common.rs` restates it:
/// `teksilo_core::test_widgets` is `pub(crate)`, and a seam reachable only by
/// widening visibility is the wrong seam.
#[derive(Debug, Default)]
struct Leaf;

impl Widget for Leaf {
    fn layout_response(&self, proposal: SizeProposal, _ctx: &LayoutContext) -> LayoutResponse {
        proposal.resolve(0.0, 0.0).into()
    }
}

/// A container that places every child over its own whole bounds, so a press
/// hits the leaf *and* is on every ancestor's path with no geometry standing
/// between them to explain a result away.
#[derive(Debug, Default)]
struct Stack {
    children: Vec<WidgetId>,
}

impl Stack {
    fn new() -> Self {
        Self::default()
    }

    fn child(mut self, c: impl teksilo_core::IntoTeksiChild) -> Self {
        match teksilo_core::IntoTeksiChild::into_pending(c) {
            teksilo_core::PendingChild::Id(id) => self.children.push(id),
            teksilo_core::PendingChild::Deferred(_) => unreachable!("Stack takes ids"),
        }
        self
    }
}

impl Widget for Stack {
    fn layout_response(&self, proposal: SizeProposal, _ctx: &LayoutContext) -> LayoutResponse {
        proposal.resolve(0.0, 0.0).into()
    }
    fn place_children(
        &self,
        bounds: teksilo_canvas::Rect,
        _proposal: SizeProposal,
        children: &mut [WidgetPlacement],
        _ctx: &LayoutContext,
    ) {
        for child in children.iter_mut() {
            child.origin = bounds.origin();
            child.size = bounds.size();
        }
    }
    fn children(&self) -> Vec<WidgetId> {
        self.children.clone()
    }
}

fn laid_out_probe(probe: InputProbe) -> (WidgetTree, WidgetId, Signal<Vec<String>>) {
    let log = probe.log();
    let mut tree = WidgetTree::new();
    let id = tree.add(probe);
    tree.layout(SizeProposal::exact(400.0, 300.0));
    (tree, id, log)
}

fn run(tree: &mut WidgetTree, op: &AutomationOp) -> AutomationReply {
    let mut ops = RecordingWindowOps::new();
    execute(tree, &mut ops, op, &default_settle())
}

// ---------------------------------------------------------------------------
// The two no-regression pins A21 names for the pre-existing ops
// ---------------------------------------------------------------------------

#[test]
fn scroll_injects_a_programmatic_sample() {
    // A21: "`Scroll` injects a `ScrollSource::Programmatic` sample". The half a
    // handler can see is the source itself — this is the test that reddens if
    // the op goes back to lowering a bare `WidgetEvent::scroll`, whose snapshot
    // hardcodes `Wheel`.
    let (mut tree, id, log) = laid_out_probe(InputProbe::new("probe"));
    let reply = run(
        &mut tree,
        &AutomationOp::Scroll {
            at: None,
            lines: false,
            node: node_ref(id),
            dx: 0.0,
            dy: -40.0,
            ctrl: false,
            shift: false,
            alt: false,
            meta: false,
            command: false,
        },
    );
    assert!(reply.is_ok(), "scroll ok: {reply:?}");
    assert!(
        log.get().iter().any(|l| l == "scroll:Programmatic:pixels"),
        "an automation scroll must reach the handler as Programmatic: {:?}",
        log.get()
    );
}

#[test]
fn a_programmatic_scroll_bubbles_and_no_pan_claimant_competes_for_it() {
    // The other half of A21's clause: "…that no pan claimant competes for".
    //
    // What it can and cannot catch. `ScrollDelivery::for_source` sends only
    // `TouchPan` down the claimant chain, so `Wheel` and `Programmatic` route
    // identically — this test does NOT redden if the source regresses to
    // `Wheel` (`scroll_injects_a_programmatic_sample` above is the test that
    // does). It reddens if the op ever synthesises a *pan*: the probe is not a
    // claimant, so under `ClaimantChain` the walk would skip it entirely and
    // reach only the scroller above it.
    let mut tree = WidgetTree::new();
    let probe = InputProbe::new("probe");
    let log = probe.log();
    let inner = tree.add(probe);
    let scroller = tree.add(
        Stack::new()
            .child(inner)
            .pan_claim(teksilo_core::PanClaim::vertical()),
    );
    tree.layout(SizeProposal::exact(400.0, 300.0));
    let _ = scroller;

    let reply = run(
        &mut tree,
        &AutomationOp::Scroll {
            at: None,
            lines: false,
            node: node_ref(inner),
            dx: 0.0,
            dy: -40.0,
            ctrl: false,
            shift: false,
            alt: false,
            meta: false,
            command: false,
        },
    );
    assert!(reply.is_ok(), "scroll ok: {reply:?}");
    assert!(
        log.get().iter().any(|l| l.starts_with("scroll:")),
        "a scroll under a pan claimant must still bubble to the widget it was \
         aimed at: {:?}",
        log.get()
    );
}

#[test]
fn drag_node_injects_a_mouse_pointer() {
    // A21: "`DragNode` injects a mouse pointer". A drag is the one op with no
    // `kind` argument, so nothing about the call says which device it is; the
    // guarantee is that it stays the indirect precise one, which is what
    // decides its slop, its hover and whether an ancestor's pan claim is
    // enrolled at all.
    let (mut tree, id, log) = laid_out_probe(InputProbe::new("probe"));
    let reply = run(
        &mut tree,
        &AutomationOp::DragNode {
            node: node_ref(id),
            to_node: None,
            to_x: Some(300.0),
            to_y: Some(250.0),
        },
    );
    assert!(reply.is_ok(), "drag ok: {reply:?}");
    let seen = log.get();
    let kinds: Vec<&str> = seen
        .iter()
        .filter(|l| l.contains(':'))
        .filter_map(|l| l.split(':').nth(1))
        .collect();
    assert!(
        !kinds.is_empty(),
        "the drag reached no pointer handler: {seen:?}"
    );
    assert!(
        kinds.iter().all(|k| *k == "mouse"),
        "every sample a drag_node injects must be a mouse: {seen:?}"
    );
    // And the shape stays three events — down, one intermediate move, up. A
    // latch threshold is evaluated per sample, so the sample count is itself
    // observable behaviour.
    let phases: Vec<&str> = seen
        .iter()
        .filter_map(|l| l.split(':').next())
        .filter(|p| matches!(*p, "down" | "move" | "up"))
        .collect();
    assert_eq!(phases, vec!["down", "move", "up"], "drag shape: {seen:?}");
}

// ---------------------------------------------------------------------------
// The documented arbitration answer, reproduced through the DTO surface
// ---------------------------------------------------------------------------

/// One row of the generated arbitration-matrix table in
/// `docs/events-and-gestures.md`, parsed back out of the documentation.
#[derive(Debug)]
struct DocumentedRow {
    /// The `TouchAction` the press must freeze, by name.
    frozen: String,
    /// Every competitor at the press: fixture name, role, state.
    members: Vec<(String, String, String)>,
    /// The movement, as `(dx, dy, winner-or-None)` after each step.
    steps: Vec<(f32, f32, Option<String>)>,
}

/// Read one row of the matrix out of the documentation.
///
/// **Why the documentation and not the numbers.** The arbitration answer is
/// `teksilo-core`'s to decide and `crates/teksilo-core/tests/it/arbitration_matrix.rs`
/// is where it is pinned; that file also renders the table below into
/// `docs/events-and-gestures.md` and fails when the two drift. What is *this*
/// crate's to prove is that the automation surface reports the decision
/// faithfully — that a scripted gesture can see the frozen action, the member
/// list and the winner at all, and sees the same ones the framework decided.
/// Restating the numbers here would make a second copy of the proof that could
/// go stale silently; reading them makes the documentation the single source
/// and this test a check on the plumbing, which is the part P36 owns.
fn documented_row(scenario: &str, pointer: &str) -> DocumentedRow {
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/events-and-gestures.md");
    let doc = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
    let want = format!("| {scenario} | {pointer} | ");
    let line = doc
        .lines()
        .find(|l| l.starts_with(&want))
        .unwrap_or_else(|| {
            panic!(
                "no row '{scenario} · {pointer}' in the generated arbitration matrix in {}",
                path.display()
            )
        });
    let cells: Vec<&str> = line.split('|').map(str::trim).collect();
    // ["", scenario, pointer, frozen, members, movement, losers, note, ""]
    assert!(
        cells.len() > 5,
        "the matrix row has fewer columns than the table declares: {line}"
    );
    let unquote = |s: &str| s.trim().trim_matches('`').to_string();

    let frozen = unquote(cells[3]);

    let members = if cells[4] == "—" {
        Vec::new()
    } else {
        cells[4]
            .split(", ")
            .map(|m| {
                let (name, rest) = m.split_once(' ').unwrap_or_else(|| {
                    panic!("cannot read member {m:?} out of the documented row")
                });
                let (role, state) = rest.split_once('/').unwrap_or_else(|| {
                    panic!("cannot read role/state out of the documented member {m:?}")
                });
                (
                    unquote(name),
                    role.trim().to_string(),
                    state.trim().to_string(),
                )
            })
            .collect()
    };

    let steps = cells[5]
        .split("; ")
        .map(|step| {
            let (offset, winner) = step
                .split_once('→')
                .unwrap_or_else(|| panic!("cannot read a movement step out of {step:?}"));
            let offset = offset.trim().trim_start_matches('(').trim_end_matches(')');
            let (dx, dy) = offset
                .split_once(',')
                .unwrap_or_else(|| panic!("cannot read an offset out of {offset:?}"));
            let num = |s: &str| {
                s.trim()
                    .trim_start_matches('+')
                    .parse::<f32>()
                    .unwrap_or_else(|e| panic!("cannot read {s:?} as a number: {e}"))
            };
            let winner = winner.trim();
            (num(dx), num(dy), (winner != "—").then(|| unquote(winner)))
        })
        .collect();

    DocumentedRow {
        frozen,
        members,
        steps,
    }
}

#[test]
fn a_scripted_touch_sequence_reproduces_the_documented_arbitration_row() {
    let row = documented_row("list row", "touch");

    // A parser that silently read nothing would make every assertion below
    // vacuous, so the row's own shape is checked first: it must bracket a
    // threshold (a step that decides nothing and a later one that decides), and
    // it must have named competitors for the reported member list to be
    // compared against.
    assert!(
        row.steps.len() >= 2,
        "the documented row must bracket a threshold: {row:?}"
    );
    assert!(
        row.steps.iter().any(|(_, _, w)| w.is_none())
            && row.steps.iter().any(|(_, _, w)| w.is_some()),
        "the documented row must have a step before and a step after the latch: {row:?}"
    );
    assert!(
        row.members.len() >= 2,
        "the documented row must name competitors: {row:?}"
    );

    // The fixture the row is written against: `Scenario::ListRow` in
    // `crates/teksilo-core/tests/it/arbitration_matrix.rs` — a reorderable row's
    // own drag inside a vertical scroller's pan claim, restated here the way
    // that file restates a widget's shape, and named the same way so the
    // documented names resolve.
    let mut tree = WidgetTree::new();
    // Compact is the density the touch programme's no-regression criterion is
    // stated at; the row is generated at it too.
    tree.set_density(teksilo_tokens::TargetDensity::Compact);
    let leaf = tree.add(Leaf);
    let row_id = tree.add(
        Stack::new()
            .child(leaf)
            .on_tap(|_e: &TapEvent, _c| {})
            .on_drag(|_p, _c| {}),
    );
    let scroller = tree.add(
        Stack::new()
            .child(row_id)
            .pan_claim(teksilo_core::PanClaim::vertical()),
    );
    tree.layout(SizeProposal::exact(400.0, 300.0));
    let names: Vec<(&str, WidgetId)> =
        vec![("leaf", leaf), ("row", row_id), ("scroller", scroller)];
    let name_of = |node: NodeRef| -> String {
        names
            .iter()
            .find(|(_, id)| node_ref(*id) == node)
            .map(|(n, _)| (*n).to_string())
            .unwrap_or_else(|| format!("<unknown node {node}>"))
    };

    let press = tree.bounds(scroller).center();
    let mut steps = vec![TouchStep {
        node: None,
        contact: 0,
        phase: TouchPhaseDto::Down,
        x: Some(press.x),
        y: Some(press.y),
        source: None,
        advance_ms: 0,
    }];
    for (dx, dy, _) in &row.steps {
        steps.push(TouchStep {
            node: None,
            contact: 0,
            phase: TouchPhaseDto::Move,
            x: Some(press.x + dx),
            y: Some(press.y + dy),
            source: None,
            advance_ms: 0,
        });
    }

    let reply = run(&mut tree, &AutomationOp::InjectTouchSequence { steps });
    let AutomationReply::Ok { data } = reply else {
        panic!("the touch sequence failed: {reply:?}");
    };
    let report: TouchSequenceReport =
        serde_json::from_value(data).expect("the reply is a TouchSequenceReport");

    // Step 0 is the press: it carries the frozen action and the member list.
    let at_press = report.steps[0]
        .pointer
        .as_ref()
        .expect("the contact is live right after its own down");
    assert_eq!(
        at_press.touch_action, row.frozen,
        "the frozen touch action the wire reports must be the documented one"
    );
    let reported: Vec<(String, String, String)> = at_press
        .sequence_members
        .iter()
        .map(|m| {
            (
                name_of(m.node),
                m.role.to_ascii_lowercase(),
                m.state.to_ascii_lowercase(),
            )
        })
        .collect();
    let documented: Vec<(String, String, String)> = row
        .members
        .iter()
        .map(|(n, r, s)| (n.clone(), r.to_ascii_lowercase(), s.to_ascii_lowercase()))
        .collect();
    assert_eq!(
        reported, documented,
        "the member list the wire reports must be the documented one, in order"
    );

    // Then one observation per movement step, in the order the row names them.
    for (i, (dx, dy, winner)) in row.steps.iter().enumerate() {
        let step = &report.steps[i + 1];
        let seen = step
            .pointer
            .as_ref()
            .expect("the contact is still down: the sequence never lifts it")
            .sequence_winner
            .map(name_of);
        assert_eq!(
            seen.as_deref(),
            winner.as_deref(),
            "after moving ({dx:+}, {dy:+}) the documented winner is {winner:?}"
        );
    }

    // The sequence deliberately stops short of the lift, so the contact is
    // still there to be asked about — that is what makes an arbitration
    // observable at all.
    assert_eq!(report.live.len(), 1, "the finger is still down: {report:?}");
}

// ---------------------------------------------------------------------------
// The touch / pen ops
// ---------------------------------------------------------------------------

/// Put `n` fingers down at distinct points and leave them there.
fn fingers_down(tree: &mut WidgetTree, n: u32) -> TouchSequenceReport {
    let steps: Vec<TouchStep> = (0..n)
        .map(|i| TouchStep {
            node: None,
            contact: i,
            phase: TouchPhaseDto::Down,
            x: Some(60.0 + i as f32 * 40.0),
            y: Some(80.0),
            source: None,
            advance_ms: 0,
        })
        .collect();
    let reply = run(tree, &AutomationOp::InjectTouchSequence { steps });
    let AutomationReply::Ok { data } = reply else {
        panic!("touch sequence failed: {reply:?}");
    };
    serde_json::from_value(data).expect("a TouchSequenceReport")
}

#[test]
fn query_pointers_reports_two_live_contacts() {
    let (mut tree, _id, _log) = laid_out_probe(InputProbe::new("probe"));
    let report = fingers_down(&mut tree, 2);
    assert_eq!(report.steps.len(), 2);
    assert_eq!(
        report.live.len(),
        2,
        "two fingers were put down and neither was lifted: {report:?}"
    );

    let reply = run(&mut tree, &AutomationOp::QueryPointers);
    let AutomationReply::Ok { data } = reply else {
        panic!("query_pointers failed: {reply:?}");
    };
    let live: Vec<PointerReport> = serde_json::from_value(data).expect("a pointer list");
    assert_eq!(live.len(), 2, "query_pointers must see both: {live:?}");
    assert!(
        live.iter()
            .all(|p| p.kind == PointerKindDto::Touch && p.down),
        "both are fingers and both are down: {live:?}"
    );
    // Two contacts, two identities — a sequence that reused one id would
    // describe one finger teleporting rather than two fingers on the glass.
    assert_ne!(
        live[0].pointer_id, live[1].pointer_id,
        "each contact must have its own identity: {live:?}"
    );
    // And the identities the sequence reported are the ones the table holds,
    // which is what makes the reply usable as the argument to a later op.
    let mut reported: Vec<u64> = report.steps.iter().map(|s| s.pointer_id).collect();
    let mut queried: Vec<u64> = live.iter().map(|p| p.pointer_id).collect();
    reported.sort_unstable();
    queried.sort_unstable();
    assert_eq!(reported, queried);
}

#[test]
fn cancel_pointer_revokes_a_live_contact_rather_than_lifting_it() {
    let (mut tree, _id, log) = laid_out_probe(InputProbe::new("probe"));
    let report = fingers_down(&mut tree, 1);
    let id = report.live[0].pointer_id;

    let reply = run(&mut tree, &AutomationOp::CancelPointer { pointer_id: id });
    assert!(reply.is_ok(), "cancel_pointer ok: {reply:?}");

    let seen = log.get();
    assert!(
        seen.iter().any(|l| l == "cancel:Platform"),
        "the widget must be told the system revoked the contact: {seen:?}"
    );
    // Not an up: no release reaches the widget, and the contact is gone.
    assert!(
        !seen.iter().any(|l| l.starts_with("up:")),
        "a cancel is not a lift: {seen:?}"
    );
    let AutomationReply::Ok { data } = run(&mut tree, &AutomationOp::QueryPointers) else {
        panic!("query_pointers failed");
    };
    let live: Vec<PointerReport> = serde_json::from_value(data).expect("a pointer list");
    assert!(live.is_empty(), "the revoked contact is gone: {live:?}");
}

#[test]
fn cancelling_a_pointer_that_is_not_live_is_not_found() {
    let (mut tree, _id, _log) = laid_out_probe(InputProbe::new("probe"));
    let reply = run(
        &mut tree,
        &AutomationOp::CancelPointer {
            pointer_id: 999_999,
        },
    );
    match reply {
        AutomationReply::Err { code, .. } => assert_eq!(code, codes::NOT_FOUND),
        other => panic!("expected NOT_FOUND, got {other:?}"),
    }
}

#[test]
fn a_long_press_holds_for_exactly_the_profiles_threshold() {
    // The op's promise is "hold long enough for this device", not "hold 500 ms":
    // the number comes off the active input profile, so a script never has to
    // know it. The recognizer fires at `>= long_press`, so a hold of exactly
    // the threshold is what makes the threshold itself assertable — a helper
    // that added a safety margin would pass for a profile with any smaller
    // value.
    let (mut tree, _id, log) = laid_out_probe(InputProbe::new("probe"));
    let hold = tree
        .theme()
        .input
        .profile(teksilo_tokens::PointerKind::Touch)
        .long_press;
    let before = tree.simulated_now();
    let reply = run(
        &mut tree,
        &AutomationOp::LongPress {
            node: None,
            x: Some(200.0),
            y: Some(150.0),
            source: None,
            kind: PointerKindDto::Touch,
        },
    );
    assert!(reply.is_ok(), "long_press ok: {reply:?}");
    assert!(
        log.get().iter().any(|l| l == "long_press"),
        "the hold must reach the recognizer: {:?}",
        log.get()
    );
    let spent = tree.simulated_now().duration_since(before);
    assert!(
        spent >= hold,
        "the op must spend the profile's own hold ({hold:?}), spent {spent:?}"
    );
}

#[test]
fn an_injected_touch_reaches_the_callers_window_ops() {
    // The counterpart of `an_injected_click_reaches_the_callers_window_ops` for
    // the direct-pointer ops, and the reason this module builds its own samples
    // instead of calling `WidgetTree`'s A21 helpers: every one of those ends in
    // `dispatch_pointer`, which substitutes a `NoopWindowOps` whose
    // `open_window` panics. A long press recognized inside this op runs a
    // handler, and that handler may open a window — against a live app, the
    // panic took the whole application down.
    let probe = InputProbe::new("New Window").opening_a_window_on_long_press();
    let (mut tree, _id, _log) = laid_out_probe(probe);
    let mut ops = RecordingWindowOps::new();
    let reply = execute(
        &mut tree,
        &mut ops,
        &AutomationOp::LongPress {
            node: None,
            x: Some(200.0),
            y: Some(150.0),
            source: None,
            kind: PointerKindDto::Touch,
        },
        &default_settle(),
    );
    assert!(reply.is_ok(), "long_press ok: {reply:?}");
    assert_eq!(
        ops.opened.len(),
        1,
        "the handler's window request must reach the caller's sink, not a \
         panicking no-op one"
    );
}

#[test]
fn a_pinch_lands_both_contacts_before_either_moves() {
    // The recognizer's reference span is the distance between the two
    // landings, so a pinch whose second finger arrives after the first has
    // moved describes a different gesture entirely. That is a statement about
    // order, which is why the probe keeps one ordered log.
    let (mut tree, _id, log) = laid_out_probe(InputProbe::new("probe"));
    let reply = run(
        &mut tree,
        &AutomationOp::Pinch {
            ax0: 180.0,
            ay0: 150.0,
            bx0: 220.0,
            by0: 150.0,
            ax1: 120.0,
            ay1: 150.0,
            bx1: 280.0,
            by1: 150.0,
            steps: 4,
        },
    );
    assert!(reply.is_ok(), "pinch ok: {reply:?}");
    let seen = log.get();
    let phases: Vec<&str> = seen
        .iter()
        .filter_map(|l| l.split(':').next())
        .filter(|p| matches!(*p, "down" | "move" | "up"))
        .collect();
    assert_eq!(
        &phases[..2],
        &["down", "down"],
        "both fingers must land before either moves: {seen:?}"
    );
    assert_eq!(
        phases.iter().filter(|p| **p == "move").count(),
        8,
        "four steps × two fingers: {seen:?}"
    );
    assert_eq!(
        &phases[phases.len() - 2..],
        &["up", "up"],
        "and both must lift: {seen:?}"
    );
    // Two identities, not one finger sampled twice.
    let ids: std::collections::BTreeSet<&str> =
        seen.iter().filter_map(|l| l.split(':').nth(2)).collect();
    assert_eq!(ids.len(), 2, "a pinch is two contacts: {seen:?}");
    assert!(
        run(&mut tree, &AutomationOp::QueryPointers).is_ok(),
        "and the tree is left with no live contact"
    );
}

#[test]
fn a_fling_spends_its_duration_and_sends_enough_samples_to_have_a_velocity() {
    // The two things that separate a fling from a drag along the same path.
    // Both are load-bearing: a flick described by fewer than the velocity
    // tracker's minimum sample count yields no velocity at all, and one whose
    // samples are stamped at the same instant describes infinite speed —
    // either way the op reports success and nothing coasts.
    let (mut tree, _id, log) = laid_out_probe(InputProbe::new("probe"));
    let before = tree.simulated_now();
    let reply = run(
        &mut tree,
        &AutomationOp::Fling {
            from_x: 200.0,
            from_y: 250.0,
            to_x: 200.0,
            to_y: 50.0,
            over_ms: 100,
        },
    );
    assert!(reply.is_ok(), "fling ok: {reply:?}");
    let moves = log.get().iter().filter(|l| l.starts_with("move:")).count();
    assert!(
        moves >= teksilo_core::kinetic::MIN_SAMPLE_SIZE,
        "a fling must carry at least the tracker's minimum sample count \
         ({}), sent {moves}",
        teksilo_core::kinetic::MIN_SAMPLE_SIZE
    );
    let spent = tree.simulated_now().duration_since(before);
    assert!(
        spent >= Duration::from_millis(90) && spent <= Duration::from_millis(200),
        "the flick must be spread over about its own duration, spent {spent:?}"
    );
}

#[test]
fn inject_pointer_touch_enters_as_a_finger_and_pen_carries_its_axes() {
    let (mut tree, _id, log) = laid_out_probe(InputProbe::new("probe"));
    let reply = run(
        &mut tree,
        &AutomationOp::InjectPointer {
            node: None,
            x: Some(200.0),
            y: Some(150.0),
            source: None,
            action: PointerAction::Click,
            button: PointerButtonDto::Primary,
            kind: PointerKindDto::Touch,
            pointer_id: None,
            pressure: None,
            tilt: None,
            ctrl: false,
            shift: false,
            alt: false,
            meta: false,
            command: false,
        },
    );
    assert!(reply.is_ok(), "touch click ok: {reply:?}");
    assert!(
        log.get().iter().any(|l| l.starts_with("down:touch:")),
        "the sample must reach the widget as a finger: {:?}",
        log.get()
    );

    let (mut tree, _id, log) = laid_out_probe(InputProbe::new("probe"));
    let reply = run(
        &mut tree,
        &AutomationOp::InjectPointer {
            node: None,
            x: Some(200.0),
            y: Some(150.0),
            source: None,
            action: PointerAction::Down,
            button: PointerButtonDto::Primary,
            kind: PointerKindDto::Pen,
            pointer_id: None,
            pressure: Some(0.75),
            tilt: Some([12.0, -4.0]),
            ctrl: false,
            shift: false,
            alt: false,
            meta: false,
            command: false,
        },
    );
    assert!(reply.is_ok(), "pen down ok: {reply:?}");
    let seen = log.get();
    assert!(
        seen.iter()
            .any(|l| l.starts_with("down:pen:") && l.contains(":p0.75:t12.0/-4.0:")),
        "the digitizer axes must reach the widget: {seen:?}"
    );
}

/// An `InjectPointer` at `(x, 150)` with no modifiers, no id and no axes.
fn pointer_op(
    kind: PointerKindDto,
    action: PointerAction,
    button: PointerButtonDto,
    x: f32,
) -> AutomationOp {
    AutomationOp::InjectPointer {
        node: None,
        x: Some(x),
        y: Some(150.0),
        source: None,
        action,
        button,
        kind,
        pointer_id: None,
        pressure: None,
        tilt: None,
        ctrl: false,
        shift: false,
        alt: false,
        meta: false,
        command: false,
    }
}

/// `phase:buttons:primacy` for every sample an `InputProbe` logged, in order:
/// what the widget was told about the held mask and the W3C `primary` flag.
fn held_and_primacy(log: &[String]) -> Vec<String> {
    log.iter()
        .map(|line| {
            let fields: Vec<&str> = line.split(':').collect();
            format!("{}:{}:{}", fields[0], fields[5], fields[6])
        })
        .collect()
}

/// Every live pointer, through the op a script would use.
fn query_pointers(tree: &mut WidgetTree) -> Vec<PointerReport> {
    let AutomationReply::Ok { data } = run(tree, &AutomationOp::QueryPointers) else {
        panic!("query_pointers failed");
    };
    serde_json::from_value(data).expect("a pointer list")
}

/// Spec I.1. A real mouse reports the buttons it holds on every sample: the
/// press adds its own, a move keeps them, a release takes its own away. An
/// injected one reported none at all, so a handler reading
/// `ctx.pointer().buttons` lost the button in the middle of a drag, and
/// `query_pointers` showed the mouse up while it was dragging.
#[test]
fn an_injected_mouse_reports_the_buttons_it_holds() {
    use PointerAction::{Down, Move, Up};
    use PointerButtonDto::{Primary, Secondary};
    let (mut tree, _id, log) = laid_out_probe(InputProbe::new("probe"));
    let mouse = |action, button, x| pointer_op(PointerKindDto::Mouse, action, button, x);

    assert!(run(&mut tree, &mouse(Down, Primary, 180.0)).is_ok());
    assert!(run(&mut tree, &mouse(Move, Primary, 200.0)).is_ok());
    let mid = query_pointers(&mut tree);
    let held = mid
        .iter()
        .find(|p| p.kind == PointerKindDto::Mouse)
        .unwrap_or_else(|| panic!("the mouse is live mid-drag: {mid:?}"));
    assert!(held.down, "query_pointers sees the drag's button: {held:?}");
    assert!(run(&mut tree, &mouse(Up, Primary, 220.0)).is_ok());
    let after = query_pointers(&mut tree);
    assert!(
        after
            .iter()
            .any(|p| p.kind == PointerKindDto::Mouse && !p.down),
        "and the release lets it go: {after:?}"
    );

    // A second button joins on its own bit and leaves on its own bit, so the
    // mask is what is held, not what was last pressed.
    for (action, button) in [
        (Down, Primary),
        (Down, Secondary),
        (Up, Secondary),
        (Up, Primary),
    ] {
        assert!(run(&mut tree, &mouse(action, button, 220.0)).is_ok());
    }

    assert_eq!(
        held_and_primacy(&log.get()),
        [
            "down:bP:primary",
            "move:bP:primary",
            "up:b-:primary",
            "down:bP:primary",
            "down:bPS:primary",
            "up:bP:primary",
            "up:b-:primary",
        ],
    );
}

/// Spec I.2 and the plan's stored-at-down rule. The W3C `primary` flag is the
/// translator's: a finger is primary when no other finger is live, a stylus
/// when no finger is, and the flag a pointer got when it entered stays with it
/// — the second finger of a gesture is not promoted when the first one lifts,
/// and a stylus keeps the flag across a lift, since it never leaves the table.
#[test]
fn an_injected_contact_is_primary_when_the_translator_would_say_so() {
    use PointerAction::{Click, Down, Move, Up};
    use PointerButtonDto::Primary;

    // One finger, alone.
    let (mut tree, _id, log) = laid_out_probe(InputProbe::new("probe"));
    assert!(
        run(
            &mut tree,
            &pointer_op(PointerKindDto::Touch, Click, Primary, 200.0)
        )
        .is_ok()
    );
    assert_eq!(
        held_and_primacy(&log.get()),
        ["down:bP:primary", "up:b-:primary"]
    );

    // Two fingers, the first lifting before the second moves, then a fresh
    // contact once both are gone.
    let (mut tree, _id, log) = laid_out_probe(InputProbe::new("probe").taking_every_contact());
    let step = |contact, phase, x| TouchStep {
        node: None,
        contact,
        phase,
        x: Some(x),
        y: Some(150.0),
        source: None,
        advance_ms: 0,
    };
    let steps = vec![
        step(0, TouchPhaseDto::Down, 120.0),
        step(1, TouchPhaseDto::Down, 280.0),
        step(0, TouchPhaseDto::Up, 120.0),
        step(1, TouchPhaseDto::Move, 290.0),
        step(1, TouchPhaseDto::Up, 290.0),
        step(2, TouchPhaseDto::Down, 200.0),
        step(2, TouchPhaseDto::Up, 200.0),
    ];
    let AutomationReply::Ok { data } = run(&mut tree, &AutomationOp::InjectTouchSequence { steps })
    else {
        panic!("the touch sequence failed");
    };
    let report: TouchSequenceReport = serde_json::from_value(data).expect("a sequence report");
    let flags: Vec<Option<bool>> = report
        .steps
        .iter()
        .map(|s| s.pointer.as_ref().map(|p| p.primary))
        .collect();
    // `None` after an up: the finger has left the table.
    assert_eq!(
        flags,
        [
            Some(true),
            Some(false),
            None,
            Some(false),
            None,
            Some(true),
            None
        ],
        "{report:?}"
    );
    assert_eq!(
        held_and_primacy(&log.get()),
        [
            "down:bP:primary",
            "down:bP:secondary",
            "up:b-:primary",
            "move:bP:secondary",
            "up:b-:secondary",
            "down:bP:primary",
            "up:b-:primary",
        ],
    );

    // A stylus with no finger on the glass is primary, and keeps the flag
    // through its lift and a finger landing afterwards; a stylus that comes
    // into range over a finger is not.
    let pen = |action, x| pointer_op(PointerKindDto::Pen, action, Primary, x);
    let (mut tree, _id, log) = laid_out_probe(InputProbe::new("probe").taking_every_contact());
    assert!(run(&mut tree, &pen(Down, 180.0)).is_ok());
    assert!(run(&mut tree, &pen(Up, 180.0)).is_ok());
    // A finger counts only fingers: the stylus in range does not take its
    // primacy, so both are primary at once, each for its own kind.
    let finger = fingers_down(&mut tree, 1);
    assert_eq!(
        finger.steps[0].pointer.as_ref().map(|p| p.primary),
        Some(true),
        "a finger landing beside a stylus is still the first finger: {finger:?}"
    );
    assert!(run(&mut tree, &pen(Move, 200.0)).is_ok());
    let seen = log.get();
    let pen_lines: Vec<String> = seen
        .iter()
        .filter(|l| {
            l.starts_with("down:pen") || l.starts_with("up:pen") || l.starts_with("move:pen")
        })
        .cloned()
        .collect();
    assert_eq!(
        held_and_primacy(&pen_lines),
        ["down:bP:primary", "up:b-:primary", "move:b-:primary"],
        "{seen:?}"
    );

    let (mut tree, _id, log) = laid_out_probe(InputProbe::new("probe").taking_every_contact());
    fingers_down(&mut tree, 1);
    assert!(run(&mut tree, &pen(Down, 200.0)).is_ok());
    let seen = log.get();
    let pen_down: Vec<String> = seen
        .iter()
        .filter(|l| l.starts_with("down:pen"))
        .cloned()
        .collect();
    assert_eq!(
        held_and_primacy(&pen_down),
        ["down:bP:secondary"],
        "{seen:?}"
    );
}

#[test]
fn a_mouse_refuses_the_three_fields_it_cannot_carry() {
    // Refusing rather than ignoring: a silently-dropped `pressure` on a mouse
    // is the same defect as a silently-dropped misspelled field, and the caller
    // who wrote it believed they had said something.
    let (mut tree, _id, _log) = laid_out_probe(InputProbe::new("probe"));
    let base = |pointer_id, pressure, tilt| AutomationOp::InjectPointer {
        node: None,
        x: Some(200.0),
        y: Some(150.0),
        source: None,
        action: PointerAction::Click,
        button: PointerButtonDto::Primary,
        kind: PointerKindDto::Mouse,
        pointer_id,
        pressure,
        tilt,
        ctrl: false,
        shift: false,
        alt: false,
        meta: false,
        command: false,
    };
    for op in [
        base(Some(7), None, None),
        base(None, Some(0.5), None),
        base(None, None, Some([1.0, 2.0])),
    ] {
        // (a `Click`, so the `pointer_id` refusal here is the mouse's own and
        // not the click-mints-its-own rule tested below)
        match run(&mut tree, &op) {
            AutomationReply::Err { code, .. } => assert_eq!(code, codes::BAD_ARGUMENT),
            other => panic!("a mouse must refuse this, got {other:?} for {op:?}"),
        }
    }
}

#[test]
fn a_touch_step_that_moves_a_finger_that_is_not_down_is_refused() {
    let (mut tree, _id, log) = laid_out_probe(InputProbe::new("probe"));
    let reply = run(
        &mut tree,
        &AutomationOp::InjectTouchSequence {
            steps: vec![TouchStep {
                node: None,
                contact: 0,
                phase: TouchPhaseDto::Move,
                x: Some(10.0),
                y: Some(10.0),
                source: None,
                advance_ms: 0,
            }],
        },
    );
    match reply {
        AutomationReply::Err { code, .. } => assert_eq!(code, codes::BAD_ARGUMENT),
        other => panic!("expected BAD_ARGUMENT, got {other:?}"),
    }
    assert!(
        log.get().is_empty(),
        "and nothing was dispatched: {:?}",
        log.get()
    );
}

#[test]
fn an_unbounded_pinch_or_fling_is_refused_before_anything_is_dispatched() {
    // `over_ms` this large used to make the fling's sample count 2^32, which
    // truncated to a zero divisor and panicked on the app's main thread; a
    // pinch this large tried to allocate a plan of `usize::MAX` steps.
    let (mut tree, _id, log) = laid_out_probe(InputProbe::new("probe"));
    for op in [
        AutomationOp::Fling {
            from_x: 10.0,
            from_y: 10.0,
            to_x: 20.0,
            to_y: 20.0,
            over_ms: u64::MAX,
        },
        AutomationOp::Pinch {
            ax0: 10.0,
            ay0: 10.0,
            bx0: 20.0,
            by0: 20.0,
            ax1: 5.0,
            ay1: 5.0,
            bx1: 25.0,
            by1: 25.0,
            steps: usize::MAX,
        },
    ] {
        match run(&mut tree, &op) {
            AutomationReply::Err { code, .. } => assert_eq!(code, codes::BAD_ARGUMENT),
            other => panic!("expected BAD_ARGUMENT for {op:?}, got {other:?}"),
        }
    }
    assert!(log.get().is_empty(), "nothing dispatched: {:?}", log.get());
}

#[test]
fn an_empty_touch_sequence_is_refused() {
    let (mut tree, _id, _log) = laid_out_probe(InputProbe::new("probe"));
    match run(
        &mut tree,
        &AutomationOp::InjectTouchSequence { steps: Vec::new() },
    ) {
        AutomationReply::Err { code, .. } => assert_eq!(code, codes::BAD_ARGUMENT),
        other => panic!("expected BAD_ARGUMENT, got {other:?}"),
    }
}

#[test]
fn a_touch_sequence_advances_the_clock_by_exactly_what_its_steps_asked_for() {
    // A step's interval is what the script wrote, not how long the host took to
    // run two lines of code — which is the whole reason the op freezes the
    // clock before its first sample.
    let (mut tree, _id, _log) = laid_out_probe(InputProbe::new("probe"));
    let before = tree.simulated_now();
    let reply = run(
        &mut tree,
        &AutomationOp::InjectTouchSequence {
            steps: vec![
                TouchStep {
                    node: None,
                    contact: 0,
                    phase: TouchPhaseDto::Down,
                    x: Some(200.0),
                    y: Some(150.0),
                    source: None,
                    advance_ms: 0,
                },
                TouchStep {
                    node: None,
                    contact: 0,
                    phase: TouchPhaseDto::Move,
                    x: Some(200.0),
                    y: Some(170.0),
                    source: None,
                    advance_ms: 30,
                },
                TouchStep {
                    node: None,
                    contact: 0,
                    phase: TouchPhaseDto::Up,
                    x: Some(200.0),
                    y: Some(170.0),
                    source: None,
                    advance_ms: 20,
                },
            ],
        },
    );
    assert!(reply.is_ok(), "sequence ok: {reply:?}");
    let spent = tree.simulated_now().duration_since(before);
    assert_eq!(
        spent,
        Duration::from_millis(50),
        "the clock must move by the steps' own intervals and nothing else"
    );
}

/// A composing widget that builds one child every time it is built — the shape
/// a density switch invalidates, and the one a leaf-only fixture cannot show.
#[derive(Debug, Default)]
struct Rebuilder {
    child: Option<WidgetId>,
}

impl Widget for Rebuilder {
    fn build(&mut self, ctx: &mut BuildContext) -> Vec<WidgetId> {
        let id = ctx.add(InputProbe::new("child"));
        self.child = Some(id);
        vec![id]
    }
    fn layout_response(&self, proposal: SizeProposal, _ctx: &LayoutContext) -> LayoutResponse {
        proposal.resolve(0.0, 0.0).into()
    }
    fn children(&self) -> Vec<WidgetId> {
        self.child.into_iter().collect()
    }
}

#[test]
fn set_density_switches_the_ladder_and_repeating_it_is_a_no_op() {
    let mut tree = WidgetTree::new();
    tree.add(Rebuilder::default());
    tree.layout(SizeProposal::exact(400.0, 300.0));
    assert_eq!(
        tree.input_density(),
        teksilo_tokens::TargetDensity::Compact,
        "a fresh tree is Compact"
    );
    let ids = |tree: &mut WidgetTree| -> Vec<u64> {
        tree.sync_accessibility()
            .nodes
            .iter()
            .map(|(id, _)| id.0)
            .collect()
    };
    let before = ids(&mut tree);

    let reply = run(
        &mut tree,
        &AutomationOp::SetDensity {
            density: DensityDto::Touch,
        },
    );
    assert!(reply.is_ok(), "set_density ok: {reply:?}");
    assert_eq!(tree.input_density(), teksilo_tokens::TargetDensity::Touch);

    // The claim the tool's description and docs/automation-mcp.md both make:
    // a density change rebuilds every root, so every widget a `build()` created
    // comes back with a fresh id and a client's cached ids name nothing.
    let after_first = ids(&mut tree);
    assert_ne!(
        before, after_first,
        "a density change must invalidate the ids a build() created"
    );

    // Setting the density it already has must not rebuild: a repeated set would
    // otherwise invalidate a client's ids for nothing.
    let reply = run(
        &mut tree,
        &AutomationOp::SetDensity {
            density: DensityDto::Touch,
        },
    );
    assert!(reply.is_ok(), "repeat set_density ok: {reply:?}");
    assert_eq!(
        after_first,
        ids(&mut tree),
        "a repeated set_density must keep every node id"
    );
}

#[test]
fn every_new_op_round_trips_through_json() {
    // The wire is the contract: an op that cannot be serialised and read back
    // is unreachable from either transport, whatever the executor does with it.
    let ops = vec![
        AutomationOp::InjectTouchSequence {
            steps: vec![TouchStep {
                node: None,
                contact: 1,
                phase: TouchPhaseDto::Cancel,
                x: Some(1.0),
                y: Some(2.0),
                source: None,
                advance_ms: 8,
            }],
        },
        AutomationOp::Pinch {
            ax0: 1.0,
            ay0: 2.0,
            bx0: 3.0,
            by0: 4.0,
            ax1: 5.0,
            ay1: 6.0,
            bx1: 7.0,
            by1: 8.0,
            steps: 3,
        },
        AutomationOp::Fling {
            from_x: 1.0,
            from_y: 2.0,
            to_x: 3.0,
            to_y: 4.0,
            over_ms: 120,
        },
        AutomationOp::LongPress {
            node: None,
            x: Some(1.0),
            y: Some(2.0),
            source: None,
            kind: PointerKindDto::Pen,
        },
        AutomationOp::CancelPointer { pointer_id: 42 },
        AutomationOp::QueryPointers,
        AutomationOp::SetDensity {
            density: DensityDto::Comfortable,
        },
    ];
    for op in ops {
        let json = serde_json::to_value(&op).expect("serialise");
        let back: AutomationOp = serde_json::from_value(json.clone()).expect("deserialise");
        assert_eq!(back, op, "round trip changed the op: {json}");
    }

    // Defaults are optional on the wire, so a client need not spell them.
    let terse: AutomationOp = serde_json::from_value(serde_json::json!({
        "InjectTouchSequence": { "steps": [{ "phase": "down", "x": 1.0, "y": 2.0 }] }
    }))
    .expect("a terse sequence parses");
    let AutomationOp::InjectTouchSequence { steps } = terse else {
        panic!("wrong variant");
    };
    assert_eq!(steps[0].contact, 0);
    assert_eq!(steps[0].advance_ms, 0);

    // …and an undeclared one is still refused, on the nested type too.
    serde_json::from_value::<AutomationOp>(serde_json::json!({
        "InjectTouchSequence": {
            "steps": [{ "phase": "down", "x": 1.0, "y": 2.0, "delay_ms": 5 }]
        }
    }))
    .expect_err("an unknown field on a step must be refused");
}

#[test]
fn a_touch_sequence_stamps_every_sample_on_the_simulated_clock() {
    // The op freezes the clock before its first sample, so a step that asked
    // for no interval gets none. On the wall clock two consecutive dispatches
    // are stamped however many nanoseconds apart the host took to run them, and
    // a drag meaning "travel 200 dp, no time passes" would instead describe a
    // flick at some thousands of dp per second — differently on every machine.
    let (mut tree, _id, log) = laid_out_probe(InputProbe::new("probe"));
    let reply = run(
        &mut tree,
        &AutomationOp::InjectTouchSequence {
            steps: vec![
                TouchStep {
                    node: None,
                    contact: 0,
                    phase: TouchPhaseDto::Down,
                    x: Some(200.0),
                    y: Some(250.0),
                    source: None,
                    advance_ms: 0,
                },
                TouchStep {
                    node: None,
                    contact: 0,
                    phase: TouchPhaseDto::Move,
                    x: Some(200.0),
                    y: Some(200.0),
                    source: None,
                    advance_ms: 0,
                },
                TouchStep {
                    node: None,
                    contact: 0,
                    phase: TouchPhaseDto::Move,
                    x: Some(200.0),
                    y: Some(150.0),
                    source: None,
                    advance_ms: 0,
                },
            ],
        },
    );
    assert!(reply.is_ok(), "sequence ok: {reply:?}");
    let stamps: std::collections::BTreeSet<String> = log
        .get()
        .iter()
        .filter_map(|l| l.rsplit(':').next().map(str::to_string))
        .collect();
    assert_eq!(
        stamps.len(),
        1,
        "every sample of an interval-free sequence must carry one stamp: {:?}",
        log.get()
    );
}

#[test]
fn a_move_that_could_mean_either_of_two_fingers_is_refused_and_an_id_resolves_it() {
    // Naming the contact is optional exactly while it is unambiguous. With two
    // fingers down, moving "the finger" would move whichever the table happened
    // to yield first — a silent coin flip in the middle of a gesture.
    let (mut tree, _id, log) = laid_out_probe(InputProbe::new("probe"));
    let report = fingers_down(&mut tree, 2);
    let target = report.live[1].pointer_id;

    let ambiguous = |pointer_id| AutomationOp::InjectPointer {
        node: None,
        x: Some(300.0),
        y: Some(200.0),
        source: None,
        action: PointerAction::Move,
        button: PointerButtonDto::Primary,
        kind: PointerKindDto::Touch,
        pointer_id,
        pressure: None,
        tilt: None,
        ctrl: false,
        shift: false,
        alt: false,
        meta: false,
        command: false,
    };
    match run(&mut tree, &ambiguous(None)) {
        AutomationReply::Err { code, message } => {
            assert_eq!(code, codes::BAD_ARGUMENT);
            assert!(
                message.contains('2'),
                "and the refusal must say how many are live: {message}"
            );
        }
        other => panic!("expected BAD_ARGUMENT, got {other:?}"),
    }

    let before = log.get().len();
    assert!(
        run(&mut tree, &ambiguous(Some(target))).is_ok(),
        "naming the contact resolves it"
    );
    let moved: Vec<String> = log.get()[before..].to_vec();
    assert!(
        moved
            .iter()
            .any(|l| l.starts_with("move:touch:") && l.contains(&format!(":id{target}:"))),
        "and it must be the named finger that moved: {moved:?}"
    );
}

#[test]
fn a_click_and_a_down_mint_their_own_contact_and_refuse_to_be_told_one() {
    // `pointer_id` continues a contact that is already on the glass. A down
    // creates an identity and a click is a whole contact's life, so naming one
    // there would let a caller believe they had addressed a finger the op was
    // about to replace.
    let (mut tree, _id, _log) = laid_out_probe(InputProbe::new("probe"));
    let report = fingers_down(&mut tree, 1);
    let live_id = report.live[0].pointer_id;
    let op = |action| AutomationOp::InjectPointer {
        node: None,
        x: Some(200.0),
        y: Some(150.0),
        source: None,
        action,
        button: PointerButtonDto::Primary,
        kind: PointerKindDto::Touch,
        pointer_id: Some(live_id),
        pressure: None,
        tilt: None,
        ctrl: false,
        shift: false,
        alt: false,
        meta: false,
        command: false,
    };
    for action in [
        PointerAction::Down,
        PointerAction::Click,
        PointerAction::DoubleClick,
    ] {
        match run(&mut tree, &op(action)) {
            AutomationReply::Err { code, .. } => assert_eq!(
                code,
                codes::BAD_ARGUMENT,
                "{action:?} must refuse a pointer_id"
            ),
            other => panic!("{action:?} must refuse a pointer_id, got {other:?}"),
        }
    }
    // …and a move, which does continue one, accepts it.
    assert!(run(&mut tree, &op(PointerAction::Move)).is_ok());
}

#[test]
fn a_pen_keeps_one_identity_across_a_lift_and_hovers_after_it() {
    // A stylus is singular and it *hovers*, so its table entry outlives a lift
    // the way a mouse's does — which is what lets the pen ops take no id and
    // still address one continuous session. The proof is the identity: four
    // samples spanning a lift must all be the same pointer.
    let (mut tree, _id, log) = laid_out_probe(InputProbe::new("probe"));
    let pen = |action, x: f32| AutomationOp::InjectPointer {
        node: None,
        x: Some(x),
        y: Some(150.0),
        source: None,
        action,
        button: PointerButtonDto::Primary,
        kind: PointerKindDto::Pen,
        pointer_id: None,
        pressure: None,
        tilt: None,
        ctrl: false,
        shift: false,
        alt: false,
        meta: false,
        command: false,
    };
    for (action, x) in [
        (PointerAction::Down, 180.0),
        (PointerAction::Move, 200.0),
        (PointerAction::Up, 220.0),
        // In proximity, tip off the glass — the one direct-pointer hover in the
        // framework, and the sample a finger can never produce.
        (PointerAction::Move, 240.0),
    ] {
        assert!(run(&mut tree, &pen(action, x)).is_ok(), "{action:?} ok");
    }
    let seen = log.get();
    let ids: std::collections::BTreeSet<&str> =
        seen.iter().filter_map(|l| l.split(':').nth(2)).collect();
    assert_eq!(ids.len(), 1, "one stylus, one identity: {seen:?}");
    assert!(
        seen.iter().all(|l| l.starts_with("down:pen")
            || l.starts_with("move:pen")
            || l.starts_with("up:pen")),
        "every sample is a pen: {seen:?}"
    );
    // And it is still there afterwards, unlike a finger.
    let AutomationReply::Ok { data } = run(&mut tree, &AutomationOp::QueryPointers) else {
        panic!("query_pointers failed");
    };
    let live: Vec<PointerReport> = serde_json::from_value(data).expect("a pointer list");
    assert_eq!(live.len(), 1, "the stylus survives its lift: {live:?}");
    assert_eq!(live[0].kind, PointerKindDto::Pen);
    assert!(!live[0].down, "and it is no longer pressed: {live:?}");
    let session = live[0].pointer_id;

    // The named-shape ops take no id at all, so a pen one continues the session
    // rather than inventing a second stylus. (`inject_pointer`'s own move / up
    // resolve the same pointer through the sole-live-of-kind rule; this is the
    // path that has only the reuse to go on.)
    let before = log.get().len();
    assert!(
        run(
            &mut tree,
            &AutomationOp::LongPress {
                node: None,
                x: Some(260.0),
                y: Some(150.0),
                source: None,
                kind: PointerKindDto::Pen,
            }
        )
        .is_ok(),
        "pen long_press ok"
    );
    let held: Vec<String> = log.get()[before..].to_vec();
    assert!(
        held.iter().any(|l| l.starts_with("down:pen:"))
            && held
                .iter()
                .all(|l| !l.starts_with("down:pen:") || l.contains(&format!(":id{session}:"))),
        "the hold must be the same stylus, not a second one: {held:?}"
    );
}

#[test]
fn a_pen_op_addresses_the_live_stylus_whatever_tool_it_reports() {
    // A digitizer reports which end of the stylus is down — `Pen`, `Eraser`, a
    // brush, a lens — and the wire has one `pen`, so a pen op that matched the
    // live pointer by exact kind would fail to find a stylus a real backend had
    // classified as anything but the generic tip. Unreachable by minting from
    // the wire, so the fixture puts an eraser in the table the way a backend
    // does, through the tree's own pointer door.
    let (mut tree, _id, log) = laid_out_probe(InputProbe::new("probe"));
    let id = tree.new_contact();
    let mut pointer = teksilo_core::PointerInfo::touch(id, tree.input_now());
    pointer.kind = teksilo_tokens::PointerKind::Pen(teksilo_tokens::PenKind::Eraser);
    pointer.buttons = teksilo_core::event::ButtonMask::PRIMARY;
    tree.dispatch_pointer(teksilo_core::PointerSample {
        pointer,
        phase: teksilo_core::PointerPhase::Down,
        position: teksilo_canvas::Point::new(200.0, 150.0),
        button: Some(teksilo_core::PointerButton::Primary),
        modifiers: teksilo_core::event::Modifiers::NONE,
        coalesced: Vec::new(),
    });
    let before = log.get().len();

    let reply = run(
        &mut tree,
        &AutomationOp::InjectPointer {
            node: None,
            x: Some(220.0),
            y: Some(150.0),
            source: None,
            action: PointerAction::Move,
            button: PointerButtonDto::Primary,
            kind: PointerKindDto::Pen,
            pointer_id: None,
            pressure: None,
            tilt: None,
            ctrl: false,
            shift: false,
            alt: false,
            meta: false,
            command: false,
        },
    );
    assert!(reply.is_ok(), "the eraser is the live stylus: {reply:?}");
    let moved: Vec<String> = log.get()[before..].to_vec();
    assert!(
        moved
            .iter()
            .any(|l| l.starts_with("move:pen:") && l.contains(&format!(":id{}:", id.get()))),
        "and the move must address it: {moved:?}"
    );
}

// ---------------------------------------------------------------------------
// Aiming inside a node (spec I.4, I.5)
// ---------------------------------------------------------------------------

/// Which transform [`Framed`] puts over the probe.
#[derive(Debug, Clone, Copy)]
enum Over {
    Nothing,
    /// A self transform scaling about the frame's centre, as `Scale` does.
    Scale(f32),
    /// A self transform rotating about the frame's centre, as `Rotate` does.
    Rotate(f32),
    /// A content transform shaped like a `SceneView`'s view transform: pan,
    /// zoom, then the viewport's origin (fixed at (300, 200) by [`Placed`]).
    Scene,
}

fn scene_view_transform() -> teksilo_canvas::Transform2D {
    use teksilo_canvas::Transform2D;
    Transform2D::translate(-5.0, 2.0)
        .then(&Transform2D::scale(1.5, 1.5))
        .then(&Transform2D::translate(300.0, 200.0))
}

/// Places its one child inset by 10 dp (at scene (10, 10) under
/// [`Over::Scene`], where content is in its own coordinates), under a
/// transform of `over`. Restated from teksilo-core's own frame tests for the
/// reason [`Leaf`] is: the seam is `BuildContext`, which this crate has.
#[derive(Debug)]
struct Framed {
    over: Over,
    child: WidgetId,
    transform: Option<Signal<teksilo_canvas::Transform2D>>,
}

impl Widget for Framed {
    fn build(&mut self, ctx: &mut BuildContext) -> Vec<WidgetId> {
        let id = ctx.self_id();
        match self.over {
            Over::Nothing => {}
            Over::Scene => ctx.set_content_transform(id, scene_view_transform()),
            Over::Scale(_) | Over::Rotate(_) => {
                let signal = ctx.signal(teksilo_canvas::Transform2D::IDENTITY);
                ctx.set_transform(id, signal.clone());
                self.transform = Some(signal);
            }
        }
        vec![self.child]
    }
    fn layout_response(&self, proposal: SizeProposal, _ctx: &LayoutContext) -> LayoutResponse {
        proposal.resolve(0.0, 0.0).into()
    }
    fn place_children(
        &self,
        bounds: teksilo_canvas::Rect,
        _proposal: SizeProposal,
        children: &mut [WidgetPlacement],
        _ctx: &LayoutContext,
    ) {
        use teksilo_canvas::Transform2D;
        if let Some(signal) = &self.transform {
            let c = bounds.center();
            let about_centre = |t: Transform2D| {
                Transform2D::translate(-c.x, -c.y)
                    .then(&t)
                    .then(&Transform2D::translate(c.x, c.y))
            };
            signal.set(match self.over {
                Over::Scale(s) => about_centre(Transform2D::scale(s, s)),
                Over::Rotate(a) => about_centre(Transform2D::rotate(a)),
                Over::Nothing | Over::Scene => Transform2D::IDENTITY,
            });
        }
        for child in children.iter_mut() {
            child.origin = match self.over {
                Over::Scene => teksilo_canvas::Point::new(10.0, 10.0),
                _ => teksilo_canvas::Point::new(bounds.x + 10.0, bounds.y + 10.0),
            };
            child.size = teksilo_canvas::Size::new(bounds.width - 20.0, bounds.height - 20.0);
        }
    }
    fn children(&self) -> Vec<WidgetId> {
        vec![self.child]
    }
}

/// Places its one child at (300, 200), 200×140: away from the window's
/// origin, where a missing origin term vanishes, with room for a 2× scale.
#[derive(Debug)]
struct Placed {
    child: WidgetId,
}

impl Widget for Placed {
    fn build(&mut self, _ctx: &mut BuildContext) -> Vec<WidgetId> {
        vec![self.child]
    }
    fn layout_response(&self, proposal: SizeProposal, _ctx: &LayoutContext) -> LayoutResponse {
        proposal.resolve(0.0, 0.0).into()
    }
    fn place_children(
        &self,
        _bounds: teksilo_canvas::Rect,
        _proposal: SizeProposal,
        children: &mut [WidgetPlacement],
        _ctx: &LayoutContext,
    ) {
        for child in children.iter_mut() {
            child.origin = teksilo_canvas::Point::new(300.0, 200.0);
            child.size = teksilo_canvas::Size::new(200.0, 140.0);
        }
    }
    fn children(&self) -> Vec<WidgetId> {
        vec![self.child]
    }
}

/// An 800×600 tree with a probe under a transform of `over`: the tree, the
/// probe's node and its log.
fn framed_probe(over: Over) -> (WidgetTree, NodeRef, Signal<Vec<String>>) {
    let probe = InputProbe::new("framed").taking_every_contact();
    let log = probe.log();
    let mut tree = WidgetTree::new();
    let probe = tree.add(probe);
    let framed = tree.add(Framed {
        over,
        child: probe,
        transform: None,
    });
    tree.add(Placed { child: framed });
    tree.layout(SizeProposal::exact(800.0, 600.0));
    // The frame publishes its transform from layout; a second pass lays out
    // against it, as the next real frame would.
    tree.layout(SizeProposal::exact(800.0, 600.0));
    (tree, node_ref(probe), log)
}

/// The position each logged sample of `phase` arrived at.
fn positions(log: &[String], phase: &str) -> Vec<teksilo_canvas::Point> {
    log.iter()
        .filter(|line| line.split(':').next() == Some(phase))
        .map(|line| {
            let field = line.split(':').nth(7).expect("a position field");
            let (x, y) = field
                .strip_prefix("at")
                .and_then(|xy| xy.split_once(','))
                .expect("at<x>,<y>");
            teksilo_canvas::Point::new(x.parse().expect("x"), y.parse().expect("y"))
        })
        .collect()
}

fn near(a: teksilo_canvas::Point, x: f32, y: f32) -> bool {
    (a.x - x).abs() < 1e-3 && (a.y - y).abs() < 1e-3
}

const OVERS: [Over; 4] = [
    Over::Nothing,
    Over::Scale(2.0),
    Over::Rotate(std::f32::consts::FRAC_PI_2),
    Over::Scene,
];

/// Spec I.5. `inject_pointer {node, x: 12.5, y: 7}` reaches the node's handler
/// at (12.5, 7): exactly with no transform and under a power-of-two scale, to
/// rounding under a rotation and inside a scene. A press aimed at
/// `bounds.x + x`, the only way before, lands elsewhere under all three.
#[test]
fn inject_pointer_aimed_at_a_node_lands_at_its_local_point() {
    for over in OVERS {
        let (mut tree, node, log) = framed_probe(over);
        let mut op = pointer_op(
            PointerKindDto::Mouse,
            PointerAction::Click,
            PointerButtonDto::Primary,
            12.5,
        );
        if let AutomationOp::InjectPointer { y, node: n, .. } = &mut op {
            *y = Some(7.0);
            *n = Some(node);
        }
        let reply = run(&mut tree, &op);
        assert!(reply.is_ok(), "{over:?}: {reply:?}");
        let downs = positions(&log.get(), "down");
        assert_eq!(downs.len(), 1, "{over:?}: one press: {:?}", log.get());
        assert!(near(downs[0], 12.5, 7.0), "{over:?}: {:?}", downs[0]);
        if matches!(over, Over::Nothing | Over::Scale(_)) {
            assert_eq!(
                downs[0],
                teksilo_canvas::Point::new(12.5, 7.0),
                "{over:?}: exact where the arithmetic is"
            );
        }
    }
}

/// The same aiming for the two other ops that take a point: `long_press` and
/// each step of `inject_touch_sequence`.
#[test]
fn long_press_and_touch_steps_aim_at_a_nodes_local_point() {
    for over in OVERS {
        let (mut tree, node, log) = framed_probe(over);
        let reply = run(
            &mut tree,
            &AutomationOp::LongPress {
                x: Some(40.0),
                y: Some(30.0),
                source: None,
                node: Some(node),
                kind: PointerKindDto::Touch,
            },
        );
        assert!(reply.is_ok(), "{over:?}: {reply:?}");
        let held = positions(&log.get(), "down");
        assert!(
            held.len() == 1 && near(held[0], 40.0, 30.0),
            "{over:?}: {held:?}"
        );

        let (mut tree, node, log) = framed_probe(over);
        let step = |phase, x, y| TouchStep {
            contact: 0,
            phase,
            x: Some(x),
            y: Some(y),
            source: None,
            advance_ms: 0,
            node: Some(node),
        };
        let reply = run(
            &mut tree,
            &AutomationOp::InjectTouchSequence {
                steps: vec![
                    step(TouchPhaseDto::Down, 20.0, 15.0),
                    step(TouchPhaseDto::Move, 60.0, 45.0),
                    step(TouchPhaseDto::Up, 60.0, 45.0),
                ],
            },
        );
        assert!(reply.is_ok(), "{over:?}: {reply:?}");
        let seen = log.get();
        let downs = positions(&seen, "down");
        let ups = positions(&seen, "up");
        assert!(
            downs.len() == 1 && near(downs[0], 20.0, 15.0),
            "{over:?}: {seen:?}"
        );
        assert!(
            ups.len() == 1 && near(ups[0], 60.0, 45.0),
            "{over:?}: {seen:?}"
        );
    }
}

/// Spec I.4. `scroll {at: [10, 20], lines: true}` hovers the node at local
/// (10, 20) and delivers a line delta — a wheel's, so its source says `Wheel`.
#[test]
fn scroll_at_a_local_point_by_lines() {
    for over in OVERS {
        let (mut tree, node, log) = framed_probe(over);
        let reply = run(
            &mut tree,
            &AutomationOp::Scroll {
                node,
                dx: 0.0,
                dy: -3.0,
                at: Some([10.0, 20.0]),
                lines: true,
                ctrl: false,
                shift: false,
                alt: false,
                meta: false,
                command: false,
            },
        );
        assert!(reply.is_ok(), "{over:?}: {reply:?}");
        let seen = log.get();
        let moves = positions(&seen, "move");
        assert!(
            moves.len() == 1 && near(moves[0], 10.0, 20.0),
            "{over:?}: {seen:?}"
        );
        assert!(
            seen.iter().any(|l| l == "scroll:Wheel:lines"),
            "{over:?}: {seen:?}"
        );
    }
}

/// Without `at`, the wheel turns at the centre of the node as drawn — under a
/// transform too, where the centre of its untransformed box is elsewhere.
#[test]
fn scroll_without_a_point_turns_at_the_nodes_drawn_centre() {
    for over in OVERS {
        let (mut tree, node, log) = framed_probe(over);
        let reply = run(
            &mut tree,
            &AutomationOp::Scroll {
                node,
                dx: 0.0,
                dy: -40.0,
                at: None,
                lines: false,
                ctrl: false,
                shift: false,
                alt: false,
                meta: false,
                command: false,
            },
        );
        assert!(reply.is_ok(), "{over:?}: {reply:?}");
        let seen = log.get();
        let moves = positions(&seen, "move");
        // The probe is 180×120 in its own space.
        assert!(
            moves.len() == 1 && near(moves[0], 90.0, 60.0),
            "{over:?}: {seen:?}"
        );
        assert!(
            seen.iter().any(|l| l == "scroll:Programmatic:pixels"),
            "{over:?}: {seen:?}"
        );
    }
}

/// A probe whose accessibility node carries one synthetic child, as a label's
/// text runs or a scene's items do.
#[derive(Debug)]
struct WithSyntheticChild;

impl Widget for WithSyntheticChild {
    fn layout_response(&self, proposal: SizeProposal, _ctx: &LayoutContext) -> LayoutResponse {
        proposal.resolve(0.0, 0.0).into()
    }
    fn accessibility(&self, builder: &mut teksilo_core::AccessNodeBuilder) {
        builder.set_role(accesskit::Role::Document);
        builder.set_name("owner".to_string());
        builder.push_paragraph_child(1);
    }
}

/// A point local to a synthetic node would be local to its owner's handlers,
/// a frame the caller did not measure in, so aiming at one is refused — with
/// the owner named — and nothing is dispatched. An absent node is not found.
#[test]
fn aiming_at_a_synthetic_or_absent_node_is_refused() {
    let mut tree = WidgetTree::new();
    let owner = tree.add(WithSyntheticChild);
    tree.layout(SizeProposal::exact(400.0, 300.0));
    let update = tree.sync_accessibility();
    let synthetic = update
        .nodes
        .iter()
        .map(|(id, _)| *id)
        .find(|id| teksilo_core::accessibility::is_synthetic(*id))
        .expect("the paragraph child is in the tree")
        .0;

    let mut op = pointer_op(
        PointerKindDto::Mouse,
        PointerAction::Click,
        PointerButtonDto::Primary,
        5.0,
    );
    if let AutomationOp::InjectPointer { node, .. } = &mut op {
        *node = Some(synthetic);
    }
    match run(&mut tree, &op) {
        AutomationReply::Err { code, message } => {
            assert_eq!(code, codes::BAD_ARGUMENT);
            assert!(
                message.contains(&node_ref(owner).to_string()),
                "the refusal names the owner: {message}"
            );
        }
        other => panic!("expected BAD_ARGUMENT, got {other:?}"),
    }

    // A sequence naming an absent node dispatches none of its steps.
    let (mut tree, node, log) = framed_probe(Over::Nothing);
    let reply = run(
        &mut tree,
        &AutomationOp::InjectTouchSequence {
            steps: vec![
                TouchStep {
                    contact: 0,
                    phase: TouchPhaseDto::Down,
                    x: Some(10.0),
                    y: Some(10.0),
                    source: None,
                    advance_ms: 0,
                    node: Some(node),
                },
                TouchStep {
                    contact: 1,
                    phase: TouchPhaseDto::Down,
                    x: Some(10.0),
                    y: Some(10.0),
                    source: None,
                    advance_ms: 0,
                    node: Some(999_999),
                },
            ],
        },
    );
    match reply {
        AutomationReply::Err { code, .. } => assert_eq!(code, codes::NOT_FOUND),
        other => panic!("expected NOT_FOUND, got {other:?}"),
    }
    assert!(
        log.get().is_empty(),
        "nothing was dispatched: {:?}",
        log.get()
    );
    assert!(
        query_pointers(&mut tree).is_empty(),
        "and no finger was left down"
    );
}

// ---------------------------------------------------------------------------
// Live pictures: source aiming, `live_image_map`, `live_image_stats` and the
// screenshot record (the executor half of spec I.6 to I.9, AC20)
// ---------------------------------------------------------------------------

use teksilo_canvas::live_image::{LiveImageDraw, LiveImageSource, LivePixelFormat};
use teksilo_canvas::{ImageFit, ImageGeometry, ImageOrientation, PixelRect};

/// The fixture source's size.
const LIVE_W: u32 = 96;
const LIVE_H: u32 = 64;

/// A live picture's box: the source's aspect, and small enough that under
/// the scene's zoom it stays inside [`Placed`]'s box, where the hit test
/// reaches every one of its pixels.
const LIVE_BOX: (f32, f32) = (120.0, 80.0);

/// A live picture as `LiveImage` shows one, restated because this crate does
/// not depend on teksilo-widgets: it attaches its source in every build,
/// places the picture with `fit`, centred, in `place_children` (recording the
/// placement on the attachment) and draws its one quad. An [`InputProbe`]
/// fills its box, so what reaches it is logged in the picture's own local
/// coordinates. It holds a writer, as a producer does: a source no writer
/// holds has ended, and draws nothing.
#[derive(Debug)]
struct LivePicture {
    source: LiveImageSource,
    _writer: Option<teksilo_canvas::live_image::LiveImageWriter>,
    fit: ImageFit,
    orientation: ImageOrientation,
    signals: teksilo_core::LiveImageSignals,
    attachment: Option<teksilo_core::LiveImageAttachment>,
    probe: WidgetId,
}

impl Widget for LivePicture {
    fn build(&mut self, ctx: &mut BuildContext) -> Vec<WidgetId> {
        self.attachment = Some(ctx.attach_live_image(&self.source, &self.signals));
        self.signals.frame_size.bind_to(
            ctx.self_id(),
            ctx.binding_registry(),
            BindingLevel::Relayout,
        );
        vec![self.probe]
    }
    fn layout_response(&self, proposal: SizeProposal, _ctx: &LayoutContext) -> LayoutResponse {
        proposal.resolve(0.0, 0.0).into()
    }
    fn place_children(
        &self,
        bounds: teksilo_canvas::Rect,
        _proposal: SizeProposal,
        children: &mut [WidgetPlacement],
        _ctx: &LayoutContext,
    ) {
        if let (Some(attachment), Some(size)) = (&self.attachment, self.signals.frame_size.get()) {
            attachment.set_geometry(ImageGeometry::compute(
                teksilo_canvas::Size::new(bounds.width, bounds.height),
                size,
                self.fit,
                teksilo_tokens::Alignment::CENTER,
                false,
                self.orientation,
            ));
        }
        for child in children.iter_mut() {
            child.origin = teksilo_canvas::Point::new(bounds.x, bounds.y);
            child.size = teksilo_canvas::Size::new(bounds.width, bounds.height);
        }
    }
    fn paint(
        &self,
        bounds: teksilo_canvas::Rect,
        canvas: &mut teksilo_canvas::Canvas,
        _ctx: &teksilo_core::widget::PaintContext,
    ) {
        let Some(attachment) = &self.attachment else {
            return;
        };
        let content = attachment
            .geometry()
            .map(|g| {
                teksilo_canvas::Rect::new(
                    bounds.x + g.content.x,
                    bounds.y + g.content.y,
                    g.content.width,
                    g.content.height,
                )
            })
            .unwrap_or(teksilo_canvas::Rect::new(bounds.x, bounds.y, 0.0, 0.0));
        canvas.draw_live_image(
            attachment.consumer(),
            &LiveImageDraw::new(content, bounds).orientation(self.orientation),
        );
    }
    fn children(&self) -> Vec<WidgetId> {
        vec![self.probe]
    }
    fn accessibility(&self, builder: &mut teksilo_core::AccessNodeBuilder) {
        builder.set_role(accesskit::Role::Image);
        builder.set_name("live picture".to_string());
    }
}

/// A source `LIVE_W` × `LIVE_H` committed once and the writer that did it,
/// or one no writer ever held, with no size.
fn live_source(
    committed: bool,
) -> (
    LiveImageSource,
    Option<teksilo_canvas::live_image::LiveImageWriter>,
) {
    let source = LiveImageSource::builder(LivePixelFormat::Rgba8)
        .label("automation-test")
        .build();
    if !committed {
        return (source, None);
    }
    let writer = source.writer();
    let px = vec![200u8; (LIVE_W * LIVE_H * 4) as usize];
    writer
        .write_frame(LIVE_W, LIVE_H, &px, (LIVE_W * 4) as usize)
        .expect("a valid frame");
    (source, Some(writer))
}

/// Places its one child at its own origin, [`LIVE_BOX`] in size.
#[derive(Debug)]
struct Holder {
    child: WidgetId,
}

impl Widget for Holder {
    fn build(&mut self, _ctx: &mut BuildContext) -> Vec<WidgetId> {
        vec![self.child]
    }
    fn layout_response(&self, proposal: SizeProposal, _ctx: &LayoutContext) -> LayoutResponse {
        proposal.resolve(0.0, 0.0).into()
    }
    fn place_children(
        &self,
        bounds: teksilo_canvas::Rect,
        _proposal: SizeProposal,
        children: &mut [WidgetPlacement],
        _ctx: &LayoutContext,
    ) {
        for child in children.iter_mut() {
            child.origin = teksilo_canvas::Point::new(bounds.x, bounds.y);
            child.size = teksilo_canvas::Size::new(LIVE_BOX.0, LIVE_BOX.1);
        }
    }
    fn children(&self) -> Vec<WidgetId> {
        vec![self.child]
    }
}

/// An 800 × 600 tree showing `source` with `fit` and `orientation`, under a
/// transform of `over`, in a [`LIVE_BOX`] box at (310, 210) of its own
/// space: the tree, the picture's node, its probe's node and the probe's
/// log.
fn live_picture(
    over: Over,
    (source, writer): (
        LiveImageSource,
        Option<teksilo_canvas::live_image::LiveImageWriter>,
    ),
    fit: ImageFit,
    orientation: ImageOrientation,
) -> (WidgetTree, NodeRef, NodeRef, Signal<Vec<String>>) {
    let probe = InputProbe::new("over the picture").taking_every_contact();
    let log = probe.log();
    let mut tree = WidgetTree::new();
    let probe = tree.add(probe);
    let picture = tree.add(LivePicture {
        _writer: writer,
        source,
        fit,
        orientation,
        signals: teksilo_core::LiveImageSignals::default(),
        attachment: None,
        probe,
    });
    let holder = tree.add(Holder { child: picture });
    let framed = tree.add(Framed {
        over,
        child: holder,
        transform: None,
    });
    tree.add(Placed { child: framed });
    tree.layout(SizeProposal::exact(800.0, 600.0));
    tree.layout(SizeProposal::exact(800.0, 600.0));
    (tree, node_ref(picture), node_ref(probe), log)
}

fn widget_of(node: NodeRef) -> WidgetId {
    teksilo_core::accessibility::node_id_to_widget_id_maybe(accesskit::NodeId(node))
        .expect("a widget's node")
}

fn source_click(node: Option<NodeRef>, source: [u32; 2]) -> AutomationOp {
    AutomationOp::InjectPointer {
        node,
        x: None,
        y: None,
        source: Some(source),
        action: PointerAction::Click,
        button: PointerButtonDto::Primary,
        kind: PointerKindDto::Mouse,
        pointer_id: None,
        pressure: None,
        tilt: None,
        ctrl: false,
        shift: false,
        alt: false,
        meta: false,
        command: false,
    }
}

fn map_op(
    node: NodeRef,
    source: Option<[u32; 2]>,
    source_rect: Option<[u32; 4]>,
    window: Option<[f32; 2]>,
) -> AutomationOp {
    AutomationOp::LiveImageMap {
        node,
        source,
        source_rect,
        window,
    }
}

fn expect_err(reply: AutomationReply, code: &str) -> String {
    match reply {
        AutomationReply::Err { code: got, message } => {
            assert_eq!(got, code, "{message}");
            message
        }
        other => panic!("expected {code}, got {other:?}"),
    }
}

fn map_reply(reply: AutomationReply) -> LiveImageMapReply {
    match reply {
        AutomationReply::Ok { data } => serde_json::from_value(data).expect("a map reply"),
        other => panic!("expected a map, got {other:?}"),
    }
}

/// The four corner pixels and the centre one.
const AIMED: [[u32; 2]; 5] = [
    [0, 0],
    [LIVE_W - 1, 0],
    [0, LIVE_H - 1],
    [LIVE_W - 1, LIVE_H - 1],
    [LIVE_W / 2, LIVE_H / 2],
];

/// AC20. A press aimed at a source pixel reaches the handler at a local point
/// the placement maps back to that pixel: at the four corners and the centre,
/// in both orientations, outside any transform and under a scale, a rotation
/// and a scene's view transform.
#[test]
fn a_press_at_a_source_pixel_lands_where_that_pixel_is_shown() {
    for over in OVERS {
        for orientation in [ImageOrientation::Normal, ImageOrientation::Rotate90] {
            let (mut tree, picture, _, log) =
                live_picture(over, live_source(true), ImageFit::Contain, orientation);
            let geometry = tree
                .live_image_geometry(widget_of(picture))
                .expect("laid out");
            for pixel in AIMED {
                log.set(Vec::new());
                let reply = run(&mut tree, &source_click(Some(picture), pixel));
                assert!(
                    reply.is_ok(),
                    "{over:?} {orientation:?} {pixel:?}: {reply:?}"
                );
                let downs = positions(&log.get(), "down");
                assert_eq!(downs.len(), 1, "{over:?} {orientation:?}: {:?}", log.get());
                let back = geometry.map_to_source(downs[0]);
                assert_eq!(
                    back,
                    Some((pixel[0], pixel[1])),
                    "{over:?} {orientation:?} {pixel:?}: the press landed at {:?}",
                    downs[0]
                );
            }
        }
    }
}

/// `long_press` and each touch step take `source` too.
#[test]
fn a_long_press_and_a_touch_step_take_a_source_pixel() {
    let (mut tree, picture, _, log) = live_picture(
        Over::Rotate(std::f32::consts::FRAC_PI_2),
        live_source(true),
        ImageFit::Contain,
        ImageOrientation::Normal,
    );
    let geometry = tree
        .live_image_geometry(widget_of(picture))
        .expect("laid out");
    let reply = run(
        &mut tree,
        &AutomationOp::LongPress {
            x: None,
            y: None,
            source: Some([10, 20]),
            node: Some(picture),
            kind: PointerKindDto::Touch,
        },
    );
    assert!(reply.is_ok(), "{reply:?}");
    let held = positions(&log.get(), "down");
    assert_eq!(geometry.map_to_source(held[0]), Some((10, 20)));

    log.set(Vec::new());
    let step = |phase, pixel| TouchStep {
        contact: 0,
        phase,
        x: None,
        y: None,
        source: Some(pixel),
        advance_ms: 0,
        node: Some(picture),
    };
    let reply = run(
        &mut tree,
        &AutomationOp::InjectTouchSequence {
            steps: vec![
                step(TouchPhaseDto::Down, [5, 5]),
                step(TouchPhaseDto::Move, [60, 40]),
                step(TouchPhaseDto::Up, [60, 40]),
            ],
        },
    );
    assert!(reply.is_ok(), "{reply:?}");
    let seen = log.get();
    let (downs, ups) = (positions(&seen, "down"), positions(&seen, "up"));
    assert_eq!(geometry.map_to_source(downs[0]), Some((5, 5)), "{seen:?}");
    assert_eq!(geometry.map_to_source(ups[0]), Some((60, 40)), "{seen:?}");
}

/// A pixel outside the source, one the fit crops out of view, a node that
/// shows no live picture, a `source` without a `node`, and `x`/`y` given
/// alongside `source` or not at all are each refused, and nothing is
/// dispatched.
#[test]
fn a_source_pixel_that_cannot_be_aimed_at_is_refused() {
    let (mut tree, picture, probe, log) = live_picture(
        Over::Nothing,
        live_source(true),
        ImageFit::Cover,
        ImageOrientation::Rotate90,
    );
    // Turned a quarter, 64 × 96 covers the 120 × 80 box at 120 × 180: the
    // displayed top and bottom rows are cropped. Rotated a quarter clockwise,
    // the source's column 0 is displayed at the top.
    let message = expect_err(
        run(&mut tree, &source_click(Some(picture), [0, 32])),
        codes::BAD_ARGUMENT,
    );
    assert!(message.contains("cropped"), "{message}");
    assert!(
        run(
            &mut tree,
            &source_click(Some(picture), [LIVE_W / 2, LIVE_H / 2])
        )
        .is_ok(),
        "the centre shows"
    );
    log.set(Vec::new());

    let message = expect_err(
        run(&mut tree, &source_click(Some(picture), [LIVE_W, 0])),
        codes::BAD_ARGUMENT,
    );
    assert!(message.contains("outside"), "{message}");
    let message = expect_err(
        run(&mut tree, &source_click(Some(probe), [1, 1])),
        codes::BAD_ARGUMENT,
    );
    assert!(message.contains("no live picture"), "{message}");
    let message = expect_err(
        run(&mut tree, &source_click(None, [1, 1])),
        codes::BAD_ARGUMENT,
    );
    assert!(message.contains("needs the `node`"), "{message}");
    for (x, y, source) in [
        (Some(1.0), Some(1.0), Some([1, 1])),
        (None, None, None),
        (Some(1.0), None, None),
    ] {
        let mut op = source_click(Some(picture), [1, 1]);
        if let AutomationOp::InjectPointer {
            x: ox,
            y: oy,
            source: os,
            ..
        } = &mut op
        {
            (*ox, *oy, *os) = (x, y, source);
        }
        let message = expect_err(run(&mut tree, &op), codes::BAD_ARGUMENT);
        assert!(message.contains("one of the two"), "{message}");
    }
    assert!(log.get().is_empty(), "nothing dispatched: {:?}", log.get());
}

/// Holds the picture at [`LIVE_BOX`] with its right half past its own box
/// (clipped, or not), and a cover over the quarter of the picture at its
/// left edge, laid after it so a press there reaches the cover.
#[derive(Debug)]
struct Peephole {
    picture: WidgetId,
    cover: WidgetId,
    clips: bool,
}

impl Widget for Peephole {
    fn build(&mut self, _ctx: &mut BuildContext) -> Vec<WidgetId> {
        self.children()
    }
    fn layout_response(&self, proposal: SizeProposal, _ctx: &LayoutContext) -> LayoutResponse {
        proposal.resolve(0.0, 0.0).into()
    }
    fn place_children(
        &self,
        bounds: teksilo_canvas::Rect,
        _proposal: SizeProposal,
        children: &mut [WidgetPlacement],
        _ctx: &LayoutContext,
    ) {
        let left = bounds.x + bounds.width - LIVE_BOX.0 / 2.0;
        for child in children.iter_mut() {
            let width = if child.id == self.picture {
                LIVE_BOX.0
            } else {
                LIVE_BOX.0 / 4.0
            };
            child.origin = teksilo_canvas::Point::new(left, bounds.y);
            child.size = teksilo_canvas::Size::new(width, LIVE_BOX.1);
        }
    }
    fn children(&self) -> Vec<WidgetId> {
        vec![self.picture, self.cover]
    }
    fn clips_children(&self) -> bool {
        self.clips
    }
}

/// A source pixel a press would not reach is refused as a cropped one is:
/// one past an ancestor's box, clipped by it or not, and one under a widget
/// drawn over the picture, each naming what the press would reach instead;
/// for a mouse, a long press and a touch step alike. A pixel in the part
/// that shows is pressed as before.
#[test]
fn a_source_pixel_a_press_would_not_reach_is_refused() {
    for clips in [false, true] {
        let probe = InputProbe::new("over the picture").taking_every_contact();
        let log = probe.log();
        let cover = InputProbe::new("over the picture's left edge").taking_every_contact();
        let covered = cover.log();
        let mut tree = WidgetTree::new();
        let probe = tree.add(probe);
        let (source, writer) = live_source(true);
        let picture = tree.add(LivePicture {
            source,
            _writer: writer,
            fit: ImageFit::Contain,
            orientation: ImageOrientation::Normal,
            signals: teksilo_core::LiveImageSignals::default(),
            attachment: None,
            probe,
        });
        let cover = tree.add(cover);
        let peephole = tree.add(Peephole {
            picture,
            cover,
            clips,
        });
        let framed = tree.add(Framed {
            over: Over::Nothing,
            child: peephole,
            transform: None,
        });
        tree.add(Placed { child: framed });
        tree.layout(SizeProposal::exact(800.0, 600.0));
        tree.layout(SizeProposal::exact(800.0, 600.0));
        let (picture, cover) = (node_ref(picture), node_ref(cover));

        // 96 source columns over the picture's 120 dp, its left edge 60 dp
        // before the end of its holder's box: columns up to 23 lie under the
        // cover's 30 dp, 24 to 47 show, and from 48 on they are past the box.
        let reply = run(&mut tree, &source_click(Some(picture), [40, 32]));
        assert!(
            reply.is_ok(),
            "clips {clips}: a pixel that shows: {reply:?}"
        );
        assert_eq!(positions(&log.get(), "down").len(), 1, "{:?}", log.get());
        log.set(Vec::new());

        let message = expect_err(
            run(&mut tree, &source_click(Some(picture), [60, 32])),
            codes::BAD_ARGUMENT,
        );
        assert!(message.contains("is hidden"), "clips {clips}: {message}");
        let message = expect_err(
            run(&mut tree, &source_click(Some(picture), [10, 32])),
            codes::BAD_ARGUMENT,
        );
        assert!(
            message.contains(&format!("reaches node {cover}")),
            "clips {clips}: {message}"
        );
        expect_err(
            run(
                &mut tree,
                &AutomationOp::LongPress {
                    x: None,
                    y: None,
                    source: Some([60, 32]),
                    node: Some(picture),
                    kind: PointerKindDto::Touch,
                },
            ),
            codes::BAD_ARGUMENT,
        );
        let down = |pixel| TouchStep {
            contact: 0,
            phase: TouchPhaseDto::Down,
            x: None,
            y: None,
            source: Some(pixel),
            advance_ms: 0,
            node: Some(picture),
        };
        expect_err(
            run(
                &mut tree,
                &AutomationOp::InjectTouchSequence {
                    steps: vec![down([40, 32]), down([10, 32])],
                },
            ),
            codes::BAD_ARGUMENT,
        );
        assert!(
            log.get().is_empty() && covered.get().is_empty(),
            "clips {clips}: nothing dispatched: {:?} {:?}",
            log.get(),
            covered.get()
        );
    }
}

/// A 4 dp grip just past the picture's right edge whose hit reaches 9 dp
/// back over it for a finger or a stylus, as a splitter's does, and not at
/// all for a mouse.
#[derive(Debug)]
struct Grip;

impl Widget for Grip {
    fn layout_response(&self, proposal: SizeProposal, _ctx: &LayoutContext) -> LayoutResponse {
        proposal.resolve(0.0, 0.0).into()
    }
    fn hit_outset(
        &self,
        kind: teksilo_tokens::PointerKind,
        _tokens: &teksilo_tokens::InputTokens,
    ) -> teksilo_canvas::EdgeInsets {
        if kind.is_direct() {
            teksilo_canvas::EdgeInsets {
                leading: 9.0,
                ..teksilo_canvas::EdgeInsets::ZERO
            }
        } else {
            teksilo_canvas::EdgeInsets::ZERO
        }
    }
}

/// Places the picture at its origin, [`LIVE_BOX`] in size, and [`Grip`]
/// right after it.
#[derive(Debug)]
struct GripBeside {
    picture: WidgetId,
    grip: WidgetId,
}

impl Widget for GripBeside {
    fn build(&mut self, _ctx: &mut BuildContext) -> Vec<WidgetId> {
        self.children()
    }
    fn layout_response(&self, proposal: SizeProposal, _ctx: &LayoutContext) -> LayoutResponse {
        proposal.resolve(0.0, 0.0).into()
    }
    fn place_children(
        &self,
        bounds: teksilo_canvas::Rect,
        _proposal: SizeProposal,
        children: &mut [WidgetPlacement],
        _ctx: &LayoutContext,
    ) {
        for child in children.iter_mut() {
            let (x, width) = if child.id == self.picture {
                (bounds.x, LIVE_BOX.0)
            } else {
                (bounds.x + LIVE_BOX.0, 4.0)
            };
            child.origin = teksilo_canvas::Point::new(x, bounds.y);
            child.size = teksilo_canvas::Size::new(width, LIVE_BOX.1);
        }
    }
    fn children(&self) -> Vec<WidgetId> {
        vec![self.picture, self.grip]
    }
}

/// Whether a press reaches the picture is asked for the pointer that
/// presses: the last column is under a grip's hit for a finger, and not for
/// a mouse.
#[test]
fn a_source_pixel_is_tested_for_the_pointer_that_presses_it() {
    let probe = InputProbe::new("over the picture").taking_every_contact();
    let log = probe.log();
    let mut tree = WidgetTree::new();
    let probe = tree.add(probe);
    let (source, writer) = live_source(true);
    let picture = tree.add(LivePicture {
        source,
        _writer: writer,
        fit: ImageFit::Contain,
        orientation: ImageOrientation::Normal,
        signals: teksilo_core::LiveImageSignals::default(),
        attachment: None,
        probe,
    });
    let grip = tree.add(Grip);
    let beside = tree.add(GripBeside { picture, grip });
    let framed = tree.add(Framed {
        over: Over::Nothing,
        child: beside,
        transform: None,
    });
    tree.add(Placed { child: framed });
    tree.layout(SizeProposal::exact(800.0, 600.0));
    tree.layout(SizeProposal::exact(800.0, 600.0));
    let (picture, grip) = (node_ref(picture), node_ref(grip));

    let last = [LIVE_W - 1, LIVE_H / 2];
    let reply = run(&mut tree, &source_click(Some(picture), last));
    assert!(reply.is_ok(), "a mouse reaches the last column: {reply:?}");
    assert_eq!(positions(&log.get(), "down").len(), 1, "{:?}", log.get());
    log.set(Vec::new());

    let mut touch = source_click(Some(picture), last);
    if let AutomationOp::InjectPointer { kind, .. } = &mut touch {
        *kind = PointerKindDto::Touch;
    }
    let message = expect_err(run(&mut tree, &touch), codes::BAD_ARGUMENT);
    assert!(
        message.contains(&format!("reaches node {grip}")),
        "{message}"
    );
    let reply = run(&mut tree, &{
        let mut op = touch.clone();
        if let AutomationOp::InjectPointer { source, .. } = &mut op {
            *source = Some([LIVE_W / 2, LIVE_H / 2]);
        }
        op
    });
    assert!(reply.is_ok(), "a finger reaches the centre: {reply:?}");
}

/// Before its source has a size a live picture has no placement: `NO_GEOMETRY`
/// from the map and from aiming, not a refusal of the node.
#[test]
fn a_picture_with_no_size_has_no_geometry() {
    let (mut tree, picture, _, log) = live_picture(
        Over::Nothing,
        live_source(false),
        ImageFit::Contain,
        ImageOrientation::Normal,
    );
    expect_err(
        run(&mut tree, &map_op(picture, None, None, None)),
        codes::NO_GEOMETRY,
    );
    expect_err(
        run(&mut tree, &source_click(Some(picture), [0, 0])),
        codes::NO_GEOMETRY,
    );
    assert!(log.get().is_empty());
}

/// `live_image_map` goes from a source pixel to the window and back: the
/// point it gives for a pixel maps back to that pixel, the whole source's
/// rect is the content's, and a point on the letterbox is no pixel. In both
/// orientations and under every transform.
#[test]
fn the_map_round_trips_a_source_pixel_through_the_window() {
    for over in OVERS {
        for orientation in [ImageOrientation::Normal, ImageOrientation::Rotate90] {
            let (mut tree, picture, _, _) =
                live_picture(over, live_source(true), ImageFit::Contain, orientation);
            for pixel in AIMED {
                let there = map_reply(run(&mut tree, &map_op(picture, Some(pixel), None, None)));
                let point = there.source_point.expect("asked for");
                let back = map_reply(run(&mut tree, &map_op(picture, None, None, Some(point))));
                assert_eq!(
                    back.pixel,
                    Some(Some(pixel)),
                    "{over:?} {orientation:?} {pixel:?} at {point:?}"
                );
            }
            let whole = map_reply(run(
                &mut tree,
                &map_op(picture, None, Some([0, 0, LIVE_W, LIVE_H]), None),
            ));
            let rect = whole.source_window_rect.expect("asked for");
            let close = |a: f64, b: f64| (a - b).abs() < 1e-3;
            assert!(
                close(rect.x, whole.content.x)
                    && close(rect.y, whole.content.y)
                    && close(rect.width, whole.content.width)
                    && close(rect.height, whole.content.height),
                "{over:?} {orientation:?}: {rect:?} against {:?}",
                whole.content
            );
            assert_eq!(whole.source_size, [LIVE_W, LIVE_H]);
            assert_eq!(whole.pixel, None, "no point asked");
            match orientation {
                ImageOrientation::Rotate90 => {
                    assert_eq!(whole.displayed_size, [LIVE_H, LIVE_W]);
                    assert_eq!(whole.orientation, "rotate_90");
                }
                _ => {
                    assert_eq!(whole.displayed_size, [LIVE_W, LIVE_H]);
                    assert_eq!(whole.orientation, "normal");
                }
            }
        }
    }

    // 64 × 96 contained in 120 × 80 shows at 53⅓ × 80, from x 33⅓ of the
    // box, which sits at (310, 210) in the window.
    let (mut tree, picture, _, _) = live_picture(
        Over::Nothing,
        live_source(true),
        ImageFit::Contain,
        ImageOrientation::Rotate90,
    );
    let bar = map_reply(run(
        &mut tree,
        &map_op(picture, None, None, Some([315.0, 250.0])),
    ));
    assert_eq!(bar.pixel, Some(None), "the letterbox");
    let visible = bar.visible.expect("it shows");
    assert!(
        (visible.x - (310.0 + 100.0 / 3.0)).abs() < 1e-3
            && (visible.width - 160.0 / 3.0).abs() < 1e-3,
        "{visible:?}"
    );
}

/// `live_image_map` refuses an absent node, a node that shows no live
/// picture, and a source pixel or rect outside the source.
#[test]
fn the_map_refuses_what_it_cannot_answer() {
    let (mut tree, picture, probe, _) = live_picture(
        Over::Nothing,
        live_source(true),
        ImageFit::Contain,
        ImageOrientation::Normal,
    );
    expect_err(
        run(&mut tree, &map_op(999_999, None, None, None)),
        codes::NOT_FOUND,
    );
    expect_err(
        run(&mut tree, &map_op(probe, None, None, None)),
        codes::BAD_ARGUMENT,
    );
    expect_err(
        run(&mut tree, &map_op(picture, Some([0, LIVE_H]), None, None)),
        codes::BAD_ARGUMENT,
    );
    expect_err(
        run(
            &mut tree,
            &map_op(picture, None, Some([LIVE_W - 1, 0, 2, 1]), None),
        ),
        codes::BAD_ARGUMENT,
    );
}

/// `live_image_stats` answers the source's and the attachment's counters,
/// and leaves the window's half to its host; `with_window_stats` adds it to
/// a stats reply and passes anything else through.
#[test]
fn live_image_stats_answer_the_tree_half() {
    let (source, writer) = live_source(true);
    let (mut tree, picture, probe, _) = live_picture(
        Over::Nothing,
        (source.clone(), writer),
        ImageFit::Contain,
        ImageOrientation::Normal,
    );
    let reply = run(&mut tree, &AutomationOp::LiveImageStats { node: picture });
    let AutomationReply::Ok { data } = reply.clone() else {
        panic!("{reply:?}");
    };
    let stats: LiveImageStatsReply = serde_json::from_value(data).expect("a stats reply");
    assert_eq!(stats.source.generation, 1);
    assert_eq!(stats.source.attachments, 1);
    assert_eq!((stats.textures, stats.wakes), (None, None));
    expect_err(
        run(&mut tree, &AutomationOp::LiveImageStats { node: probe }),
        codes::BAD_ARGUMENT,
    );
    expect_err(
        run(&mut tree, &AutomationOp::LiveImageStats { node: 999_999 }),
        codes::NOT_FOUND,
    );

    let wakes = LiveWakeStatsDto {
        wakes: 4,
        wakes_dropped_hidden: 1,
        window_hidden: true,
    };
    let textures = teksilo_canvas::live_image::LiveTextureStats::default();
    let AutomationReply::Ok { data } = crate::with_window_stats(reply, Some(textures), Some(wakes))
    else {
        panic!("still a reply");
    };
    let full: LiveImageStatsReply = serde_json::from_value(data).expect("a stats reply");
    assert_eq!(full.source, stats.source);
    assert_eq!(full.textures, Some(textures.into()));
    assert_eq!(full.wakes, Some(wakes));

    let other = AutomationReply::ok_json(&serde_json::json!({"unrelated": true}));
    assert_eq!(
        crate::with_window_stats(other.clone(), Some(textures), Some(wakes)),
        other
    );
    let refused = AutomationReply::err(codes::NOT_FOUND, "gone");
    assert_eq!(
        crate::with_window_stats(refused.clone(), Some(textures), Some(wakes)),
        refused
    );
}

/// A screenshot's `live_images`: the generation the render drew and the
/// picture's rect in the image's pixels, scaled, relative to the image's
/// region and cut to it; nothing for a picture outside the region.
#[test]
fn a_screenshot_records_the_pictures_it_shows() {
    let (source, writer) = live_source(true);
    let (mut tree, picture, _, _) = live_picture(
        Over::Nothing,
        (source.clone(), writer),
        ImageFit::Contain,
        ImageOrientation::Normal,
    );
    let frame = tree.render();
    let mut mirror = teksilo_canvas::live_image::testing::LiveImageMirror::new();
    mirror.consume(&frame);
    // 96 × 64 contained in 120 × 80 at (310, 210) fills it: no letterbox.
    let full = crate::live_image_shots(
        &tree,
        &frame,
        mirror.decisions(),
        1.0,
        PixelRect::full(800, 600),
    );
    assert_eq!(
        full,
        vec![LiveImageShot {
            node: picture,
            generation: 1,
            deferred: false,
            rect: [310, 210, 120, 80],
        }]
    );
    // At scale 2, of a region starting inside the picture.
    let cut = crate::live_image_shots(
        &tree,
        &frame,
        mirror.decisions(),
        2.0,
        PixelRect::new(700, 500, 1000, 700),
    );
    // 620..860 by 420..580, cut at (700, 500).
    assert_eq!(cut[0].rect, [0, 0, 160, 80]);
    let elsewhere = crate::live_image_shots(
        &tree,
        &frame,
        mirror.decisions(),
        1.0,
        PixelRect::new(0, 0, 100, 100),
    );
    assert!(elsewhere.is_empty(), "{elsewhere:?}");

    // A later commit, drawn: the record follows what the render drew.
    let px = vec![10u8; (LIVE_W * LIVE_H * 4) as usize];
    source
        .writer()
        .write_frame(LIVE_W, LIVE_H, &px, (LIVE_W * 4) as usize)
        .expect("a valid frame");
    tree.layout(SizeProposal::exact(800.0, 600.0));
    let frame = tree.render();
    mirror.consume(&frame);
    let shots = crate::live_image_shots(
        &tree,
        &frame,
        mirror.decisions(),
        1.0,
        PixelRect::full(800, 600),
    );
    assert_eq!(shots[0].generation, 2);
}

/// A focusable widget that records the origin of every IME commit it gets.
#[derive(Debug)]
struct ImeRecorder {
    seen: Signal<Vec<teksilo_core::ImeOrigin>>,
}

impl Widget for ImeRecorder {
    fn build(&mut self, ctx: &mut BuildContext) -> Vec<WidgetId> {
        let seen = self.seen.clone();
        ctx.apply_self_handlers(
            HandlerSet::new()
                .focusable(true)
                .on_key(move |event, _ctx| {
                    if let WidgetEvent::ImeCommit { origin, .. } = event {
                        let mut v = seen.get();
                        v.push(*origin);
                        seen.set(v);
                        return EventResponse::Handled;
                    }
                    EventResponse::Ignored
                }),
        );
        vec![]
    }
    fn layout_response(&self, proposal: SizeProposal, _ctx: &LayoutContext) -> LayoutResponse {
        proposal.resolve(0.0, 0.0).into()
    }
}

/// **`type_ime` commits with the origin it is given, composition when it names none.**
#[test]
fn type_ime_origin_reaches_the_dispatched_commit() {
    use teksilo_core::ImeOrigin as O;
    let seen = Signal::new(Vec::new());
    let mut tree = WidgetTree::new();
    let id = tree.add(ImeRecorder { seen: seen.clone() });
    tree.layout(SizeProposal::exact(100.0, 100.0));
    let node = teksilo_core::accessibility::widget_id_to_node_id(id).0;
    let mut ops = RecordingWindowOps::new();

    let old: AutomationOp =
        serde_json::from_value(serde_json::json!({"TypeIme": {"node": node, "commit": "a"}}))
            .expect("a request without origin still parses");
    for (op, expected) in [
        (old, O::Composition),
        (op_with(node, ImeOriginDto::Dictation), O::Dictation),
        (op_with(node, ImeOriginDto::WritingTools), O::WritingTools),
        (op_with(node, ImeOriginDto::Insertion), O::Insertion),
    ] {
        let before = seen.get().len();
        let reply = execute(&mut tree, &mut ops, &op, &default_settle());
        assert!(reply.is_ok(), "{reply:?}");
        assert_eq!(seen.get().get(before), Some(&expected));
    }
}

fn op_with(node: u64, origin: ImeOriginDto) -> AutomationOp {
    AutomationOp::TypeIme {
        node,
        preedit: None,
        commit: Some("x".into()),
        origin,
    }
}

/// A widget that moves focus after its build, from a post-mount action, as
/// `DockingModel::focus_dock` does: each bump of `request` rebuilds it, and
/// the rebuild asks for focus on `target`.
#[derive(Debug)]
struct FocusAfterMount {
    request: Signal<u64>,
    target: WidgetId,
}

impl Widget for FocusAfterMount {
    fn build(&mut self, ctx: &mut BuildContext) -> Vec<WidgetId> {
        self.request
            .bind_to(ctx.self_id(), ctx.binding_registry(), BindingLevel::Rebuild);
        if self.request.get() > 0 {
            let target = self.target;
            ctx.run_after_mount(move |ectx| ectx.request_focus(target));
        }
        Vec::new()
    }

    fn layout_response(&self, _proposal: SizeProposal, _ctx: &LayoutContext) -> LayoutResponse {
        teksilo_canvas::Size::ZERO.into()
    }
}

/// The app loop drains post-mount actions each iteration; a settle must too,
/// or a focus move made there (`focus_dock` through the MCP server or the
/// probe harness) never happens in a headless tree, and a live bridge's reply
/// is read before it.
#[test]
fn a_settle_runs_the_post_mount_actions() {
    let mut tree = WidgetTree::new();
    let target = tree.add(Probe::new(accesskit::Role::Button, "Target"));
    let request = Signal::new(0_u64);
    tree.add(FocusAfterMount {
        request: request.clone(),
        target,
    });
    tree.layout(SizeProposal::exact(400.0, 300.0));
    assert_ne!(tree.focused(), Some(target));
    request.set(1);
    let mut ops = RecordingWindowOps::new();
    let reply = execute(
        &mut tree,
        &mut ops,
        &AutomationOp::Settle,
        &default_settle(),
    );
    assert!(reply.is_ok());
    assert_eq!(tree.focused(), Some(target), "the queued focus move ran");
    assert!(!tree.has_pending_mount_actions());
}

// ---------------------------------------------------------------------------
// Content language
// ---------------------------------------------------------------------------

/// A label with text runs, the shape every visible label has.
#[derive(Debug)]
struct RunLabel(&'static str);

impl Widget for RunLabel {
    fn layout_response(&self, proposal: SizeProposal, _ctx: &LayoutContext) -> LayoutResponse {
        proposal.resolve(0.0, 0.0).into()
    }
    fn accessibility(&self, builder: &mut teksilo_core::accessibility::AccessNodeBuilder) {
        use teksilo_core::accessibility::text_runs::{TextRunSource, push_text_runs};
        builder.set_role(accesskit::Role::Label);
        builder.set_name(self.0);
        push_text_runs(builder, None, &TextRunSource::flat(self.0, 0));
    }
}

/// A French window holding a label declared Japanese and one that declares
/// nothing.
fn french_window_with_a_japanese_label() -> (WidgetTree, WidgetId, WidgetId) {
    let mut tree = WidgetTree::new();
    tree.set_locale("fr-FR".to_owned());
    let ja = tree.add(
        RunLabel("日本語")
            .content_language(teksilo_core::language::LanguageTag::parse("ja").unwrap()),
    );
    let fr = tree.add(RunLabel("français"));
    tree.layout(SizeProposal::exact(400.0, 300.0));
    (tree, ja, fr)
}

#[test]
fn a_snapshot_states_a_language_only_where_one_was_declared() {
    let (mut tree, ja, fr) = french_window_with_a_japanese_label();
    assert_valid(&mut tree);
    let reply = run(&mut tree, &AutomationOp::SnapshotTree { max_depth: None });
    let AutomationReply::Ok { data } = reply else {
        panic!("{reply:?}");
    };
    let nodes: Vec<SemanticNode> = serde_json::from_value(data["nodes"].clone()).unwrap();
    let find = |id: WidgetId| nodes.iter().find(|n| n.id == node_ref(id)).unwrap();

    let ja_node = find(ja);
    assert_eq!(ja_node.language.as_deref(), Some("ja"));
    assert_eq!(
        ja_node.text.as_ref().and_then(|t| t.language.as_deref()),
        Some("ja")
    );
    let fr_node = find(fr);
    assert_eq!(fr_node.language, None, "nothing was declared on it");
    assert_eq!(
        fr_node.text.as_ref().and_then(|t| t.language.as_deref()),
        Some("fr-FR"),
        "its text is read in the window's locale"
    );
    let root = nodes
        .iter()
        .find(|n| Some(n.id) == data["root"].as_u64())
        .unwrap();
    assert_eq!(
        root.language, None,
        "the root's locale is not a declaration"
    );
}

#[test]
fn find_node_matches_the_language_a_node_is_read_in() {
    let (mut tree, ja, fr) = french_window_with_a_japanese_label();
    let find = |tree: &mut WidgetTree, language: &str| {
        let reply = run(
            tree,
            &AutomationOp::FindNode {
                role: Some("Label".into()),
                label: None,
                language: Some(language.into()),
            },
        );
        let AutomationReply::Ok { data } = reply else {
            panic!("{reply:?}");
        };
        data["node"].as_u64()
    };
    assert_eq!(find(&mut tree, "ja"), Some(node_ref(ja)));
    assert_eq!(
        find(&mut tree, "JA"),
        Some(node_ref(ja)),
        "case does not matter"
    );
    assert_eq!(
        find(&mut tree, "fr-fr"),
        Some(node_ref(fr)),
        "an inherited language matches"
    );
    assert_eq!(find(&mut tree, "ar"), None);
}

#[test]
fn language_equals_asserts_the_language_a_node_is_read_in() {
    let (mut tree, ja, fr) = french_window_with_a_japanese_label();
    let assert_language = |tree: &mut WidgetTree, id: WidgetId, value: &str| {
        run(
            tree,
            &AutomationOp::AssertNode {
                node: node_ref(id),
                assertion: Assertion::LanguageEquals {
                    value: value.into(),
                },
            },
        )
    };
    assert!(assert_language(&mut tree, ja, "ja").is_ok());
    assert!(assert_language(&mut tree, fr, "fr-FR").is_ok());
    let fail = assert_language(&mut tree, fr, "ja");
    let AutomationReply::Err { code, message } = fail else {
        panic!("{fail:?}");
    };
    assert_eq!(code, codes::ASSERTION_FAILED);
    assert!(
        message.contains("fr-FR") && message.contains("ja"),
        "{message}"
    );
}
