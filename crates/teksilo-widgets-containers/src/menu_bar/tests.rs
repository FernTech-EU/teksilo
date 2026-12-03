// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! Tests for [`MenuBar`].
use super::*;
use crate::menu_item::MenuItem;
use crate::menu_list::MenuList;
use teksilo_core::accesskit::Role;
use teksilo_core::widget_id::WidgetId;
use teksilo_core::widget_tree::WidgetTree;
use teksilo_core::window::state::WindowStateInit;
use teksilo_core::window::{TeksiloWindowId, WindowPlacement, WindowState};
use teksilo_i18n::lit;

fn tree_with_window() -> WidgetTree {
    let mut t = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    t.set_window_state(WindowState::new(WindowStateInit {
        id: TeksiloWindowId::new(1),
        string_id: Some("test".to_string()),
        placement: WindowPlacement::Floating,
        title: "Test".to_string(),
        size: (800, 600),
        position: (0, 0),
        focused: false,
        resizable: true,
        always_on_top: false,
    }));
    t
}

/// Total active widgets whose concrete type name contains `needle`.
fn count_by_type(t: &WidgetTree, needle: &str) -> u32 {
    t.widget_type_histogram()
        .iter()
        .filter(|(name, _)| name.contains(needle))
        .map(|(_, n)| *n)
        .sum()
}

/// Distinctly-typed leaf used to prove a leading/trailing slot's
/// content survives a rebuild (its type can't collide with the bar's
/// own internal widgets).
#[derive(Debug)]
struct SlotMarker;
impl Widget for SlotMarker {
    fn layout_response(
        &self,
        proposal: SizeProposal,
        _ctx: &LayoutContext,
    ) -> teksilo_core::widget::LayoutResponse {
        proposal.resolve(12.0, 12.0).into()
    }
}

/// Slot leaf that records how many times it was built and its widget id —
/// to prove a stateful slot is *preserved* (built once, same instance),
/// not rebuilt, across a MenuBar rebuild.
#[derive(Debug)]
struct CountingSlot {
    builds: std::rc::Rc<std::cell::Cell<u32>>,
    id_out: std::rc::Rc<std::cell::Cell<Option<WidgetId>>>,
}
impl Widget for CountingSlot {
    fn build(&mut self, ctx: &mut BuildContext) -> Vec<WidgetId> {
        self.builds.set(self.builds.get() + 1);
        self.id_out.set(Some(ctx.self_id()));
        vec![]
    }
    fn layout_response(
        &self,
        proposal: SizeProposal,
        _ctx: &LayoutContext,
    ) -> teksilo_core::widget::LayoutResponse {
        proposal.resolve(12.0, 12.0).into()
    }
}

fn first_descendant_with_role(t: &WidgetTree, from: WidgetId, role: Role) -> Option<WidgetId> {
    let mut queue = std::collections::VecDeque::new();
    queue.push_back(from);
    while let Some(id) = queue.pop_front() {
        if t.accessibility_node(id).role() == role {
            return Some(id);
        }
        for child in t.children(id) {
            queue.push_back(child);
        }
    }
    None
}

fn collect_descendants_with_role(t: &WidgetTree, from: WidgetId, role: Role) -> Vec<WidgetId> {
    let mut queue = std::collections::VecDeque::new();
    let mut out = Vec::new();
    queue.push_back(from);
    while let Some(id) = queue.pop_front() {
        if t.accessibility_node(id).role() == role {
            out.push(id);
        }
        for child in t.children(id) {
            queue.push_back(child);
        }
    }
    out
}

/// Collect the RGB (0..=255) of every glyph painted by a one-pass
/// render of a light-themed MenuBar carrying `&File` / `&Edit`. In a
/// bare tree the only text is the two trigger labels, so the returned
/// colours ARE the trigger label colours. `use_model` switches between
/// the direct `.menu()` builder and the `from_model` path.
fn light_menubar_trigger_glyph_rgb(use_model: bool) -> Vec<[u32; 3]> {
    let mut t = WidgetTree::new()
        .with_theme(teksilo_core::presets::intui::light())
        .with_text_backend(std::rc::Rc::new(std::cell::RefCell::new(
            teksilo_canvas::MockTextBackend::new(),
        )));
    t.set_window_state(WindowState::new(WindowStateInit {
        id: TeksiloWindowId::new(1),
        string_id: Some("test".to_string()),
        placement: WindowPlacement::Floating,
        title: "Test".to_string(),
        size: (800, 600),
        position: (0, 0),
        focused: false,
        resizable: true,
        always_on_top: false,
    }));
    if use_model {
        let model = crate::menu::MenuModel::new()
            .menu(lit!("&File"), |m| m)
            .menu(lit!("&Edit"), |m| m);
        t.add(MenuBar::from_model(model));
    } else {
        t.add(
            MenuBar::new()
                .menu(lit!("&File"), || Box::new(MenuList::new()))
                .menu(lit!("&Edit"), || Box::new(MenuList::new())),
        );
    }
    t.layout(teksilo_canvas::SizeProposal::exact(800.0, 100.0));
    let frame = t.render();
    frame
        .glyphs
        .iter()
        .map(|g| {
            [
                (g.color[0] * 255.0).round() as u32,
                (g.color[1] * 255.0).round() as u32,
                (g.color[2] * 255.0).round() as u32,
            ]
        })
        .collect()
}

/// Regression: the top-level trigger labels must paint in the ACTIVE
/// theme's `text_primary`, never a stale constructor-default theme.
///
/// Historical bug: a light-launched app rendered the "File" / "Edit"
/// trigger labels in the *dark* theme's grey `text_primary` (#DFE1E5),
/// invisible on a light bar, while the dropdowns rendered fine. Cause:
/// the trigger colour is a `theme_signal.map(...)` derived signal, and
/// `WidgetTree::with_theme` updated the cached `Theme` (seen by
/// `ctx.theme()` / role resolution) but NOT `theme_signal`, which stayed
/// at the constructor default. The first `set_theme` (e.g. a dark→light
/// toggle) re-aligned the signal, which is why the bug self-healed on a
/// theme switch. Fixed by keeping `theme` + `theme_signal` in lockstep
/// and defaulting the constructor to light. Covers both trigger build
/// paths.
#[test]
fn trigger_labels_paint_in_active_theme_color() {
    let rgb_of = |c: teksilo_tokens::Color| {
        let a = c.to_array();
        [
            (a[0] * 255.0).round() as u32,
            (a[1] * 255.0).round() as u32,
            (a[2] * 255.0).round() as u32,
        ]
    };
    let light_rgb = rgb_of(teksilo_core::presets::intui::light().colors.text_primary);
    let dark_rgb = rgb_of(teksilo_core::presets::intui::dark().colors.text_primary);
    assert_ne!(
        light_rgb, dark_rgb,
        "presets must differ for this test to mean anything"
    );

    for use_model in [false, true] {
        let glyphs = light_menubar_trigger_glyph_rgb(use_model);
        assert!(
            !glyphs.is_empty(),
            "expected trigger label glyphs (use_model={use_model})"
        );
        for rgb in &glyphs {
            assert_eq!(
                *rgb, light_rgb,
                "trigger label glyph must use the active (light) theme's text_primary, \
                 not a stale constructor-default theme (use_model={use_model})"
            );
        }
    }
}

/// A `MockTextBackend` wrapper that models the typesetter's glyph-cache
/// eviction: while `evicted` is set, `ensure_glyphs` returns nothing
/// (as the real bridge does once a cached layout's glyphs are dropped),
/// and `layout_single_line` clears the flag (re-shaping repopulates the
/// cache, mirroring the real bridge). Lets a headless test reproduce the
/// "menu labels vanish under atlas pressure" bug deterministically.
struct EvictingTextBackend {
    inner: teksilo_canvas::MockTextBackend,
    evicted: std::rc::Rc<std::cell::Cell<bool>>,
}

impl teksilo_canvas::TextBackend for EvictingTextBackend {
    fn layout_single_line(
        &mut self,
        text: &str,
        style: &teksilo_tokens::TextStyle,
        max_width: Option<f32>,
    ) -> teksilo_canvas::TextLayout {
        // Re-shaping repopulates the glyph cache → no longer evicted.
        self.evicted.set(false);
        self.inner.layout_single_line(text, style, max_width)
    }

    fn ensure_glyphs(
        &mut self,
        layout: &teksilo_canvas::TextLayout,
    ) -> Vec<teksilo_canvas::GlyphQuad> {
        if self.evicted.get() {
            Vec::new()
        } else {
            self.inner.ensure_glyphs(layout)
        }
    }
}

/// Regression: a trigger label must keep rendering after the typesetter
/// evicts its cached layout's glyphs. Under atlas pressure (a text-heavy
/// window) the renderer's eviction-recovery path clears the bridge's
/// glyph cache and re-paints WITHOUT re-laying-out, so `MenuLabel`'s
/// retained `TextLayout` no longer resolves and `draw_text_layout` draws
/// nothing — the labels silently vanished until the next relayout (a
/// theme switch). The fix re-shapes through `layout_single_line` and
/// draws the FRESH layout when the cached draw produces no glyphs
/// (`draw_text` stays only as a last resort).
#[test]
fn trigger_labels_survive_glyph_cache_eviction() {
    let evicted = std::rc::Rc::new(std::cell::Cell::new(false));
    let backend = EvictingTextBackend {
        inner: teksilo_canvas::MockTextBackend::new(),
        evicted: evicted.clone(),
    };
    let mut t = WidgetTree::new()
        .with_theme(teksilo_core::presets::intui::light())
        .with_text_backend(std::rc::Rc::new(std::cell::RefCell::new(backend)));
    t.set_window_state(WindowState::new(WindowStateInit {
        id: TeksiloWindowId::new(1),
        string_id: Some("test".to_string()),
        placement: WindowPlacement::Floating,
        title: "Test".to_string(),
        size: (800, 600),
        position: (0, 0),
        focused: false,
        resizable: true,
        always_on_top: false,
    }));
    t.add(
        MenuBar::new()
            .menu(lit!("&File"), || Box::new(MenuList::new()))
            .menu(lit!("&Edit"), || Box::new(MenuList::new())),
    );
    t.layout(teksilo_canvas::SizeProposal::exact(800.0, 100.0));
    let glyphs_initial = t.render().glyphs.len();
    assert!(glyphs_initial > 0, "trigger labels must render initially");

    // Mimic the eviction-recovery path: the bridge's glyph cache is
    // cleared (so the retained layout's glyphs are gone) and the tree
    // is re-painted WITHOUT a relayout.
    evicted.set(true);
    t.invalidate_all_paints();
    let glyphs_after = t.render().glyphs.len();
    assert!(
        glyphs_after > 0,
        "trigger labels must survive glyph-cache eviction (re-shape fallback); \
         got {glyphs_after} glyphs after eviction"
    );
}

#[test]
fn menubar_emits_role_menubar() {
    let mut t = tree_with_window();
    let mb = t.add(
        MenuBar::new()
            .menu(lit!("&File"), || Box::new(MenuList::new()))
            .menu(lit!("&Edit"), || Box::new(MenuList::new())),
    );
    t.layout(teksilo_canvas::SizeProposal::exact(800.0, 100.0));
    assert_eq!(t.accessibility_node(mb).role(), Role::MenuBar);
}

#[test]
fn trigger_uses_stripped_name_in_at() {
    let mut t = tree_with_window();
    let mb = t.add(
        MenuBar::new()
            .menu(lit!("&File"), || Box::new(MenuList::new()))
            .menu(lit!("&Edit"), || Box::new(MenuList::new())),
    );
    t.layout(teksilo_canvas::SizeProposal::exact(800.0, 100.0));
    let triggers = collect_descendants_with_role(&t, mb, Role::MenuItem);
    assert_eq!(triggers.len(), 2);
    // The stripped name "File" / "Edit", NOT "&File" / "&Edit".
    let info0 = t.accessibility_node(triggers[0]);
    let info1 = t.accessibility_node(triggers[1]);
    assert_eq!(info0.name(), Some("File"));
    assert_eq!(info1.name(), Some("Edit"));
}

#[test]
fn trigger_arrow_navigation_ltr_right_goes_to_next() {
    let mut t = tree_with_window();
    let mb = t.add(
        MenuBar::new()
            .menu(lit!("&File"), || Box::new(MenuList::new()))
            .menu(lit!("&Edit"), || Box::new(MenuList::new()))
            .menu(lit!("&View"), || Box::new(MenuList::new())),
    );
    t.layout(teksilo_canvas::SizeProposal::exact(800.0, 100.0));
    let triggers = collect_descendants_with_role(&t, mb, Role::MenuItem);
    assert_eq!(triggers.len(), 3);

    // From the File trigger, ArrowRight opens the next (Edit) menu in LTR.
    t.focus(triggers[0]);
    t.press_key(Key::ArrowRight, Modifiers::NONE);
    assert!(t.accessibility_node(triggers[1]).is_expanded());
    assert!(!t.accessibility_node(triggers[0]).is_expanded());
}

#[test]
fn trigger_arrow_navigation_rtl_right_goes_to_previous() {
    let mut t = tree_with_window();
    t.set_layout_direction(teksilo_core::environment::LayoutDirection::RightToLeft);
    let mb = t.add(
        MenuBar::new()
            .menu(lit!("&File"), || Box::new(MenuList::new()))
            .menu(lit!("&Edit"), || Box::new(MenuList::new()))
            .menu(lit!("&View"), || Box::new(MenuList::new())),
    );
    t.layout(teksilo_canvas::SizeProposal::exact(800.0, 100.0));
    let triggers = collect_descendants_with_role(&t, mb, Role::MenuItem);
    assert_eq!(triggers.len(), 3);

    // Under RTL the bar runs right-to-left, so ArrowRight moves to the
    // *previous* menu — from File (index 0) that wraps to View (index 2).
    t.focus(triggers[0]);
    t.press_key(Key::ArrowRight, Modifiers::NONE);
    assert!(t.accessibility_node(triggers[2]).is_expanded());
    assert!(!t.accessibility_node(triggers[0]).is_expanded());
}

#[test]
fn dispatcher_installed_on_every_platform() {
    let mut t = tree_with_window();
    t.add(
        MenuBar::new()
            .menu(lit!("&File"), || Box::new(MenuList::new()))
            .menu(lit!("&Edit"), || Box::new(MenuList::new())),
    );
    t.layout(teksilo_canvas::SizeProposal::exact(800.0, 100.0));
    let window = t.window_state().expect("window state attached");
    assert!(
        window.menubar_dispatcher().is_some(),
        "MenuBar should install the window-level dispatcher on every \
         platform — framework menus aren't the OS system menu and need \
         keyboard accelerators wired regardless of host OS"
    );
}

#[test]
fn rebuilding_menubar_does_not_double_install_dispatcher() {
    // Regression: `install_menubar_dispatcher` debug_asserts that
    // the slot is empty before installing. The old `MenuBar::build`
    // implementation called install while the previous build's
    // `MenubarGuard` was still alive in `self.menubar_guard`,
    // which tripped the assert on every rebuild. Fixed by
    // dropping the old guard FIRST.
    let mut t = tree_with_window();
    let mb = t.add(
        MenuBar::new()
            .menu(lit!("&File"), || Box::new(MenuList::new()))
            .menu(lit!("&Edit"), || Box::new(MenuList::new())),
    );
    t.layout(teksilo_canvas::SizeProposal::exact(800.0, 100.0));
    assert!(t.window_state().unwrap().menubar_dispatcher().is_some());
    // An empty bar still has a (now-empty) dispatcher, so assert the
    // menus themselves are present — the dispatcher check alone would
    // pass straight through a bar that self-emptied on rebuild.
    assert_eq!(
        count_by_type(&t, "MenuBarTrigger"),
        2,
        "two menus before rebuild"
    );
    // Force a rebuild and confirm the dispatcher install path
    // doesn't crash (debug builds) or silently overwrite a live
    // guard (release builds).
    t.arena_mark_needs_rebuild_for_testing(mb);
    t.layout(teksilo_canvas::SizeProposal::exact(800.0, 100.0));
    assert!(
        t.window_state().unwrap().menubar_dispatcher().is_some(),
        "after rebuild the dispatcher slot must still point at \
         the most-recently-installed dispatcher"
    );
    assert_eq!(
        count_by_type(&t, "MenuBarTrigger"),
        2,
        "classic .menu() bar must keep its menus across a rebuild \
         (regression: build() used to mem::take the entries, leaving \
         an empty bar on the next theme/locale rebuild)"
    );
}

#[test]
fn menubar_slots_survive_rebuild() {
    // Regression: leading_slot / trailing_slot were drain(..)-ed on
    // every build, so a bar with an app icon (leading) or a search /
    // avatar (trailing) lost those slots on a theme / locale / model
    // rebuild — even for reactive model-based bars, which otherwise
    // re-derive their menus correctly.
    let mut t = tree_with_window();
    let mb = t.add(
        MenuBar::new()
            .menu(lit!("&File"), || Box::new(MenuList::new()))
            .leading_slot(SlotMarker)
            .trailing_slot(SlotMarker),
    );
    t.layout(teksilo_canvas::SizeProposal::exact(800.0, 100.0));
    assert_eq!(
        count_by_type(&t, "SlotMarker"),
        2,
        "both slots before rebuild"
    );
    assert_eq!(count_by_type(&t, "MenuBarTrigger"), 1);

    t.arena_mark_needs_rebuild_for_testing(mb);
    t.layout(teksilo_canvas::SizeProposal::exact(800.0, 100.0));
    assert_eq!(
        count_by_type(&t, "SlotMarker"),
        2,
        "leading + trailing slots must survive a rebuild"
    );
    assert_eq!(count_by_type(&t, "MenuBarTrigger"), 1, "menu survives too");
}

#[test]
fn model_menubar_slots_survive_first_layout_self_rebuild() {
    // A `from_model` bar binds `model.version()` at `BindingLevel::Rebuild`,
    // so it re-runs build() once during the very first layout pass. With the
    // old drain(..) slots, that self-rebuild emptied them before the first
    // frame ever painted — a model bar's leading/trailing slots rendered for
    // zero frames. A single layout must leave both slots present.
    let file = teksilo_core::MenuItemId::next();
    let model = crate::menu::MenuModel::new().menu_with_id(file, lit!("File"), |m| {
        m.item(crate::menu::MenuEntry::new(lit!("New")))
    });
    let mut t = tree_with_window();
    let _mb = t.add(
        MenuBar::from_model(model.clone())
            .leading_slot(SlotMarker)
            .trailing_slot(SlotMarker),
    );
    t.layout(teksilo_canvas::SizeProposal::exact(800.0, 100.0));
    assert_eq!(
        count_by_type(&t, "SlotMarker"),
        2,
        "model bar's slots must survive the self-rebuild on first layout"
    );

    // And they survive a subsequent model mutation (another rebuild).
    model.push_item(file, crate::menu::MenuEntry::new(lit!("Open")));
    t.layout(teksilo_canvas::SizeProposal::exact(800.0, 100.0));
    assert_eq!(
        count_by_type(&t, "SlotMarker"),
        2,
        "slots survive a model-mutation rebuild too"
    );
}

#[test]
fn model_menubar_preserves_stateful_slot_across_rebuild() {
    // The follow-on capability: a stateful slot control keeps its identity
    // (built once, same WidgetId) across a model-driven rebuild — the
    // memoized slot is re-attached, not reconstructed, so its internal
    // state (focus, caret, scroll) is preserved. Adding a second top-level
    // menu proves the bar genuinely rebuilt (trigger count 1 → 2) while the
    // slot's build count stays 1.
    let builds = std::rc::Rc::new(std::cell::Cell::new(0u32));
    let id_out = std::rc::Rc::new(std::cell::Cell::new(None));
    let file = teksilo_core::MenuItemId::next();
    let model = crate::menu::MenuModel::new().menu_with_id(file, lit!("File"), |m| {
        m.item(crate::menu::MenuEntry::new(lit!("New")))
    });
    let mut t = tree_with_window();
    t.add(
        MenuBar::from_model(model.clone()).leading_slot(CountingSlot {
            builds: builds.clone(),
            id_out: id_out.clone(),
        }),
    );
    t.layout(teksilo_canvas::SizeProposal::exact(800.0, 100.0));
    let first_id = id_out.get().expect("slot built");
    assert_eq!(builds.get(), 1, "slot built exactly once initially");
    assert_eq!(count_by_type(&t, "MenuBarTrigger"), 1);

    // Structural model change → MenuBar rebuild.
    model.push_menu(lit!("Edit"), |m| {
        m.item(crate::menu::MenuEntry::new(lit!("Undo")))
    });
    t.layout(teksilo_canvas::SizeProposal::exact(800.0, 100.0));

    assert_eq!(
        count_by_type(&t, "MenuBarTrigger"),
        2,
        "the bar rebuilt (a second menu trigger appeared)"
    );
    assert_eq!(
        builds.get(),
        1,
        "the stateful slot was preserved, not rebuilt, across the rebuild"
    );
    assert_eq!(
        id_out.get(),
        Some(first_id),
        "the slot kept its identity (same widget instance)"
    );
}

#[test]
fn windowstate_dispatcher_slot_reinstall_after_guard_drop() {
    // Direct unit test of the WindowState slot lifecycle —
    // installing a second dispatcher after dropping the first
    // guard must succeed without a debug_assert.
    use teksilo_core::window::{MenubarAction, MenubarDispatcher, MenubarKeyEvent};

    struct Noop;
    impl MenubarDispatcher for Noop {
        fn try_handle(&self, _ev: &MenubarKeyEvent) -> Option<MenubarAction> {
            None
        }
    }

    let mut t = tree_with_window();
    let window = t.window_state().unwrap().clone();
    let guard_a = window.install_menubar_dispatcher(Rc::new(Noop));
    assert!(window.menubar_dispatcher().is_some());
    drop(guard_a);
    assert!(
        window.menubar_dispatcher().is_none(),
        "dropping the guard must clear the slot"
    );
    let _guard_b = window.install_menubar_dispatcher(Rc::new(Noop));
    assert!(
        window.menubar_dispatcher().is_some(),
        "second install after first guard's drop must succeed without an assert"
    );
    let _ = &mut t;
}

// --- Pure-function dispatcher tests (platform-independent) ---

/// Fabricate a `WidgetId` from a numeric tag for tests that don't
/// need a real arena. Mirrors the convention used across
/// `teksilo-core`'s signal / overlay tests.
fn fake_id(n: u64) -> WidgetId {
    slotmap::KeyData::from_ffi(n).into()
}

fn make_dispatcher() -> MenuBarDispatcher {
    let mut mnemonic_table = HashMap::new();
    mnemonic_table.insert('f', 0);
    mnemonic_table.insert('e', 1);
    mnemonic_table.insert('v', 2);
    MenuBarDispatcher {
        trigger_ids: vec![fake_id(10), fake_id(11), fake_id(12)],
        mnemonic_table,
    }
}

#[test]
fn dispatcher_f10_focuses_first_trigger() {
    let d = make_dispatcher();
    let action = d.try_handle(&MenubarKeyEvent {
        key: Key::F10,
        modifiers: Modifiers::NONE,
    });
    assert!(matches!(
        action,
        Some(MenubarAction::FocusTrigger { trigger_id, .. }) if trigger_id == fake_id(10)
    ));
}

#[test]
fn dispatcher_f10_with_modifier_ignored() {
    let d = make_dispatcher();
    let action = d.try_handle(&MenubarKeyEvent {
        key: Key::F10,
        modifiers: Modifiers::CTRL,
    });
    assert!(action.is_none());
}

// Alt+letter is intentionally unwired on macOS: Option+letter is also
// how a Mac user types accented characters and symbols, and the
// dispatcher's Alt branch intercepts on a miss, so it is compiled out
// there. These tests assert the Win32 / GTK semantic.
#[cfg(not(target_os = "macos"))]
#[test]
fn dispatcher_alt_letter_opens_matching_menu() {
    let d = make_dispatcher();
    let action = d.try_handle(&MenubarKeyEvent {
        key: Key::F,
        modifiers: Modifiers::ALT,
    });
    assert!(matches!(
        action,
        Some(MenubarAction::OpenMenu { trigger_id, .. }) if trigger_id == fake_id(10)
    ));
}

#[cfg(not(target_os = "macos"))]
#[test]
fn dispatcher_alt_letter_no_match_intercepts() {
    let d = make_dispatcher();
    let action = d.try_handle(&MenubarKeyEvent {
        key: Key::Q,
        modifiers: Modifiers::ALT,
    });
    assert!(matches!(action, Some(MenubarAction::Intercept)));
}

#[test]
fn dispatcher_alt_unrelated_key_ignored() {
    // Modifier != bare Alt → no menubar action. We use Modifiers::CTRL
    // here because constructing a multi-modifier value isn't part
    // of the public Modifiers API; the dispatcher relies on exact
    // equality with `Modifiers::ALT`.
    let d = make_dispatcher();
    let action = d.try_handle(&MenubarKeyEvent {
        key: Key::F,
        modifiers: Modifiers::CTRL,
    });
    assert!(action.is_none());
}

#[cfg(not(target_os = "macos"))]
#[test]
fn dispatcher_case_insensitive_alt_letter() {
    let d = make_dispatcher();
    // Lowercase 'f' and uppercase 'F' both open the matching menu.
    let lower = d.try_handle(&MenubarKeyEvent {
        key: Key::Character('f'),
        modifiers: Modifiers::ALT,
    });
    let upper = d.try_handle(&MenubarKeyEvent {
        key: Key::Character('F'),
        modifiers: Modifiers::ALT,
    });
    assert!(matches!(lower, Some(MenubarAction::OpenMenu { .. })));
    assert!(matches!(upper, Some(MenubarAction::OpenMenu { .. })));
}

#[cfg(target_os = "macos")]
#[test]
fn dispatcher_alt_letter_does_not_intercept_on_macos() {
    // macOS-specific: the dispatcher must NOT intercept Alt+letter.
    // Option+F arrives as `Key::F` (its text "ƒ"), which the mnemonic
    // table would match, but Option+letter is typing on a Mac, and
    // intercepting it would break accented and symbol input.
    let d = make_dispatcher();
    let action = d.try_handle(&MenubarKeyEvent {
        key: Key::F,
        modifiers: Modifiers::ALT,
    });
    assert!(
        action.is_none(),
        "macOS: Alt+letter must fall through to focus dispatch \
         so Option characters still type in text fields"
    );
}

#[test]
fn dispatcher_alt_tap_focuses_first_trigger() {
    let d = make_dispatcher();
    let action = d.on_alt_tap();
    assert!(matches!(
        action,
        Some(MenubarAction::FocusTrigger { trigger_id, .. }) if trigger_id == fake_id(10)
    ));
}

#[test]
fn dispatcher_alt_tap_with_no_triggers_is_none() {
    let d = MenuBarDispatcher {
        trigger_ids: Vec::new(),
        mnemonic_table: HashMap::new(),
    };
    assert!(d.on_alt_tap().is_none());
    assert!(
        d.try_handle(&MenubarKeyEvent {
            key: Key::F10,
            modifiers: Modifiers::NONE,
        })
        .is_none()
    );
}

// ── Collapsible (hamburger) mode ─────────────────────────────────────

fn collapsible_tree() -> WidgetTree {
    let mut t = WidgetTree::new()
        .with_theme(teksilo_core::presets::intui::light())
        .with_text_backend(std::rc::Rc::new(std::cell::RefCell::new(
            teksilo_canvas::MockTextBackend::new(),
        )));
    t.set_window_state(WindowState::new(WindowStateInit {
        id: TeksiloWindowId::new(1),
        string_id: Some("test".to_string()),
        placement: WindowPlacement::Floating,
        title: "Test".to_string(),
        size: (800, 600),
        position: (0, 0),
        focused: false,
        resizable: true,
        always_on_top: false,
    }));
    t
}

#[test]
fn collapsible_always_shows_hamburger() {
    let mut t = collapsible_tree();
    let mb_widget = MenuBar::new()
        .menu(lit!("&File"), || Box::new(MenuList::new()))
        .menu(lit!("&Edit"), || Box::new(MenuList::new()))
        .collapse_policy(CollapsePolicy::Always);
    let collapsed = mb_widget.is_collapsed();
    let mb = t.add(mb_widget);
    // Two passes: pass 1 sets `collapsed`, pass 2 settles visibility.
    t.layout(SizeProposal::exact(800.0, 100.0));
    t.layout(SizeProposal::exact(800.0, 100.0));
    assert!(collapsed.get(), "Always policy must collapse to hamburger");
    let children = t.children(mb);
    assert_eq!(children.len(), 2, "[bar, hamburger]");
    let (bar, hamburger) = (children[0], children[1]);
    assert!(t.is_active(hamburger), "hamburger active when collapsed");
    assert!(
        !t.is_active(bar),
        "bar dormant when collapsed and not revealed"
    );
}

/// The hamburger keeps a constant (intrinsic) width even when a
/// stretching parent hands the collapsed MenuBar a much wider slot.
#[test]
fn collapsible_hamburger_keeps_constant_width_in_wide_slot() {
    use crate::primitives::FixedSize;
    let mut t = collapsible_tree();
    let mb = t.add(
        MenuBar::new()
            .menu(lit!("&File"), || Box::new(MenuList::new()))
            .menu(lit!("&Edit"), || Box::new(MenuList::new()))
            .collapse_policy(CollapsePolicy::Always),
    );
    // FixedSize fills its child to 600px wide.
    let _slot = t.add(FixedSize::new().width(600.0_f32).child(mb));
    t.layout(SizeProposal::exact(800.0, 100.0));
    t.layout(SizeProposal::exact(800.0, 100.0));

    let hamburger = t.children(mb)[1];
    let hw = t.bounds(hamburger).width;
    assert!(
        hw > 0.0 && hw < 200.0,
        "hamburger width {hw} must stay compact, not fill the 600px slot"
    );
}

#[test]
fn collapsible_responsive_collapses_when_narrow() {
    let mut t = collapsible_tree();
    let mb_widget = MenuBar::new()
        .menu(lit!("&File"), || Box::new(MenuList::new()))
        .menu(lit!("&Edit"), || Box::new(MenuList::new()))
        .menu(lit!("&View"), || Box::new(MenuList::new()))
        .collapsible();
    let collapsed = mb_widget.is_collapsed();
    let _mb = t.add(mb_widget);
    t.layout(SizeProposal::exact(40.0, 100.0));
    t.layout(SizeProposal::exact(40.0, 100.0));
    assert!(collapsed.get(), "narrow width must collapse to hamburger");
}

#[test]
fn collapsible_responsive_expands_when_wide() {
    let mut t = collapsible_tree();
    let mb_widget = MenuBar::new()
        .menu(lit!("&File"), || Box::new(MenuList::new()))
        .menu(lit!("&Edit"), || Box::new(MenuList::new()))
        .collapsible();
    let collapsed = mb_widget.is_collapsed();
    let mb = t.add(mb_widget);
    t.layout(SizeProposal::exact(800.0, 100.0));
    t.layout(SizeProposal::exact(800.0, 100.0));
    assert!(!collapsed.get(), "wide width must show the inline bar");
    let children = t.children(mb);
    assert!(t.is_active(children[0]), "bar active inline when wide");
    assert!(
        !t.is_active(children[1]),
        "hamburger dormant when bar is inline"
    );
}

/// A collapsible MenuBar wide enough on its own becomes a hamburger
/// once its allotted width drops below the bar's intrinsic width.
#[test]
fn collapsible_responsive_toggles_with_width() {
    let mut t = collapsible_tree();
    let mb_widget = MenuBar::new()
        .menu(lit!("&File"), || Box::new(MenuList::new()))
        .menu(lit!("&Edit"), || Box::new(MenuList::new()))
        .menu(lit!("&View"), || Box::new(MenuList::new()))
        .collapsible();
    let collapsed = mb_widget.is_collapsed();
    let _mb = t.add(mb_widget);

    t.layout(SizeProposal::exact(800.0, 100.0));
    t.layout(SizeProposal::exact(800.0, 100.0));
    assert!(!collapsed.get(), "wide → inline");

    t.layout(SizeProposal::exact(30.0, 100.0));
    t.layout(SizeProposal::exact(30.0, 100.0));
    assert!(collapsed.get(), "narrow → hamburger");

    t.layout(SizeProposal::exact(800.0, 100.0));
    t.layout(SizeProposal::exact(800.0, 100.0));
    assert!(!collapsed.get(), "wide again → inline");
}

#[test]
fn collapsible_click_hamburger_reveals_bar_overlay() {
    let mut t = collapsible_tree();
    let mb = t.add(
        MenuBar::new()
            .menu(lit!("&File"), || Box::new(MenuList::new()))
            .menu(lit!("&Edit"), || Box::new(MenuList::new()))
            .collapse_policy(CollapsePolicy::Always),
    );
    t.layout(SizeProposal::exact(800.0, 100.0));
    t.layout(SizeProposal::exact(800.0, 100.0));
    let children = t.children(mb);
    let (bar, hamburger) = (children[0], children[1]);
    assert!(!t.is_active(bar), "bar hidden before reveal");

    t.click(hamburger);
    t.layout(SizeProposal::exact(800.0, 100.0));
    assert!(t.is_active(bar), "clicking the hamburger reveals the bar");
}

#[test]
fn collapsible_reveal_focuses_first_trigger() {
    let mut t = collapsible_tree();
    let mb = t.add(
        MenuBar::new()
            .menu(lit!("&File"), || Box::new(MenuList::new()))
            .menu(lit!("&Edit"), || Box::new(MenuList::new()))
            .collapse_policy(CollapsePolicy::Always),
    );
    t.layout(SizeProposal::exact(800.0, 100.0));
    t.layout(SizeProposal::exact(800.0, 100.0));
    let hamburger = t.children(mb)[1];

    t.click(hamburger);
    t.layout(SizeProposal::exact(800.0, 100.0));

    let triggers = collect_descendants_with_role(&t, mb, Role::MenuItem);
    assert_eq!(triggers.len(), 2);
    assert_eq!(
        t.focused(),
        Some(triggers[0]),
        "revealing the bar focuses the first menu trigger"
    );
}

/// Regression: ArrowLeft must navigate to the PREVIOUS top-level menu
/// in the revealed bar, not close the current one. The bar is itself a
/// host overlay, so the dispatch-level "overlay back" key (ArrowLeft in
/// LTR) must not mistake an open top-level menu for a nested submenu.
#[test]
fn collapsible_revealed_bar_left_navigates_not_closes() {
    let menu = |label: &'static str| {
        move || -> Box<dyn Widget> {
            Box::new(MenuList::new().item(crate::menu_item::MenuItem::new(lit!(label))))
        }
    };
    let mut t = collapsible_tree();
    let mb = t.add(
        MenuBar::new()
            .menu(lit!("&File"), menu("New"))
            .menu(lit!("&Edit"), menu("Undo"))
            .menu(lit!("&View"), menu("Zoom"))
            .collapse_policy(CollapsePolicy::Always),
    );
    t.layout(SizeProposal::exact(800.0, 100.0));
    t.layout(SizeProposal::exact(800.0, 100.0));
    let hamburger = t.children(mb)[1];
    t.click(hamburger);
    t.layout(SizeProposal::exact(800.0, 100.0));
    let triggers = collect_descendants_with_role(&t, mb, Role::MenuItem);
    let expanded = |t: &WidgetTree| -> Vec<bool> {
        triggers
            .iter()
            .map(|&id| t.accessibility_node(id).is_expanded())
            .collect()
    };

    // Open File → Edit → View via ArrowRight.
    t.press_key(Key::ArrowRight, Modifiers::NONE);
    t.layout(SizeProposal::exact(800.0, 100.0));
    t.press_key(Key::ArrowRight, Modifiers::NONE);
    t.layout(SizeProposal::exact(800.0, 100.0));
    assert_eq!(expanded(&t), vec![false, false, true], "RIGHT reached View");

    // ArrowLeft must move to Edit (the previous menu), NOT close View.
    t.press_key(Key::ArrowLeft, Modifiers::NONE);
    t.layout(SizeProposal::exact(800.0, 100.0));
    assert_eq!(
        expanded(&t),
        vec![false, true, false],
        "LEFT navigates to the previous menu (Edit), not closes"
    );

    // And once more to File.
    t.press_key(Key::ArrowLeft, Modifiers::NONE);
    t.layout(SizeProposal::exact(800.0, 100.0));
    assert_eq!(
        expanded(&t),
        vec![true, false, false],
        "LEFT again reaches File"
    );
}

/// Accessibility: the hamburger is a `Role::Button` whose `expanded`
/// state tracks whether the bar is revealed (the ARIA disclosure
/// pattern), and dismissing the bar restores focus to the hamburger.
#[test]
fn collapsible_hamburger_accessibility() {
    let mut t = collapsible_tree();
    let mb = t.add(
        MenuBar::new()
            .menu(lit!("&File"), || Box::new(MenuList::new()))
            .menu(lit!("&Edit"), || Box::new(MenuList::new()))
            .collapse_policy(CollapsePolicy::Always),
    );
    t.layout(SizeProposal::exact(800.0, 100.0));
    t.layout(SizeProposal::exact(800.0, 100.0));
    let hamburger = t.children(mb)[1];

    // Collapsed: a button that is NOT expanded.
    let info = t.accessibility_node(hamburger);
    assert_eq!(info.role(), Role::Button);
    assert!(
        !info.is_expanded(),
        "collapsed hamburger reports expanded=false"
    );

    // Revealed: expanded flips to true; the bar is a MenuBar landmark.
    t.click(hamburger);
    t.layout(SizeProposal::exact(800.0, 100.0));
    assert!(
        t.accessibility_node(hamburger).is_expanded(),
        "revealed hamburger reports expanded=true"
    );
    assert!(first_descendant_with_role(&t, mb, Role::MenuBar).is_some());

    // Dismiss with Escape: expanded back to false, focus back where it was
    // before the click (nothing: the hamburger takes no focus from a click,
    // like the bar's titles), not lost in the now-hidden bar. The dismissal
    // is deferred for the roll-back tween, so advance past it first.
    t.press_key(Key::Escape, Modifiers::NONE);
    t.advance_time(std::time::Duration::from_secs(1));
    t.layout(SizeProposal::exact(800.0, 100.0));
    assert!(
        !t.accessibility_node(hamburger).is_expanded(),
        "collapsed again after Escape"
    );
    assert_eq!(
        t.focused(),
        None,
        "focus goes back where it was after the bar is dismissed"
    );
}

/// Regression: arrow-navigating between menus must NOT tear down the
/// revealed bar. `MenuContext::open_at` calls `dismiss_all_except_hosts`;
/// the bar overlay is marked `Role::MenuBar` (a host) via an access-role
/// override, so it must survive — and its triggers keep valid (non-zero)
/// bounds so dropdowns anchor under them, not at the window origin.
#[test]
fn collapsible_revealed_bar_survives_arrow_navigation() {
    let mut t = collapsible_tree();
    let mb = t.add(
        MenuBar::new()
            .menu(lit!("&File"), || Box::new(MenuList::new()))
            .menu(lit!("&Edit"), || Box::new(MenuList::new()))
            .menu(lit!("&View"), || Box::new(MenuList::new()))
            .collapse_policy(CollapsePolicy::Always),
    );
    t.layout(SizeProposal::exact(800.0, 100.0));
    t.layout(SizeProposal::exact(800.0, 100.0));
    let (bar, hamburger) = (t.children(mb)[0], t.children(mb)[1]);

    t.click(hamburger);
    t.layout(SizeProposal::exact(800.0, 100.0));
    assert!(t.is_active(bar), "bar revealed");
    // Let the unroll tween finish so the bar reaches full width and
    // its triggers settle at their on-screen positions.
    t.tick_animations(std::time::Duration::from_millis(500));
    t.layout(SizeProposal::exact(800.0, 100.0));

    // Arrow-navigate to the next menu.
    t.press_key(Key::ArrowRight, Modifiers::NONE);
    t.layout(SizeProposal::exact(800.0, 100.0));

    assert!(
        t.is_active(bar),
        "bar must stay visible while navigating between menus"
    );
    // Triggers remain laid out inside the floating bar (offset from the
    // origin), so the opened dropdown anchors under a trigger.
    let triggers = collect_descendants_with_role(&t, mb, Role::MenuItem);
    let b = t.bounds(triggers[1]);
    assert!(
        b.width > 0.0 && (b.x > 0.0 || b.y > 0.0),
        "trigger stays laid out in the floating bar, not collapsed to the origin: {b:?}"
    );
}

#[test]
fn revealed_bar_height_matches_hamburger() {
    let mut t = collapsible_tree();
    let mb = t.add(
        MenuBar::new()
            .menu(lit!("&File"), || Box::new(MenuList::new()))
            .menu(lit!("&Edit"), || Box::new(MenuList::new()))
            .collapse_policy(CollapsePolicy::Always)
            .hamburger_size(IconButtonSize::Toolbar),
    );
    t.layout(SizeProposal::exact(800.0, 100.0));
    t.layout(SizeProposal::exact(800.0, 100.0));
    let (bar, hamburger) = (t.children(mb)[0], t.children(mb)[1]);

    t.click(hamburger);
    t.layout(SizeProposal::exact(800.0, 100.0));
    assert!(t.is_active(bar), "bar revealed");

    let ham_h = t.bounds(hamburger).height;
    let bar_h = t.bounds(bar).height;
    assert!(ham_h > 0.0, "hamburger laid out: {ham_h}");
    assert!(
        (bar_h - ham_h).abs() < 0.5,
        "floating bar height ({bar_h}) matches the hamburger ({ham_h})"
    );
}

#[test]
fn revealed_bar_unrolls_open_and_defers_close() {
    let mut t = collapsible_tree();
    let mb = t.add(
        MenuBar::new()
            .menu(lit!("&File"), || Box::new(MenuList::new()))
            .menu(lit!("&Edit"), || Box::new(MenuList::new()))
            .menu(lit!("&View"), || Box::new(MenuList::new()))
            .collapse_policy(CollapsePolicy::Always),
    );
    t.layout(SizeProposal::exact(800.0, 100.0));
    t.layout(SizeProposal::exact(800.0, 100.0));
    let (bar, hamburger) = (t.children(mb)[0], t.children(mb)[1]);

    // Open: starts rolled up (~0 width), then unrolls to full width.
    t.click(hamburger);
    t.layout(SizeProposal::exact(800.0, 100.0));
    let just_opened = t.bounds(bar).width;
    t.tick_animations(std::time::Duration::from_millis(500));
    t.layout(SizeProposal::exact(800.0, 100.0));
    let unrolled = t.bounds(bar).width;
    assert!(
        unrolled > just_opened + 1.0,
        "bar unrolls wider after the tween: {just_opened} -> {unrolled}"
    );

    // Close: the bar stays alive (rolling back) immediately after the
    // dismiss; it only goes dormant once the deferred tween completes.
    t.press_key(Key::Escape, Modifiers::NONE);
    t.layout(SizeProposal::exact(800.0, 100.0));
    assert!(
        t.is_active(bar),
        "bar stays active while rolling back on close"
    );
    t.advance_time(std::time::Duration::from_secs(1));
    t.layout(SizeProposal::exact(800.0, 100.0));
    assert!(
        !t.is_active(bar),
        "bar dormant after the roll-back finishes"
    );
}

#[test]
fn collapsible_escape_hides_revealed_bar() {
    let mut t = collapsible_tree();
    let mb = t.add(
        MenuBar::new()
            .menu(lit!("&File"), || Box::new(MenuList::new()))
            .menu(lit!("&Edit"), || Box::new(MenuList::new()))
            .collapse_policy(CollapsePolicy::Always),
    );
    t.layout(SizeProposal::exact(800.0, 100.0));
    t.layout(SizeProposal::exact(800.0, 100.0));
    let children = t.children(mb);
    let (bar, hamburger) = (children[0], children[1]);

    t.click(hamburger);
    t.layout(SizeProposal::exact(800.0, 100.0));
    assert!(t.is_active(bar));

    t.press_key(Key::Escape, Modifiers::NONE);
    // The close rolls the bar back into the hamburger before tearing
    // down; advance past the tween so the deferred dismissal fires.
    t.advance_time(std::time::Duration::from_secs(1));
    t.layout(SizeProposal::exact(800.0, 100.0));
    assert!(!t.is_active(bar), "Escape hides the revealed bar");
}

#[test]
fn collapsible_click_outside_hides_revealed_bar() {
    let mut t = collapsible_tree();
    let mb = t.add(
        MenuBar::new()
            .menu(lit!("&File"), || Box::new(MenuList::new()))
            .menu(lit!("&Edit"), || Box::new(MenuList::new()))
            .collapse_policy(CollapsePolicy::Always),
    );
    t.layout(SizeProposal::exact(800.0, 100.0));
    t.layout(SizeProposal::exact(800.0, 100.0));
    let children = t.children(mb);
    let (bar, hamburger) = (children[0], children[1]);

    t.click(hamburger);
    t.layout(SizeProposal::exact(800.0, 100.0));
    assert!(t.is_active(bar));

    // Click well below the top bar strip — outside the overlay.
    t.pointer_down_button(
        teksilo_canvas::Point::new(400.0, 400.0),
        teksilo_core::event::PointerButton::Primary,
    );
    // Advance past the roll-back tween so the deferred dismissal fires.
    t.advance_time(std::time::Duration::from_secs(1));
    t.layout(SizeProposal::exact(800.0, 100.0));
    assert!(!t.is_active(bar), "click outside hides the revealed bar");
}

#[test]
fn collapsible_bar_carries_menubar_role() {
    let mut t = collapsible_tree();
    let mb = t.add(
        MenuBar::new()
            .menu(lit!("&File"), || Box::new(MenuList::new()))
            .collapsible(),
    );
    t.layout(SizeProposal::exact(800.0, 100.0));
    t.layout(SizeProposal::exact(800.0, 100.0));
    // In collapsible mode the MenuBar landmark moves onto the bar
    // content node (so it travels into the floating overlay and is
    // treated as a host surface). It is still reachable as a descendant.
    assert!(
        first_descendant_with_role(&t, mb, Role::MenuBar).is_some(),
        "the bar content node carries Role::MenuBar"
    );
}

#[test]
fn collapsible_dispatcher_injects_reveal_only_when_collapsed() {
    let collapsed = Signal::new(true);
    let reveal: MenubarReveal = std::rc::Rc::new(|_| {});
    let d = CollapsibleMenuBarDispatcher {
        inner: MenuBarDispatcher {
            trigger_ids: vec![fake_id(10)],
            mnemonic_table: HashMap::new(),
        },
        collapsed: collapsed.clone(),
        reveal,
    };

    let action = d.try_handle(&MenubarKeyEvent {
        key: Key::F10,
        modifiers: Modifiers::NONE,
    });
    assert!(
        matches!(
            action,
            Some(MenubarAction::FocusTrigger {
                reveal: Some(_),
                ..
            })
        ),
        "collapsed → reveal attached"
    );

    collapsed.set(false);
    let action = d.try_handle(&MenubarKeyEvent {
        key: Key::F10,
        modifiers: Modifiers::NONE,
    });
    assert!(
        matches!(
            action,
            Some(MenubarAction::FocusTrigger { reveal: None, .. })
        ),
        "expanded → no reveal (classic inline behaviour)"
    );
}

#[test]
fn from_model_builds_in_window_triggers() {
    use crate::menu::{MenuEntry, MenuModel};
    let model = MenuModel::new()
        .menu(lit!("&File"), |m| {
            m.item(MenuEntry::new(lit!("&New")).intent("app.new"))
                .separator()
                .item(MenuEntry::new(lit!("&Quit")).intent("app.quit"))
        })
        .menu(lit!("&Edit"), |m| {
            m.item(MenuEntry::new(lit!("Cu&t")).intent("app.cut"))
        });

    let mut t = tree_with_window();
    let mb = t.add(MenuBar::from_model(model));
    t.layout(teksilo_canvas::SizeProposal::exact(800.0, 100.0));

    // Two top-level menus → two triggers, names mnemonic-stripped.
    let triggers = collect_descendants_with_role(&t, mb, Role::MenuItem);
    assert_eq!(triggers.len(), 2);
    assert_eq!(t.accessibility_node(triggers[0]).name(), Some("File"));
    assert_eq!(t.accessibility_node(triggers[1]).name(), Some("Edit"));
}

#[test]
fn runtime_model_mutation_rebuilds_in_window_bar() {
    use crate::menu::{MenuEntry, MenuModel};
    let model = MenuModel::new().menu(lit!("&File"), |m| m.item(MenuEntry::new(lit!("&New"))));
    let model_handle = model.clone();

    let mut t = tree_with_window();
    let mb = t.add(MenuBar::from_model(model));
    t.layout(teksilo_canvas::SizeProposal::exact(800.0, 100.0));
    assert_eq!(
        collect_descendants_with_role(&t, mb, Role::MenuItem).len(),
        1
    );

    // Add a top-level menu at runtime → version bump → Rebuild binding →
    // the next layout re-derives the in-window triggers.
    model_handle.push_menu(lit!("&Edit"), |m| m.item(MenuEntry::new(lit!("Cu&t"))));
    t.layout(teksilo_canvas::SizeProposal::exact(800.0, 100.0));
    assert_eq!(
        collect_descendants_with_role(&t, mb, Role::MenuItem).len(),
        2
    );

    // Remove it again.
    let nodes_ids: Vec<_> = {
        model_handle
            .nodes()
            .iter()
            .filter_map(|n| match n {
                crate::menu::MenuNode::Submenu { id, title, .. }
                    if title.resolve_now().contains("Edit") =>
                {
                    Some(*id)
                }
                _ => None,
            })
            .collect()
    };
    assert!(model_handle.remove(nodes_ids[0]));
    t.layout(teksilo_canvas::SizeProposal::exact(800.0, 100.0));
    assert_eq!(
        collect_descendants_with_role(&t, mb, Role::MenuItem).len(),
        1
    );
}

#[test]
fn native_suppress_hides_in_window_bar_on_macos() {
    use crate::menu::{MenuEntry, MenuModel, NativeMenuMode};
    let model = MenuModel::new().menu(lit!("&File"), |m| {
        m.item(MenuEntry::new(lit!("&New")).intent("app.new"))
    });
    let mut t = tree_with_window();
    let mb = t.add(MenuBar::from_model(model).native_on_macos(NativeMenuMode::Suppress));
    t.layout(teksilo_canvas::SizeProposal::exact(800.0, 100.0));

    let triggers = collect_descendants_with_role(&t, mb, Role::MenuItem);
    if cfg!(target_os = "macos") {
        // Suppressed: the OS menu bar carries the menus, no in-window triggers.
        assert!(
            triggers.is_empty(),
            "macOS Suppress renders no in-window triggers"
        );
    } else {
        // Other platforms ignore the flag and render the in-window bar.
        assert_eq!(triggers.len(), 1);
    }
}

/// End-to-end coverage of the model→native bridge (`menu::native::install`)
/// via the recording `MemoryNativeMenuBackend` — the testable half of the
/// native path (the `NSMenu` core itself needs a live AppKit loop). Verifies
/// title stripping, check state, the auto-injected localized app menu, and
/// that standard-menu labels go through i18n (no hardcoded English).
#[cfg(target_os = "macos")]
#[test]
fn native_install_records_localized_snapshot() {
    use crate::menu::{MenuEntry, MenuModel, NativeMenuMode, StandardMenu};
    use std::any::{Any, TypeId};
    use std::collections::HashMap;
    use std::sync::Arc;
    use teksilo_core::AppEventPoster;
    use teksilo_platform::native_menu::{
        MemoryNativeMenuBackend, NativeCheck, NativeMenuHandle, NativeMenuNode, StandardMenuRole,
    };

    struct NullPoster;
    impl AppEventPoster for NullPoster {
        fn post_subscription_event(&self, _: teksilo_core::SubscriptionId, _: Box<dyn Any + Send>) {
        }
        fn post_external(&self, _: Box<dyn Any + Send>) {}
    }

    let grid = Signal::new(true);
    let model = MenuModel::new()
        // App menu with localized labels: none may be hardcoded English.
        // Declared after File, so the snapshot keeps it there and the macOS
        // backend moves it first.
        .menu(lit!("&File"), |m| {
            m.item(MenuEntry::new(lit!("&New")).intent("app.new"))
                .item(MenuEntry::new(lit!("Show &Grid")).checkable(grid.clone()))
        })
        .standard_menu(
            StandardMenu::app()
                .quit(lit!("Quitter"))
                .hide_others(lit!("Masquer les autres"))
                .show_all(lit!("Tout afficher")),
        );

    let backend = MemoryNativeMenuBackend::new();
    let handle = NativeMenuHandle::new(backend.clone());
    let mut app_state: HashMap<TypeId, Box<dyn Any>> = HashMap::new();
    app_state.insert(TypeId::of::<NativeMenuHandle>(), Box::new(handle));
    let poster: Arc<dyn AppEventPoster> = Arc::new(NullPoster);

    let mut t = tree_with_window();
    t.set_app_context(Rc::new(
        teksilo_core::event_source::TreeAppContext::empty()
            .with_app_state(app_state)
            .with_poster(poster),
    ));
    let _mb = t.add(MenuBar::from_model(model).native_on_macos(NativeMenuMode::Coexist));
    t.layout(teksilo_canvas::SizeProposal::exact(800.0, 100.0));

    let snap = backend
        .menu_for(TeksiloWindowId::new(1))
        .expect("native snapshot recorded for the window");

    // The App menu keeps its declared place in the snapshot (the macOS
    // backend puts it first), with the localized labels (not "Quit"), the
    // defaults resolved, and a routed Quit: this model set no quit intent,
    // so the row asks the application to quit.
    assert_eq!(snap.roots.len(), 2, "the declared App menu, none injected");
    match &snap.roots[1] {
        NativeMenuNode::Standard {
            role: StandardMenuRole::App,
            labels,
            quit_item,
            settings_item,
        } => {
            assert_eq!(labels.quit, "Quitter", "Quit label routes through i18n");
            assert_eq!(labels.hide_others, "Masquer les autres");
            assert_eq!(labels.show_all, "Tout afficher");
            assert_eq!(labels.about, "About", "default About label resolved");
            assert_eq!(labels.services, "Services", "default Services label");
            assert_eq!(labels.hide, "Hide", "default Hide label");
            let quit = quit_item.as_ref().expect("Quit is always routed");
            assert_eq!(
                quit.key_equiv.as_ref().map(|k| (k.key.as_str(), k.command)),
                Some(("q", true)),
                "the conventional ⌘Q, no quit shortcut named"
            );
            assert!(settings_item.is_none(), "no settings intent, no row");
        }
        other => panic!("expected the declared App menu, got {other:?}"),
    }

    // File submenu: mnemonics stripped, checkable reflects the bound signal.
    let file = snap
        .roots
        .iter()
        .find_map(|n| match n {
            NativeMenuNode::Submenu { title, children } if title == "File" => Some(children),
            _ => None,
        })
        .expect("File submenu in snapshot");
    assert!(
        file.iter()
            .any(|n| matches!(n, NativeMenuNode::Item { title, .. } if title == "New")),
        "New item present, '&' stripped"
    );
    assert!(
        file.iter().any(|n| matches!(
            n,
            NativeMenuNode::Item { title, check: NativeCheck::On, .. } if title == "Show Grid"
        )),
        "checkable item reflects the bound signal (On) with stripped title"
    );
}

/// A bare focusable leaf, so a bar has somewhere to Tab *to*. The menu
/// tests need a destination outside the bar to tell "focus moved on" from
/// "focus went nowhere".
#[derive(Debug)]
struct FocusableLeaf;
impl Widget for FocusableLeaf {
    fn build(&mut self, ctx: &mut BuildContext) -> Vec<WidgetId> {
        ctx.apply_self_handlers(HandlerSet::new().focusable(true));
        vec![]
    }
    fn layout_response(
        &self,
        proposal: SizeProposal,
        _ctx: &LayoutContext,
    ) -> teksilo_core::widget::LayoutResponse {
        proposal.resolve(12.0, 12.0).into()
    }
}

/// Tab is an *exit* gesture for a menu, not a navigation one.
///
/// ARIA APG's Menu pattern is unqualified about it: Tab "moves focus out
/// of the menu or menubar, and closes all menus and submenus". Only the
/// arrows navigate within. So one Tab must do two things — close the
/// dropdown, and leave focus past the trigger it belongs to. Focus landing
/// anywhere *behind* a still-open menu is WCAG 2.2 SC 2.4.11 (Focus Not
/// Obscured), and focus landing on an arbitrary widget decided by arena
/// insertion order is the same bug wearing a different hat.
#[test]
fn arrow_down_then_tab_closes_dropdown_and_lands_past_trigger() {
    let mut t = tree_with_window();
    let mb = t.add(
        MenuBar::new()
            .menu(lit!("&File"), || {
                Box::new(
                    MenuList::new()
                        .item(MenuItem::new(lit!("New")))
                        .item(MenuItem::new(lit!("Open"))),
                )
            })
            .menu(lit!("&Edit"), || {
                Box::new(MenuList::new().item(MenuItem::new(lit!("Cut"))))
            }),
    );
    // A sibling root *after* the bar — the honest Tab destination.
    let after = t.add(FocusableLeaf);
    t.layout(teksilo_canvas::SizeProposal::exact(800.0, 600.0));

    let triggers = collect_descendants_with_role(&t, mb, Role::MenuItem);
    assert_eq!(triggers.len(), 2, "two top-level triggers");

    // ArrowDown on a focused trigger opens its dropdown.
    t.focus(triggers[0]);
    t.press_key(Key::ArrowDown, Modifiers::NONE);
    assert!(
        t.accessibility_node(triggers[0]).is_expanded(),
        "precondition: ArrowDown opens the File dropdown"
    );
    assert_ne!(
        t.focused(),
        Some(triggers[0]),
        "precondition: opening moves focus off the trigger, into the menu"
    );

    t.press_key(Key::Tab, Modifiers::NONE);

    // The load-bearing assertion. `is_expanded` only reflects
    // `MenuContext::open_index`, which `MenuOverlayHost`'s blur handler
    // clears on *any* FocusLost — so it goes false whether or not the
    // panel itself was actually taken down. Ask the overlay stack, or this
    // test passes with the focus-out rule entirely disabled and the
    // dropdown still on screen, which is precisely the WCAG 2.2 SC 2.4.11
    // failure it exists to catch.
    assert!(
        t.active_overlays().is_empty(),
        "the dropdown panel itself must not survive Tab"
    );
    assert!(
        !t.accessibility_node(triggers[0]).is_expanded(),
        "and the trigger must stop announcing itself as expanded"
    );
    assert_eq!(
        t.focused(),
        Some(after),
        "Tab must land on the first stop past the trigger"
    );
}

/// Sideways bar navigation keeps exactly one menu up, with focus in it.
///
/// `MenuContext::navigate` moves focus to the outgoing trigger and then
/// opens the next menu, queueing two `request_focus` calls on one
/// `EventContext` — only the last survives the drain — after an
/// `EventContext::dismiss_all_except_hosts`. That ordering is why the
/// focus-out rule cannot see this transition at all: the dismissal has
/// already cleared focus by the time any focus move reaches
/// `dismiss_overlays_left_by_focus`.
///
/// So this is a **guard, not a probe** — it passes with the focus-out rule
/// disabled, and is here to catch a future change that lets the rule reach
/// this path and eat the menu `navigate` just opened. Stated plainly so
/// nobody reads a green tick here as evidence the mechanism works; the
/// tests that actually exercise it are in `focus_impl.rs`'s
/// `tests_focus_out_dismissal` and `menu_list.rs`.
#[test]
fn sideways_navigate_does_not_orphan_focus() {
    let mut t = tree_with_window();
    let mb = t.add(
        MenuBar::new()
            .menu(lit!("&File"), || {
                Box::new(MenuList::new().item(MenuItem::new(lit!("New"))))
            })
            .menu(lit!("&Edit"), || {
                Box::new(MenuList::new().item(MenuItem::new(lit!("Cut"))))
            }),
    );
    t.layout(teksilo_canvas::SizeProposal::exact(800.0, 600.0));
    let triggers = collect_descendants_with_role(&t, mb, Role::MenuItem);

    t.focus(triggers[0]);
    t.press_key(Key::ArrowDown, Modifiers::NONE);
    assert!(t.accessibility_node(triggers[0]).is_expanded());

    t.press_key(Key::ArrowRight, Modifiers::NONE);
    assert!(
        t.accessibility_node(triggers[1]).is_expanded(),
        "ArrowRight must leave the Edit menu open, not dismissed by the focus-out rule"
    );
    assert!(
        !t.accessibility_node(triggers[0]).is_expanded(),
        "and must close the File menu it navigated away from"
    );
    assert_eq!(
        t.active_overlays().len(),
        1,
        "exactly one menu overlay stays up across sideways navigation"
    );
    // The orphan the name warns about: an open menu nobody is standing in.
    assert!(
        t.focused().is_some_and(|f| f != triggers[0]),
        "focus must land in the menu that was just opened, not be left behind"
    );
}

// ── The open state follows the dropdown ──────────────────────────────

const WINDOW: SizeProposal = SizeProposal {
    width: Some(800.0),
    height: Some(600.0),
};

/// Lay out, let every animation and deferred dismissal finish, lay out again.
fn settle(t: &mut WidgetTree) {
    t.layout(WINDOW);
    t.advance_time(std::time::Duration::from_secs(1));
    t.layout(WINDOW);
}

/// Activate the menu item labelled `label` the way a screen reader does.
fn activate_item(t: &mut WidgetTree, label: &str) {
    let item = t.find_by_label(label).expect("the item is showing");
    assert!(t.dispatch_access_action(
        teksilo_core::accessibility::widget_id_to_node_id(item),
        teksilo_core::accesskit::Action::Click,
        None,
        &mut teksilo_core::window::NoopWindowOps,
    ));
    settle(t);
}

/// Whether focus is in an open menu, which is where opening one puts it,
/// and that menu holds the item labelled `item`. Independent of the
/// trigger's `expanded` state, which is what these tests are about.
fn focus_is_in_menu_holding(t: &WidgetTree, item: &str) -> bool {
    let Some(menu) = t.focused() else {
        return false;
    };
    t.accessibility_node(menu).role() == Role::Menu
        && t.find_by_label(item)
            .is_some_and(|item| t.is_descendant_of(item, menu))
}

/// Choosing an item in a submenu closes every menu, and the trigger stops
/// reporting its menu open.
///
/// The bar's `open_index` was reset only when focus left an open menu, and
/// this route closes the menus without that happening. File went on saying
/// it was expanded with nothing open, and since a press on a trigger toggles
/// on `open_index`, the next click on File "closed" it and only a second one
/// opened it (reader finding chrome-v02, which saw it with Alt+F).
#[test]
fn choosing_a_submenu_item_leaves_the_trigger_collapsed() {
    let chosen = std::rc::Rc::new(std::cell::Cell::new(0_u32));
    let count = chosen.clone();
    let mut t = tree_with_window();
    let mb = t.add(MenuBar::new().menu(lit!("&File"), move || {
        let count = count.clone();
        Box::new(
            MenuList::new()
                .item(MenuItem::new(lit!("Open")).on_activate_fn(|_| {}))
                .item(MenuItem::submenu(lit!("Open Recent"), move || {
                    let count = count.clone();
                    Box::new(
                        MenuList::new().item(
                            MenuItem::new(lit!("document-1.txt"))
                                .on_activate_fn(move |_| count.set(count.get() + 1)),
                        ),
                    )
                })),
        )
    }));
    settle(&mut t);
    let file = collect_descendants_with_role(&t, mb, Role::MenuItem)[0];

    t.click(file);
    settle(&mut t);
    assert!(
        focus_is_in_menu_holding(&t, "Open"),
        "precondition: File is open"
    );
    activate_item(&mut t, "Open Recent");
    activate_item(&mut t, "document-1.txt");
    assert_eq!(chosen.get(), 1, "precondition: the submenu item ran");
    assert!(
        t.active_overlays().is_empty(),
        "precondition: every menu closed"
    );

    assert!(
        !t.accessibility_node(file).is_expanded(),
        "File no longer reports its menu open"
    );
    t.click(file);
    settle(&mut t);
    assert!(focus_is_in_menu_holding(&t, "Open"), "one click opens File");
}

/// Opening the menu that is already open keeps it reported open. The
/// overlay it replaces is dismissed after the new one has claimed
/// `open_index`, so that dismissal must not clear it. ArrowRight in a bar
/// with a single menu wraps round to that menu.
#[test]
fn reopening_the_open_menu_keeps_it_reported_open() {
    let mut t = tree_with_window();
    let mb = t.add(MenuBar::new().menu(lit!("&File"), || {
        Box::new(MenuList::new().item(MenuItem::new(lit!("Open")).on_activate_fn(|_| {})))
    }));
    settle(&mut t);
    let file = collect_descendants_with_role(&t, mb, Role::MenuItem)[0];

    t.click(file);
    settle(&mut t);
    assert!(
        focus_is_in_menu_holding(&t, "Open"),
        "precondition: File is open"
    );

    t.press_key(Key::ArrowRight, Modifiers::NONE);
    settle(&mut t);
    assert!(
        focus_is_in_menu_holding(&t, "Open"),
        "File is open after wrapping round to it"
    );
    assert!(
        t.accessibility_node(file).is_expanded(),
        "and reports itself open"
    );
}

/// Moving the keyboard into a submenu leaves its menu open, and the trigger
/// goes on reporting it open. A submenu's content is detached, never an arena
/// descendant of the menu that opened it, so focus entering it leaves the
/// menu's own list while the menu stays on screen: the open state has to
/// follow the menu's overlay, not where focus is.
#[test]
fn entering_a_submenu_keeps_its_menu_reported_open() {
    let mut t = tree_with_window();
    let mb = t.add(MenuBar::new().menu(lit!("&File"), || {
        Box::new(
            MenuList::new()
                .item(MenuItem::submenu(lit!("Open Recent"), || {
                    Box::new(
                        MenuList::new()
                            .item(MenuItem::new(lit!("document-1.txt")).on_activate_fn(|_| {})),
                    )
                }))
                .item(MenuItem::new(lit!("Open")).on_activate_fn(|_| {})),
        )
    }));
    settle(&mut t);
    let file = collect_descendants_with_role(&t, mb, Role::MenuItem)[0];

    t.click(file);
    settle(&mut t);
    // ArrowDown highlights the first row, "Open Recent", and ArrowRight
    // opens its submenu with focus in it.
    t.press_key(Key::ArrowDown, Modifiers::NONE);
    t.press_key(Key::ArrowRight, Modifiers::NONE);
    settle(&mut t);
    assert!(
        focus_is_in_menu_holding(&t, "document-1.txt"),
        "precondition: focus is in the submenu"
    );
    assert!(
        t.accessibility_node(file).is_expanded(),
        "File reports its menu open while its submenu has focus"
    );
}

// A model-built menu bar's commands, chosen in the window, reach the
// window's own actions: a scoped one on its root, and the focused widget's.

type Heard = std::rc::Rc<std::cell::RefCell<Vec<&'static str>>>;

/// A focusable editor answering `app.copy` itself.
#[derive(Debug)]
struct CopyingEditor(Heard);

impl Widget for CopyingEditor {
    fn build(&mut self, ctx: &mut BuildContext) -> Vec<WidgetId> {
        let heard = self.0.clone();
        ctx.register_action(
            teksilo_core::Action::new("app.copy")
                .on_invoke(move |_, _| heard.borrow_mut().push("editor copies")),
        );
        ctx.apply_self_handlers(teksilo_core::widget_builder::HandlerSet::new().focusable(true));
        vec![]
    }

    fn layout_response(
        &self,
        proposal: SizeProposal,
        _ctx: &LayoutContext,
    ) -> teksilo_core::widget::LayoutResponse {
        proposal.resolve(200.0, 40.0).into()
    }
}

/// A window's root: `app.save` answered by a scoped action on it, a menu bar
/// with File > Save and Edit > Copy, and an editor below it.
struct MenuWindow {
    heard: Heard,
    editor: std::rc::Rc<std::cell::Cell<Option<WidgetId>>>,
    /// Build the bar collapsed to its hamburger.
    collapsed: bool,
    /// The bar's model, kept for a test that changes it.
    model: std::rc::Rc<std::cell::RefCell<Option<crate::menu::MenuModel>>>,
}

impl std::fmt::Debug for MenuWindow {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("MenuWindow")
    }
}

impl Widget for MenuWindow {
    fn build(&mut self, ctx: &mut BuildContext) -> Vec<WidgetId> {
        let heard = self.heard.clone();
        ctx.register_action(
            teksilo_core::Action::new("app.save")
                .on_invoke(move |_, _| heard.borrow_mut().push("root saves")),
        );
        let model = crate::menu::MenuModel::new()
            .menu(lit!("&File"), |m| {
                m.item(crate::menu::MenuEntry::new(lit!("Save")).intent("app.save"))
            })
            .menu(lit!("&Edit"), |m| {
                m.item(crate::menu::MenuEntry::new(lit!("Copy")).intent("app.copy"))
            });
        *self.model.borrow_mut() = Some(model.clone());
        let editor = ctx.add(CopyingEditor(self.heard.clone()));
        self.editor.set(Some(editor));
        let mut bar = MenuBar::from_model(model);
        if self.collapsed {
            bar = bar.collapse_policy(CollapsePolicy::Always);
        }
        let column = ctx.add(crate::primitives::VStack::new().child(bar).child(editor));
        vec![column]
    }

    fn layout_response(
        &self,
        proposal: SizeProposal,
        _ctx: &LayoutContext,
    ) -> teksilo_core::widget::LayoutResponse {
        proposal.resolve(800.0, 600.0).into()
    }

    fn place_children(
        &self,
        bounds: teksilo_canvas::Rect,
        _proposal: SizeProposal,
        children: &mut [teksilo_core::widget::WidgetPlacement],
        _ctx: &LayoutContext,
    ) {
        for child in children {
            child.origin = bounds.origin();
            child.size = bounds.size();
        }
    }
}

/// Focus the editor, open the menu titled `menu` and click its row `row`.
/// Returns what the actions heard.
fn choose_with_the_editor_focused(menu: &str, row: &str) -> Vec<&'static str> {
    let heard = Heard::default();
    let editor = std::rc::Rc::new(std::cell::Cell::new(None));
    let mut t = tree_with_window();
    t.add(MenuWindow {
        heard: heard.clone(),
        editor: editor.clone(),
        collapsed: false,
        model: Default::default(),
    });
    let proposal = teksilo_canvas::SizeProposal::exact(800.0, 600.0);
    t.layout(proposal);
    let editor = editor.get().expect("the editor was built");
    t.focus(editor);
    let trigger = t.find_by_label(menu).expect("the menu's trigger");
    t.click(trigger);
    t.layout(proposal);
    let row = t.find_by_label(row).expect("the menu's row");
    t.click(row);
    t.layout(proposal);
    assert_eq!(
        t.focused(),
        Some(editor),
        "closing the menu gives focus back"
    );
    heard.borrow().clone()
}

#[test]
fn a_model_menu_row_reaches_a_scoped_action_on_the_window_root() {
    assert_eq!(
        choose_with_the_editor_focused("File", "Save"),
        ["root saves"]
    );
}

#[test]
fn a_model_menu_row_reaches_the_focused_widgets_action_first() {
    assert_eq!(
        choose_with_the_editor_focused("Edit", "Copy"),
        ["editor copies"]
    );
}

#[test]
fn a_menu_opened_by_a_click_gives_focus_back_to_the_editor_on_escape() {
    let heard = Heard::default();
    let editor = std::rc::Rc::new(std::cell::Cell::new(None));
    let mut t = tree_with_window();
    t.add(MenuWindow {
        heard,
        editor: editor.clone(),
        collapsed: false,
        model: Default::default(),
    });
    let proposal = teksilo_canvas::SizeProposal::exact(800.0, 600.0);
    t.layout(proposal);
    let editor = editor.get().expect("the editor was built");
    t.focus(editor);
    let trigger = t.find_by_label("File").expect("the File trigger");
    t.click(trigger);
    t.layout(proposal);
    assert_ne!(t.focused(), Some(editor), "the open menu holds focus");
    t.press_key(Key::Escape, Modifiers::NONE);
    t.layout(proposal);
    assert_eq!(
        t.focused(),
        Some(editor),
        "not the trigger the click focused on its way"
    );
}

/// With a menu bar's menu open, `can_handle` answers for the editor the menu
/// gives focus back to, where a row's command will be sent from: the
/// editor's own `app.copy`, the root's `app.save`, nothing else.
#[test]
fn with_a_menu_open_can_handle_answers_for_the_editor_under_it() {
    let editor = std::rc::Rc::new(std::cell::Cell::new(None));
    let mut t = tree_with_window();
    t.add(MenuWindow {
        heard: Heard::default(),
        editor: editor.clone(),
        collapsed: false,
        model: Default::default(),
    });
    let proposal = teksilo_canvas::SizeProposal::exact(800.0, 600.0);
    t.layout(proposal);
    let editor = editor.get().expect("the editor was built");
    t.focus(editor);
    let trigger = t.find_by_label("Edit").expect("the Edit trigger");
    t.click(trigger);
    t.layout(proposal);
    assert_ne!(t.focused(), Some(editor), "the open menu holds focus");
    assert!(t.can_handle("app.copy"), "the editor's own action");
    assert!(t.can_handle("app.save"), "the root's");
    assert!(!t.can_handle("app.nobody"));
    let focus = t.focused().expect("a row has focus");
    assert!(
        !t.can_handle_from(focus, "app.copy"),
        "from the row itself the editor is off the walk"
    );
}

// ── Where focus goes: a click leaves it in the editor, F10 takes it ──
//
// Triggers are built with `focus_on_click(false)`: a click opens a menu and
// the editor keeps focus, so the menu gives focus back to the editor and a
// row's command, sent from focus, acts on it. F10, a bare Alt tap and
// Alt+letter focus the bar on purpose, as on Windows: Escape in an open menu
// goes back to its title, a second Escape back to the editor, and a chosen
// row ends with the editor focused and acting.

/// A window with a model menu bar (`&File` > Save, `&Edit` > Copy) over an
/// editor answering `app.copy`, the editor focused.
struct Bar {
    t: WidgetTree,
    heard: Heard,
    editor: WidgetId,
    model: crate::menu::MenuModel,
}

impl Bar {
    fn new(collapsed: bool) -> Self {
        let heard = Heard::default();
        let editor = std::rc::Rc::new(std::cell::Cell::new(None));
        let model = std::rc::Rc::new(std::cell::RefCell::new(None));
        let mut t = collapsible_tree();
        t.add(MenuWindow {
            heard: heard.clone(),
            editor: editor.clone(),
            collapsed,
            model: model.clone(),
        });
        t.layout(WINDOW);
        let editor = editor.get().expect("the editor was built");
        let model = model.borrow().clone().expect("the bar's model");
        let mut bar = Bar {
            t,
            heard,
            editor,
            model,
        };
        bar.settle();
        bar.t.focus(editor);
        bar
    }

    fn settle(&mut self) {
        self.t.layout(WINDOW);
        self.t.advance_time(std::time::Duration::from_secs(1));
        self.t.layout(WINDOW);
    }

    fn trigger(&self, label: &str) -> WidgetId {
        self.t.find_by_label(label).expect("the trigger")
    }

    fn click(&mut self, label: &str) {
        let id = self
            .t
            .find_by_label(label)
            .expect("a widget with that label");
        self.t.click(id);
        self.settle();
    }

    fn key(&mut self, key: Key, modifiers: Modifiers) {
        self.t.press_key(key, modifiers);
        self.settle();
    }

    /// What the window does with a key the bar's dispatcher takes (F10, Alt
    /// tap, Alt+letter), as `teksilo-app`'s `apply_menubar_action` does it:
    /// reveal a collapsed bar, focus the trigger, and for a mnemonic ask the
    /// trigger to expand.
    fn menubar_key(&mut self, key: Key, modifiers: Modifiers) {
        let action = self
            .t
            .window_state()
            .and_then(|w| w.menubar_dispatcher())
            .and_then(|d| d.try_handle(&MenubarKeyEvent { key, modifiers }))
            .expect("the bar's dispatcher takes the key");
        let (trigger, reveal, open) = match action {
            MenubarAction::FocusTrigger { trigger_id, reveal } => (trigger_id, reveal, false),
            MenubarAction::OpenMenu { trigger_id, reveal } => (trigger_id, reveal, true),
            MenubarAction::Intercept => panic!("the key matched no menu"),
        };
        if let Some(reveal) = reveal {
            self.t
                .run_with_event_context(&mut teksilo_core::window::NoopWindowOps, |ctx| {
                    reveal(ctx)
                });
            self.t.layout(WINDOW);
        }
        self.t.focus(trigger);
        if open {
            self.t.dispatch_access_action(
                teksilo_core::accessibility::widget_id_to_node_id(trigger),
                teksilo_core::accesskit::Action::Expand,
                None,
                &mut teksilo_core::window::NoopWindowOps,
            );
        }
        self.settle();
    }

    fn heard(&self) -> Vec<&'static str> {
        self.heard.borrow().clone()
    }
}

#[test]
fn a_click_on_a_trigger_never_takes_focus_from_the_editor() {
    let mut b = Bar::new(false);
    b.click("Edit");
    assert!(
        focus_is_in_menu_holding(&b.t, "Copy"),
        "precondition: Edit is open"
    );
    // A second click on the open menu's title closes it.
    b.click("Edit");
    assert!(b.t.active_overlays().is_empty(), "precondition: closed");
    assert_eq!(b.t.focused(), Some(b.editor));
}

#[test]
fn a_menu_opened_by_a_click_acts_on_the_editor_and_leaves_it_focused() {
    let mut b = Bar::new(false);
    b.click("Edit");
    b.click("Copy");
    assert_eq!(b.heard(), ["editor copies"]);
    assert_eq!(b.t.focused(), Some(b.editor));
}

#[test]
fn the_triggers_stay_tab_stops() {
    let b = Bar::new(false);
    let stops = b.t.tab_stops_within(b.t.roots()[0]);
    for label in ["File", "Edit"] {
        assert!(stops.contains(&b.trigger(label)), "{label}");
    }
}

#[test]
fn f10_then_escape_goes_back_to_the_editor() {
    let mut b = Bar::new(false);
    b.menubar_key(Key::F10, Modifiers::NONE);
    assert_eq!(
        b.t.focused(),
        Some(b.trigger("File")),
        "F10 focuses the bar"
    );
    b.key(Key::Escape, Modifiers::NONE);
    assert_eq!(b.t.focused(), Some(b.editor));
}

#[test]
fn after_f10_escape_closes_the_menu_then_leaves_the_bar() {
    let mut b = Bar::new(false);
    b.menubar_key(Key::F10, Modifiers::NONE);
    b.key(Key::ArrowDown, Modifiers::NONE);
    assert!(
        focus_is_in_menu_holding(&b.t, "Save"),
        "precondition: File is open"
    );
    b.key(Key::Escape, Modifiers::NONE);
    assert!(
        b.t.active_overlays().is_empty(),
        "the first Escape closes File"
    );
    assert_eq!(
        b.t.focused(),
        Some(b.trigger("File")),
        "and stays on its title"
    );
    b.key(Key::Escape, Modifiers::NONE);
    assert_eq!(b.t.focused(), Some(b.editor), "the second leaves the bar");
}

#[test]
fn after_f10_a_chosen_command_acts_on_the_editor_and_leaves_it_focused() {
    let mut b = Bar::new(false);
    b.menubar_key(Key::F10, Modifiers::NONE);
    b.key(Key::ArrowRight, Modifiers::NONE);
    assert!(
        focus_is_in_menu_holding(&b.t, "Copy"),
        "precondition: Edit is open"
    );
    b.key(Key::ArrowDown, Modifiers::NONE);
    b.key(Key::Enter, Modifiers::NONE);
    assert_eq!(b.heard(), ["editor copies"]);
    assert_eq!(b.t.focused(), Some(b.editor));
}

#[test]
fn after_moving_to_the_next_menu_escape_lands_on_its_title() {
    let mut b = Bar::new(false);
    b.menubar_key(Key::F10, Modifiers::NONE);
    b.key(Key::ArrowDown, Modifiers::NONE);
    b.key(Key::ArrowRight, Modifiers::NONE);
    assert!(
        focus_is_in_menu_holding(&b.t, "Copy"),
        "precondition: Edit is open"
    );
    b.key(Key::Escape, Modifiers::NONE);
    assert_eq!(b.t.focused(), Some(b.trigger("Edit")));
    b.key(Key::Escape, Modifiers::NONE);
    assert_eq!(b.t.focused(), Some(b.editor));
}

/// A model change rebuilds the bar while F10 holds focus on a title: the
/// widget focused before F10 is still the one Escape gives focus back to.
#[test]
fn after_f10_a_rebuilt_bar_still_leaves_for_the_editor() {
    let mut b = Bar::new(false);
    b.menubar_key(Key::F10, Modifiers::NONE);
    let before = b.trigger("File");
    assert_eq!(b.t.focused(), Some(before), "precondition: F10");
    b.model.push_menu(lit!("&View"), |m| {
        m.item(crate::menu::MenuEntry::new(lit!("Zoom")).intent("app.zoom"))
    });
    b.settle();
    assert_ne!(
        b.trigger("File"),
        before,
        "precondition: the bar was rebuilt"
    );
    assert_eq!(
        b.t.focused(),
        Some(b.trigger("File")),
        "precondition: focus came back to the new title"
    );
    b.key(Key::Escape, Modifiers::NONE);
    assert_eq!(b.t.focused(), Some(b.editor));
}

/// Hovering from one open menu's title to the next opens that one in its
/// place, as a click-opened menu bar does; Escape then closes it, and focus,
/// never taken by a click, is back in the editor.
#[test]
fn a_menu_switched_by_hover_closes_on_escape_back_to_the_editor() {
    let mut b = Bar::new(false);
    b.click("File");
    assert!(
        focus_is_in_menu_holding(&b.t, "Save"),
        "precondition: File is open"
    );
    let edit = b.trigger("Edit");
    let at = {
        let r = b.t.bounds(edit);
        teksilo_canvas::Point::new(r.x + r.width / 2.0, r.y + r.height / 2.0)
    };
    b.t.dispatch_event(teksilo_core::event::WidgetEvent::pointer_move(at));
    b.settle();
    assert!(
        focus_is_in_menu_holding(&b.t, "Copy"),
        "hovering Edit opened it in File's place"
    );
    b.key(Key::Escape, Modifiers::NONE);
    assert!(b.t.active_overlays().is_empty(), "Escape closed Edit");
    assert_eq!(b.t.focused(), Some(b.editor));
}

#[cfg(not(target_os = "macos"))]
#[test]
fn a_menu_opened_by_its_mnemonic_acts_on_the_editor() {
    let mut b = Bar::new(false);
    b.menubar_key(Key::Character('e'), Modifiers::ALT);
    assert!(
        focus_is_in_menu_holding(&b.t, "Copy"),
        "precondition: Edit is open"
    );
    b.click("Copy");
    assert_eq!(b.heard(), ["editor copies"]);
    assert_eq!(b.t.focused(), Some(b.editor));
}

#[test]
fn a_collapsed_bar_acts_on_the_editor_and_gives_it_focus_back() {
    let mut b = Bar::new(true);
    b.click("Menu");
    b.click("Edit");
    assert!(
        focus_is_in_menu_holding(&b.t, "Copy"),
        "precondition: Edit is open"
    );
    b.click("Copy");
    assert_eq!(b.heard(), ["editor copies"]);
    assert_eq!(b.t.focused(), Some(b.editor));
}

#[test]
fn a_collapsed_bar_closed_by_escape_gives_the_editor_focus_back() {
    let mut b = Bar::new(true);
    b.click("Menu");
    assert_eq!(
        b.t.focused(),
        Some(b.trigger("File")),
        "precondition: revealing the bar focuses its first title"
    );
    b.key(Key::Escape, Modifiers::NONE);
    assert_eq!(b.t.focused(), Some(b.editor));
}

// ── A model row greys out when nothing on its route takes its intent ──

/// Add File > Print (`app.print`, which nothing in the window takes) and
/// File > Export (`app.print` with a closure) to the bar's model.
fn add_print_rows(b: &mut Bar) {
    use crate::menu::{MenuEntry, MenuNode};
    b.model.modify(|nodes| {
        if let Some(MenuNode::Submenu { children, .. }) = nodes.first_mut() {
            children.push(MenuNode::Item(
                MenuEntry::new(lit!("Print")).intent("app.print"),
            ));
            children.push(MenuNode::Item(
                MenuEntry::new(lit!("Export"))
                    .intent("app.print")
                    .on_activate(|_| {}),
            ));
        }
    });
    b.settle();
}

fn row_enabled(b: &Bar, label: &str) -> bool {
    let row = b.t.find_by_label(label).expect("the row is showing");
    b.t.is_enabled(row)
}

#[test]
fn a_model_row_greys_out_while_nothing_on_its_route_takes_its_intent() {
    let mut b = Bar::new(false);
    add_print_rows(&mut b);
    b.click("File");
    assert!(row_enabled(&b, "Save"), "the root takes app.save");
    assert!(!row_enabled(&b, "Print"), "nothing takes app.print");
    assert!(
        row_enabled(&b, "Export"),
        "a row with a closure stays enabled"
    );
}

/// After F10 the menu gives focus back to its title, but its rows act on
/// the editor focused before the bar: Edit > Copy, which only the editor
/// takes, is enabled. It read the title's route, which misses the editor.
#[test]
fn after_f10_a_row_answers_for_the_editor_not_the_title() {
    let mut b = Bar::new(false);
    b.menubar_key(Key::F10, Modifiers::NONE);
    b.key(Key::ArrowRight, Modifiers::NONE);
    b.key(Key::ArrowDown, Modifiers::NONE);
    assert!(
        focus_is_in_menu_holding(&b.t, "Copy"),
        "precondition: Edit is open from the keyboard"
    );
    assert!(row_enabled(&b, "Copy"));
}

/// An open menu's rows follow what their route takes while it is open: an
/// application action disabled meanwhile greys its row out.
#[test]
fn an_open_menus_rows_follow_the_application_scope() {
    #[derive(Debug)]
    struct Prints(Signal<bool>);
    impl Widget for Prints {
        fn build(&mut self, ctx: &mut BuildContext) -> Vec<WidgetId> {
            ctx.register_action_global(
                teksilo_core::Action::new("app.print")
                    .enabled_when(self.0.clone())
                    .on_invoke(|_, _| {}),
            );
            vec![]
        }
        fn layout_response(
            &self,
            proposal: SizeProposal,
            _ctx: &LayoutContext,
        ) -> teksilo_core::widget::LayoutResponse {
            proposal.resolve(0.0, 0.0).into()
        }
    }
    let can_print = Signal::new(true);
    let mut application = WidgetTree::new();
    application.add(Prints(can_print.clone()));
    let scope = teksilo_core::ApplicationScope::new();
    application.publish_application_scope(&scope);

    let mut b = Bar::new(false);
    b.t.set_application_scope(Some(scope));
    add_print_rows(&mut b);
    b.click("File");
    assert!(row_enabled(&b, "Print"), "the application takes app.print");
    can_print.set(false);
    b.settle();
    assert!(
        !row_enabled(&b, "Print"),
        "and stops while the menu is open"
    );
}

/// A two-way check or radio row with an intent nobody takes stays enabled:
/// choosing it writes its state, which is something to do, as in the native
/// bar, where that write is the row's action. A reflect-only row writes
/// nothing, so it greys out like a plain one.
#[test]
fn a_two_way_check_or_radio_row_never_greys_out() {
    use crate::menu::{MenuEntry, MenuNode};
    let mut b = Bar::new(false);
    let grid = Signal::new(false);
    let density = Signal::new(0usize);
    b.model.modify(|nodes| {
        if let Some(MenuNode::Submenu { children, .. }) = nodes.first_mut() {
            children.push(MenuNode::Item(
                MenuEntry::new(lit!("Grid"))
                    .checkable(grid.clone())
                    .intent("app.print"),
            ));
            children.push(MenuNode::Item(
                MenuEntry::new(lit!("Dense"))
                    .radio(1, density.clone())
                    .intent("app.print"),
            ));
            children.push(MenuNode::Item(
                MenuEntry::new(lit!("Ruler"))
                    .checked(grid.clone())
                    .intent("app.print"),
            ));
        }
    });
    b.settle();
    b.click("File");
    assert!(row_enabled(&b, "Grid"), "a two-way check row");
    assert!(row_enabled(&b, "Dense"), "a two-way radio row");
    assert!(
        !row_enabled(&b, "Ruler"),
        "a reflect-only row writes nothing"
    );
}

/// Rebuild the bar `b` shows by changing its model, and check it was. Both
/// menus are opened and closed first, so each has been built once.
fn rebuild_the_bar(b: &mut Bar) {
    for menu in ["File", "Edit"] {
        b.click(menu);
        b.key(Key::Escape, Modifiers::NONE);
    }
    assert_eq!(b.t.focused(), Some(b.editor), "precondition");
    let before = b.trigger("Edit");
    b.model.push_menu(lit!("&View"), |m| {
        m.item(crate::menu::MenuEntry::new(lit!("Zoom")).intent("app.zoom"))
    });
    b.settle();
    assert_ne!(
        b.trigger("Edit"),
        before,
        "precondition: the bar was rebuilt"
    );
}

/// After the bar is rebuilt, the first menu opened by a click stays open
/// with focus in it and its rows live, and Escape gives focus back to the
/// editor. The menu used to be handed the id its menu list would have had
/// before it was built, so focus went to no widget, the overlay followed
/// focus out and closed, and the rows asked from a dead widget.
#[test]
fn after_a_rebuild_the_first_menu_opened_by_a_click_stays_open() {
    let mut b = Bar::new(false);
    rebuild_the_bar(&mut b);
    b.click("Edit");
    assert!(!b.t.active_overlays().is_empty(), "Edit stays open");
    assert!(focus_is_in_menu_holding(&b.t, "Copy"), "with focus in it");
    assert!(
        row_enabled(&b, "Copy"),
        "and its rows answer for the editor"
    );
    b.key(Key::Escape, Modifiers::NONE);
    assert!(b.t.active_overlays().is_empty());
    assert_eq!(b.t.focused(), Some(b.editor));
}

/// The same from the keyboard: after a rebuild, F10 and ArrowDown open File
/// with focus in it and its rows live; Escape closes it onto its title, and
/// a second Escape goes back to the editor.
#[test]
fn after_a_rebuild_the_first_menu_opened_from_the_keyboard_stays_open() {
    let mut b = Bar::new(false);
    rebuild_the_bar(&mut b);
    b.menubar_key(Key::F10, Modifiers::NONE);
    b.key(Key::ArrowDown, Modifiers::NONE);
    assert!(!b.t.active_overlays().is_empty(), "File stays open");
    assert!(focus_is_in_menu_holding(&b.t, "Save"), "with focus in it");
    assert!(row_enabled(&b, "Save"));
    b.key(Key::Escape, Modifiers::NONE);
    assert_eq!(b.t.focused(), Some(b.trigger("File")));
    b.key(Key::Escape, Modifiers::NONE);
    assert_eq!(b.t.focused(), Some(b.editor));
}

/// The bar rebuilt while F10 holds focus on a title: ArrowDown then opens
/// File with focus in it, and the Escapes go back as before the rebuild.
#[test]
fn a_bar_rebuilt_under_f10_opens_its_first_menu_and_keeps_it_open() {
    let mut b = Bar::new(false);
    b.menubar_key(Key::F10, Modifiers::NONE);
    b.model.push_menu(lit!("&View"), |m| {
        m.item(crate::menu::MenuEntry::new(lit!("Zoom")).intent("app.zoom"))
    });
    b.settle();
    assert_eq!(b.t.focused(), Some(b.trigger("File")), "precondition");
    b.key(Key::ArrowDown, Modifiers::NONE);
    assert!(!b.t.active_overlays().is_empty(), "File stays open");
    assert!(focus_is_in_menu_holding(&b.t, "Save"), "with focus in it");
    assert!(row_enabled(&b, "Save"));
    b.key(Key::Escape, Modifiers::NONE);
    assert_eq!(b.t.focused(), Some(b.trigger("File")));
    b.key(Key::Escape, Modifiers::NONE);
    assert_eq!(b.t.focused(), Some(b.editor));
}

/// A bar showing the application menu in a tree that belongs to no
/// application (no `ApplicationMenu` holder: a test, a tree built by hand)
/// says so once, not at every build of every such bar.
#[test]
fn an_application_bar_with_no_application_says_so_once() {
    use crate::menu::application::UNDECLARED_SAID;
    let before = UNDECLARED_SAID.with(|said| said.get());
    for _ in 0..3 {
        let mut t = tree_with_window();
        t.add(MenuBar::application());
        t.layout(teksilo_canvas::SizeProposal::exact(800.0, 600.0));
    }
    let said = UNDECLARED_SAID.with(|said| said.get()) - before;
    assert!(said <= 1, "said {said} times");
}

/// Edit > Copy and Edit > Cut in a model bar, over a text field: greyed out
/// while nothing is selected in the field, enabled once something is, as the
/// field answers when the menu opens.
#[test]
fn edit_rows_follow_the_fields_selection() {
    #[derive(Debug)]
    struct FieldWindow(std::rc::Rc<std::cell::Cell<Option<WidgetId>>>);
    impl Widget for FieldWindow {
        fn build(&mut self, ctx: &mut BuildContext) -> Vec<WidgetId> {
            use teksilo_core::shortcut::StandardEdit;
            let model = crate::menu::MenuModel::new().menu(lit!("&Edit"), |m| {
                m.item(crate::menu::MenuEntry::new(lit!("Cut")).intent(StandardEdit::Cut.id()))
                    .item(crate::menu::MenuEntry::new(lit!("Copy")).intent(StandardEdit::Copy.id()))
                    .item(
                        crate::menu::MenuEntry::new(lit!("Paste")).intent(StandardEdit::Paste.id()),
                    )
            });
            let field = ctx.add(crate::primitives::TextInputField::new(Signal::new(
                "hello".to_string(),
            )));
            self.0.set(Some(field));
            let bar = MenuBar::from_model(model);
            vec![ctx.add(crate::primitives::VStack::new().child(bar).child(field))]
        }

        fn layout_response(
            &self,
            proposal: SizeProposal,
            _ctx: &LayoutContext,
        ) -> teksilo_core::widget::LayoutResponse {
            proposal.resolve(800.0, 600.0).into()
        }
    }
    let field = std::rc::Rc::new(std::cell::Cell::new(None));
    let mut t = collapsible_tree();
    t.add(FieldWindow(field.clone()));
    t.layout(WINDOW);
    let field = field.get().expect("the field was built");
    let field = t.first_focusable_descendant(field).unwrap_or(field);
    let settle = |t: &mut WidgetTree| {
        t.layout(WINDOW);
        t.advance_time(std::time::Duration::from_secs(1));
        t.layout(WINDOW);
    };
    t.focus(field);
    let edit = t.find_by_label("Edit").expect("the Edit title");
    let enabled = |t: &WidgetTree, label: &str| {
        t.is_enabled(t.find_by_label(label).expect("the row is showing"))
    };

    t.click(edit);
    settle(&mut t);
    assert!(!enabled(&t, "Copy"), "nothing is selected");
    assert!(!enabled(&t, "Cut"), "nothing is selected");
    assert!(enabled(&t, "Paste"), "the field is editable");
    t.press_key(Key::Escape, Modifiers::NONE);
    settle(&mut t);
    assert_eq!(t.focused(), Some(field), "precondition: back in the field");

    t.press_key(Key::A, Modifiers::COMMAND);
    settle(&mut t);
    t.click(edit);
    settle(&mut t);
    assert!(enabled(&t, "Copy"), "after select all");
    assert!(enabled(&t, "Cut"), "after select all");
}

/// A title holding the keyboard focus is drawn highlighted, as Windows draws
/// the title F10 selects. It was highlighted only while its menu was open, so
/// F10 and Alt put the focus somewhere nothing showed (WCAG 2.2 SC 2.4.7).
#[test]
fn a_focused_title_is_drawn_highlighted() {
    let mut t = tree_with_window();
    let mb = t.add(MenuBar::new().menu(lit!("&File"), || {
        Box::new(MenuList::new().item(MenuItem::new(lit!("New"))))
    }));
    let after = t.add(FocusableLeaf);
    t.layout(teksilo_canvas::SizeProposal::exact(800.0, 600.0));
    let trigger = collect_descendants_with_role(&t, mb, Role::MenuItem)[0];
    let bounds = t.bounds(trigger);
    let fills_under_title = |t: &mut WidgetTree| {
        let frame = t.render();
        let inside = |x: f32, y: f32| bounds.contains(teksilo_canvas::Point::new(x, y));
        frame
            .decorations
            .iter()
            .filter(|d| d.color[3] > 0.0 && inside(d.rect[0] + 0.5, d.rect[1] + 0.5))
            .count()
            + frame
                .shapes
                .iter()
                .filter(|s| s.color[3] > 0.0 && inside(s.screen[0] + 0.5, s.screen[1] + 0.5))
                .count()
    };
    let at_rest = fills_under_title(&mut t);
    t.focus(trigger);
    t.layout(teksilo_canvas::SizeProposal::exact(800.0, 600.0));
    assert!(
        fills_under_title(&mut t) > at_rest,
        "the focused title has a background drawn under it"
    );
    t.focus(after);
    t.layout(teksilo_canvas::SizeProposal::exact(800.0, 600.0));
    assert_eq!(
        fills_under_title(&mut t),
        at_rest,
        "and loses it with the focus"
    );
}

// ── The bar follows the locale ──────────────────────────────────────

/// A bar over a File menu (Save) and a Help menu, titled in English and
/// French with mnemonics that change letter with the language
/// (`&File`/`&Fichier`, `&Help`/`Ai&de`, `&Save`/`&Enregistrer`), English
/// active. The translations are this thread's until the value is dropped.
struct Bilingual {
    t: WidgetTree,
    bar: WidgetId,
    mgr: std::rc::Rc<teksilo_i18n::I18nManager>,
    /// The application menu's holder, for an application bar.
    holder: Option<crate::menu::ApplicationMenu>,
    /// How many times a window bar's Save row ran.
    saved: std::rc::Rc<std::cell::Cell<u32>>,
}

impl Drop for Bilingual {
    fn drop(&mut self) {
        teksilo_i18n::thread_local::clear();
    }
}

impl Bilingual {
    fn new(application: bool, collapsed: bool) -> Self {
        use std::any::{Any, TypeId};
        use teksilo_i18n::{I18nConfig, I18nManager, thread_local};
        thread_local::clear();
        let cfg = I18nConfig::test_only(
            "en-US",
            &[("file", "&File"), ("help", "&Help"), ("save", "&Save")],
        )
        .with_locale(
            "fr-FR",
            &[
                ("file", "&Fichier"),
                ("help", "Ai&de"),
                ("save", "&Enregistrer"),
            ],
        );
        let mgr = I18nManager::from_config(&cfg);
        thread_local::install(mgr.clone());
        let title = |key: &'static str| {
            teksilo_i18n::localized(move || teksilo_i18n::resolve_message(key, &[]))
        };
        let saved = std::rc::Rc::new(std::cell::Cell::new(0_u32));
        let save = crate::menu::MenuEntry::new(title("save")).on_activate({
            let saved = saved.clone();
            move |_| saved.set(saved.get() + 1)
        });
        let model = crate::menu::MenuModel::new()
            .menu(title("file"), |m| m.item(save))
            .menu(title("help"), |m| m);
        let mut t = collapsible_tree();
        let (mut bar, holder) = if application {
            let holder = crate::menu::ApplicationMenu::new();
            holder.set(model);
            let mut app_state: HashMap<TypeId, Box<dyn Any>> = HashMap::new();
            app_state.insert(
                TypeId::of::<crate::menu::ApplicationMenu>(),
                Box::new(holder.clone()),
            );
            t.set_app_context(Rc::new(
                teksilo_core::event_source::TreeAppContext::empty().with_app_state(app_state),
            ));
            (MenuBar::application(), Some(holder))
        } else {
            (MenuBar::from_model(model), None)
        };
        if collapsed {
            bar = bar.collapse_policy(CollapsePolicy::Always);
        }
        let bar = t.add(bar);
        let mut b = Bilingual {
            t,
            bar,
            mgr,
            holder,
            saved,
        };
        settle(&mut b.t);
        b
    }

    fn switch_to_french(&mut self) {
        self.mgr.set_locale("fr-FR".parse().unwrap());
        self.t.set_locale("fr-FR".to_string());
        settle(&mut self.t);
    }

    /// The triggers, in order, shown or not.
    fn triggers(&self) -> Vec<WidgetId> {
        collect_descendants_with_role(&self.t, self.bar, Role::MenuItem)
    }

    /// The triggers' accessible names.
    fn names(&self) -> Vec<String> {
        self.triggers()
            .into_iter()
            .map(|id| {
                self.t
                    .accessibility_node(id)
                    .name()
                    .unwrap_or_default()
                    .to_string()
            })
            .collect()
    }

    /// The access keys the walker publishes for the shown triggers.
    fn access_keys(&self) -> Vec<String> {
        let snapshot = self.t.accessibility_tree_snapshot();
        self.triggers()
            .into_iter()
            .filter_map(|id| {
                let node_id = teksilo_core::accessibility::widget_id_to_node_id(id);
                snapshot
                    .nodes
                    .iter()
                    .find(|(n, _)| *n == node_id)
                    .and_then(|(_, node)| node.access_key().map(str::to_string))
            })
            .collect()
    }

    /// The trigger the window's Alt+`letter` opens, if any.
    fn opened_by(&self, letter: char) -> Option<WidgetId> {
        let action = self
            .t
            .window_state()
            .and_then(|w| w.menubar_dispatcher())
            .and_then(|d| {
                d.try_handle(&MenubarKeyEvent {
                    key: Key::Character(letter),
                    modifiers: Modifiers::ALT,
                })
            });
        match action {
            Some(MenubarAction::OpenMenu { trigger_id, .. }) => Some(trigger_id),
            _ => None,
        }
    }

    /// Open the menu titled `title` with a click, revealing a collapsed bar
    /// first.
    fn open(&mut self, title: &str) {
        if self.t.find_by_label(title).is_none() {
            let hamburger = self.t.find_by_label("Menu").expect("the hamburger");
            self.t.click(hamburger);
            settle(&mut self.t);
        }
        let trigger = self.t.find_by_label(title).expect("the trigger");
        self.t.click(trigger);
        settle(&mut self.t);
    }

    /// How many times Save ran: in the window for a window bar, queued for
    /// the application tree for an application bar.
    fn saves(&self) -> usize {
        match &self.holder {
            Some(holder) => holder.take_pending().len(),
            None => self.saved.get() as usize,
        }
    }

    /// Everything the switch to French must have changed: the titles'
    /// names, their mnemonics in the window's dispatcher, the rows of a menu
    /// opened after it, and those rows' own mnemonics.
    fn check_french(&mut self) {
        assert_eq!(self.names(), ["Fichier", "Aide"], "the triggers' names");
        if cfg!(not(target_os = "macos")) {
            let triggers = self.triggers();
            assert_eq!(self.opened_by('d'), Some(triggers[1]), "Alt+D opens Aide");
            assert_eq!(self.opened_by('h'), None, "Alt+H opens nothing");
        }
        self.open("Fichier");
        assert!(
            focus_is_in_menu_holding(&self.t, "Enregistrer"),
            "Fichier opens on its French row"
        );
        assert!(self.t.find_by_label("Save").is_none(), "no English row");
        self.t.press_key(Key::Character('e'), Modifiers::NONE);
        settle(&mut self.t);
        assert_eq!(self.saves(), 1, "E chooses Enregistrer");
    }
}

/// A `from_model` bar shows its titles, mnemonics and rows in the language
/// switched to, including a menu opened before the switch. It kept the
/// language it was built in until something rebuilt it.
#[test]
fn a_model_bar_follows_the_locale() {
    let mut b = Bilingual::new(false, false);
    assert_eq!(b.names(), ["File", "Help"], "precondition");
    assert_eq!(b.access_keys(), ["F", "H"], "precondition");
    let english_width = b.t.bounds(b.triggers()[0]).width;
    b.open("File");
    b.t.press_key(Key::Escape, Modifiers::NONE);
    settle(&mut b.t);
    b.switch_to_french();
    assert_eq!(b.access_keys(), ["F", "D"], "the access keys");
    assert!(
        b.t.bounds(b.triggers()[0]).width > english_width,
        "the title is drawn from the longer French label"
    );
    b.check_french();
}

/// The application menu's bar follows the locale the same way.
#[test]
fn an_application_bar_follows_the_locale() {
    let mut b = Bilingual::new(true, false);
    assert_eq!(b.names(), ["File", "Help"], "precondition");
    b.switch_to_french();
    assert_eq!(b.access_keys(), ["F", "D"], "the access keys");
    b.check_french();
}

/// Collapsed to its hamburger, a bar follows the locale too, from a window
/// model or the application menu.
#[test]
fn a_collapsed_bar_follows_the_locale() {
    for application in [false, true] {
        let mut b = Bilingual::new(application, true);
        assert_eq!(b.names(), ["File", "Help"], "precondition");
        b.switch_to_french();
        b.check_french();
    }
}

/// A menu open when the locale changes is closed, with no overlay left
/// behind; a title holding the focus hands it to its new self; the window
/// keeps its dispatcher, so F10 and Alt+letter still reach the bar.
#[test]
fn a_locale_switch_closes_an_open_menu_and_keeps_the_bar_working() {
    let mut b = Bilingual::new(false, false);
    b.open("File");
    assert!(
        !b.t.active_overlays().is_empty(),
        "precondition: File is open"
    );
    b.switch_to_french();
    assert!(b.t.active_overlays().is_empty(), "the open menu was closed");
    assert!(b.t.window_state().unwrap().menubar_dispatcher().is_some());

    let mut b = Bilingual::new(false, false);
    let file = b.triggers()[0];
    b.t.focus(file);
    settle(&mut b.t);
    b.switch_to_french();
    assert_eq!(b.t.focused(), Some(b.triggers()[0]), "focus is on Fichier");
    assert_eq!(b.t.find_by_label("Fichier"), Some(b.triggers()[0]));
    b.check_french();
}
