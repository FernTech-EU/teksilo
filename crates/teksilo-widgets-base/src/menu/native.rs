// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! Bridge from a [`MenuModel`] to the platform native menu (`teksilo-platform`'s
//! [`NativeMenuHandle`]).
//!
//! Resolves a model into a plain [`NativeMenuSnapshot`] (titles localized +
//! mnemonic-stripped, shortcuts resolved to key equivalents), installs it,
//! and wires reactive `Signal`s so a toggled check, a disabled item or a
//! hidden one updates the native item in place. Two kinds of menu are
//! installed: the [application menu](super::ApplicationMenuExt), from the
//! application tree, shown whenever the key window has no menu of its own;
//! and a window's own menu, from a `MenuBar::from_model` bar, shown while
//! that window is key.

use std::collections::HashMap;

use teksilo_core::MenuItemId;
use teksilo_core::ObserverHandle;
use teksilo_core::build_context::BuildContext;
use teksilo_core::event::{Key, Modifiers};
use teksilo_core::shortcut::KeyStroke;
use teksilo_core::signal::{Prop, Signal};
use teksilo_data::CheckState;
use teksilo_i18n::LocalizedString;
use teksilo_platform::native_menu::{
    MenuItemDelta, NativeCheck, NativeKeyEquivalent, NativeMenuActivation, NativeMenuHandle,
    NativeMenuNode, NativeMenuSnapshot, StandardMenuRole, StandardRoutedItem,
};

use crate::menu_item::parse_mnemonic;

use super::model::{MenuItemState, MenuModel, MenuNode, StandardMenu};

/// How a `MenuBar` built from a [`MenuModel`]
/// behaves on macOS, where the convention is a global menu bar at the top of the
/// screen rather than an in-window strip.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum NativeMenuMode {
    /// Don't touch the native menu bar; render the in-window bar only. The
    /// default — opt in with `MenuBar::native_on_macos`.
    #[default]
    Off,
    /// Mirror the model into the OS menu bar AND suppress the in-window bar on
    /// macOS (the native-looking choice). On other platforms the in-window bar
    /// still renders (the native backend is a no-op there).
    Suppress,
    /// Mirror into the OS menu bar AND keep the in-window bar visible too.
    Coexist,
}

impl NativeMenuMode {
    /// Whether the in-window bar should be suppressed for the current target.
    // Used by teksilo-widgets.
    #[doc(hidden)]
    pub fn suppresses_in_window(self) -> bool {
        cfg!(target_os = "macos") && matches!(self, NativeMenuMode::Suppress)
    }

    /// Whether the native menu should be installed at all.
    // Used by teksilo-widgets.
    #[doc(hidden)]
    pub fn installs_native(self) -> bool {
        !matches!(self, NativeMenuMode::Off)
    }
}

/// RAII binding that keeps the model's reactive observers alive for as long as
/// the [`MenuBar`](crate::menu_bar::MenuBar) is mounted. Dropping it stops the
/// per-item updates (the native menu itself is torn down when the window closes
/// or its menu is replaced).
// Used by teksilo-widgets.
#[doc(hidden)]
pub struct NativeMenuBinding {
    _observers: Vec<ObserverHandle>,
}

/// Resolve `model` into a native menu, install it as the current window's
/// own menu, and wire reactive updates. Returns `None` (no-op) when there is
/// no [`NativeMenuHandle`] in app-state, or no window / poster: e.g. in
/// headless tests, or when the app did not call `install_native_menu()`.
///
/// macOS needs a leading App menu in every bar. A model that declares none
/// gets the application menu's App menu, or a default one when the
/// application declared none either. A model that declares no Window or Help
/// menu gets the application menu's, when it has one: a Mac app keeps them in
/// every window's bar, and a window minimised while another window with a
/// menu of its own was key came back only from the Dock. Only those standard
/// menus are borrowed; the application's own rows under the same title are
/// not, their actions running in the application tree. The widget installing
/// it (the bar) is rebuilt, and so installs again, whenever the application
/// menu is declared again or changes in place, so the borrowed menus follow it,
/// and on a locale change (or a reload of the translations), so the menus'
/// titles and the App menu's labels, which have no item to update in place,
/// follow it too.
// Used by teksilo-widgets.
#[doc(hidden)]
pub fn install(model: &MenuModel, ctx: &mut BuildContext) -> Option<NativeMenuBinding> {
    let handle = ctx.app_state::<NativeMenuHandle>()?.clone();
    let window_id = ctx.window()?.id();
    let poster = ctx.poster()?.clone();
    let holder = ctx.app_state::<super::application::ApplicationMenu>();
    let rebuild = |signal: &teksilo_core::signal::Signal<u64>| {
        signal.bind_to(
            ctx.self_id(),
            ctx.binding_registry(),
            teksilo_core::BindingLevel::Rebuild,
        )
    };
    if let Some(translations) = teksilo_i18n::current_version_signal() {
        rebuild(&translations);
    }
    if let Some(holder) = holder {
        rebuild(&holder.generation());
        if let Some(application) = holder.model() {
            rebuild(&application.version());
        }
    }
    let application = holder.and_then(|holder| holder.model());
    let application_app_menu = application
        .as_ref()
        .and_then(|model| standard_menu_of(model, StandardMenuRole::App));
    // The shortcuts the rows name, looked up in the window's registry, which
    // can come to hold one after this runs: the application menu's copies
    // reach a window an action of the application tree opens only once the
    // tree is back. Each one asked is followed, so the bar installs again
    // when it changes.
    let asked = std::cell::RefCell::new(Vec::new());
    let resolved = resolve_model(
        Some(model),
        || application_app_menu.unwrap_or_else(StandardMenu::app),
        &|role| {
            application
                .as_ref()
                .and_then(|model| standard_menu_of(model, role))
        },
        &|id| {
            asked.borrow_mut().push(id);
            ctx.effective_shortcut(id).and_then(|eff| eff.primary)
        },
    );
    for id in asked.into_inner() {
        let chord = ctx.effective_shortcut_signal(id);
        chord.bind_to(
            ctx.self_id(),
            ctx.binding_registry(),
            teksilo_core::BindingLevel::Rebuild,
        );
    }
    handle.set_window_menu(window_id, resolved.snapshot, resolved.activations, poster);
    Some(NativeMenuBinding {
        _observers: wire_observers(resolved.reactive, &handle),
    })
}

/// Resolve the application menu (`None`: the application declared none)
/// into the native application menu, install it, and wire reactive updates.
/// `shortcut` looks a shortcut id up in the application tree's registry.
///
/// A model with no App menu gets a default one, whose Quit asks the
/// application to quit.
pub(crate) fn install_application(
    model: Option<&MenuModel>,
    handle: &NativeMenuHandle,
    poster: std::sync::Arc<dyn teksilo_core::AppEventPoster>,
    shortcut: &dyn Fn(&str) -> Option<KeyStroke>,
) -> NativeMenuBinding {
    let resolved = resolve_model(model, StandardMenu::app, &|_| None, &|id| shortcut(id));
    handle.set_app_menu(
        resolved.snapshot,
        resolved.activations,
        poster,
        model.is_some(),
    );
    NativeMenuBinding {
        _observers: wire_observers(resolved.reactive, handle),
    }
}

/// A model resolved for the platform: the snapshot, what each item does, and
/// the items whose state follows a signal.
struct Resolved {
    snapshot: NativeMenuSnapshot,
    activations: HashMap<MenuItemId, NativeMenuActivation>,
    reactive: Vec<ReactiveItem>,
}

/// Resolve `model` (none: an empty one) into a snapshot with a leading App
/// menu, `app_menu()` when the model declares none, and the Window and Help
/// menus `borrow` gives for those it does not declare.
fn resolve_model(
    model: Option<&MenuModel>,
    app_menu: impl FnOnce() -> StandardMenu,
    borrow: &dyn Fn(StandardMenuRole) -> Option<StandardMenu>,
    shortcut: &dyn Fn(&'static str) -> Option<KeyStroke>,
) -> Resolved {
    let mut activations = HashMap::new();
    let mut reactive = Vec::new();
    let mut roots: Vec<NativeMenuNode> = match model {
        Some(model) => model
            .nodes()
            .iter()
            .filter_map(|n| resolve_node(n, shortcut, &mut activations, &mut reactive))
            .collect(),
        None => Vec::new(),
    };
    let has = |roots: &[NativeMenuNode], wanted: StandardMenuRole| {
        roots
            .iter()
            .any(|n| matches!(n, NativeMenuNode::Standard { role, .. } if *role == wanted))
    };
    // macOS requires a leading application menu. Resolving the injected one
    // here keeps every user-visible string in the i18n layer.
    if !has(&roots, StandardMenuRole::App) {
        roots.insert(0, resolve_standard(&app_menu(), &mut activations, shortcut));
    }
    // Window before Help, which the bar ends with.
    for role in [StandardMenuRole::Window, StandardMenuRole::Help] {
        if has(&roots, role) {
            continue;
        }
        let Some(menu) = borrow(role) else {
            continue;
        };
        let node = resolve_standard(&menu, &mut activations, shortcut);
        let at = if role == StandardMenuRole::Window {
            roots
                .iter()
                .position(|n| {
                    matches!(
                        n,
                        NativeMenuNode::Standard {
                            role: StandardMenuRole::Help,
                            ..
                        }
                    )
                })
                .unwrap_or(roots.len())
        } else {
            roots.len()
        };
        roots.insert(at, node);
    }
    Resolved {
        snapshot: NativeMenuSnapshot { roots },
        activations,
        reactive,
    }
}

/// The first standard menu of `role` `model` declares, if any.
fn standard_menu_of(model: &MenuModel, role: StandardMenuRole) -> Option<StandardMenu> {
    model.nodes().iter().find_map(|node| match node {
        MenuNode::Standard(menu) if menu.role() == role => Some(menu.clone()),
        _ => None,
    })
}

/// Wire reactive per-item updates (title / enabled / visible / check /
/// radio) into `handle`.
fn wire_observers(reactive: Vec<ReactiveItem>, handle: &NativeMenuHandle) -> Vec<ObserverHandle> {
    let mut observers = Vec::new();
    for item in reactive {
        // The title first, and by the same delta mechanism as the rest: a menu
        // whose Undo row names its target has to say the same thing in the
        // global bar as in the window, and re-installing the whole native menu
        // to change one string would be both heavy and visibly flickery.
        {
            let sig = item.title.to_signal();
            let h = handle.clone();
            let id = item.id;
            push_observer(&mut observers, &sig, move |v| {
                h.update_item(
                    id,
                    MenuItemDelta {
                        title: Some(strip_title(v)),
                        ..Default::default()
                    },
                );
            });
        }
        if let Prop::Bound(sig) = item.enabled {
            let h = handle.clone();
            let id = item.id;
            push_observer(&mut observers, &sig, move |v| {
                h.update_item(
                    id,
                    MenuItemDelta {
                        enabled: Some(*v),
                        ..Default::default()
                    },
                );
            });
        }
        if let Prop::Bound(sig) = item.visible {
            let h = handle.clone();
            let id = item.id;
            push_observer(&mut observers, &sig, move |v| {
                h.update_item(
                    id,
                    MenuItemDelta {
                        visible: Some(*v),
                        ..Default::default()
                    },
                );
            });
        }
        match item.state {
            MenuItemState::Plain => {}
            // Two-way and reflect-only both mirror the signal into the native
            // checkmark; they differ only in what choosing the item writes
            // (`MenuEntry::native_activation`).
            MenuItemState::Check(sig) | MenuItemState::ReflectCheck(sig) => {
                let h = handle.clone();
                let id = item.id;
                push_observer(&mut observers, &sig, move |v| {
                    h.update_item(
                        id,
                        check_delta(if *v {
                            NativeCheck::On
                        } else {
                            NativeCheck::Off
                        }),
                    );
                });
            }
            MenuItemState::TriCheck(sig) => {
                let h = handle.clone();
                let id = item.id;
                push_observer(&mut observers, &sig, move |v| {
                    h.update_item(id, check_delta(tri_to_native(*v)));
                });
            }
            // Two-way and reflect-only likewise differ only in what choosing
            // the item writes (`MenuEntry::native_activation`).
            MenuItemState::Radio { value, selected }
            | MenuItemState::ReflectRadio { value, selected } => {
                let h = handle.clone();
                let id = item.id;
                push_observer(&mut observers, &selected, move |sel| {
                    let check = if *sel == value {
                        NativeCheck::On
                    } else {
                        NativeCheck::Off
                    };
                    h.update_item(id, check_delta(check));
                });
            }
        }
    }
    observers
}

/// Attach one live-update observer, or leave the row at the value already
/// baked into the native snapshot.
///
/// Fallible on purpose. This bridge runs inside `applicationDidFinishLaunching`
/// on macOS, an Objective-C frame a Rust panic cannot unwind through: a panic
/// here does not surface as an error, it aborts the process before the first
/// window is drawn. `Signal::try_observe` covers every signal with fixed
/// mutable roots — a plain one, and anything derived from them with `map` /
/// `zip` / `and` / `not`, which is what a caller building
/// `enabled(unsaved.and(&backup_mode.not()))` gets. The remaining shape is
/// `flat_map`, whose roots are re-chosen as it is read; for that the row keeps
/// the state it was resolved with and simply does not follow later changes,
/// in the global bar only. The in-window menu binds it directly and stays live
/// either way.
fn push_observer<T: 'static>(
    observers: &mut Vec<ObserverHandle>,
    signal: &Signal<T>,
    f: impl Fn(&T) + 'static,
) {
    if let Ok(handle) = signal.try_observe(f) {
        observers.push(handle);
    }
}

/// One item's reactive sources, gathered during resolution.
struct ReactiveItem {
    id: MenuItemId,
    enabled: Prop<bool>,
    visible: Prop<bool>,
    state: MenuItemState,
    /// The entry's label, kept so a title that depends on application state —
    /// "Undo renaming «Chapter 3»" — reaches the native bar too. Almost every
    /// title only ever changes with the locale, and a locale change rebuilds
    /// the whole menu, so for those this observation simply never fires.
    title: LocalizedString,
}

fn resolve_node(
    node: &MenuNode,
    shortcut: &dyn Fn(&'static str) -> Option<KeyStroke>,
    activations: &mut HashMap<MenuItemId, NativeMenuActivation>,
    reactive: &mut Vec<ReactiveItem>,
) -> Option<NativeMenuNode> {
    match node {
        MenuNode::Separator => Some(NativeMenuNode::Separator),
        MenuNode::Standard(sm) => Some(resolve_standard(sm, activations, shortcut)),
        MenuNode::Submenu {
            title, children, ..
        } => Some(NativeMenuNode::Submenu {
            title: strip_title(&title.resolve_now()),
            children: children
                .iter()
                .filter_map(|n| resolve_node(n, shortcut, activations, reactive))
                .collect(),
        }),
        // A hidden item is installed hidden rather than left out, so its
        // `visible` signal can show it again in place.
        MenuNode::Item(entry) => {
            let check = match &entry.state {
                MenuItemState::Plain => NativeCheck::None,
                MenuItemState::Check(s) | MenuItemState::ReflectCheck(s) => {
                    if s.get() {
                        NativeCheck::On
                    } else {
                        NativeCheck::Off
                    }
                }
                MenuItemState::TriCheck(s) => tri_to_native(s.get()),
                MenuItemState::Radio { value, selected }
                | MenuItemState::ReflectRadio { value, selected } => {
                    if selected.get() == *value {
                        NativeCheck::On
                    } else {
                        NativeCheck::Off
                    }
                }
            };
            let key_equiv = entry.shortcut_id.and_then(shortcut).map(native_key_equiv);

            activations.insert(entry.id, entry.native_activation());
            reactive.push(ReactiveItem {
                id: entry.id,
                enabled: entry.enabled.clone(),
                visible: entry.visible.clone(),
                state: entry.state.clone(),
                title: entry.title.clone(),
            });

            Some(NativeMenuNode::Item {
                id: entry.id,
                title: strip_title(&entry.title.resolve_now()),
                key_equiv,
                enabled: entry.enabled.get(),
                visible: entry.visible.get(),
                check,
            })
        }
    }
}

/// The conventional chord for a routed standard row when the app named no
/// shortcut of its own — ⌘Q for Quit, ⌘, for Settings, which is what a Mac user
/// reaches for whatever the app calls the command.
///
/// A fallback, never an override: an app that registers a quit shortcut should
/// name it (see [`StandardMenu::quit_shortcut`]) so the row follows a rebind.
fn conventional_chord(key: &str) -> NativeKeyEquivalent {
    NativeKeyEquivalent {
        key: key.to_string(),
        command: true,
        shift: false,
        alt: false,
        control: false,
    }
}

/// Resolve one platform-standard menu into its boundary node.
///
/// Split out of [`resolve_node`] because it needs no [`BuildContext`], only a
/// way to look a shortcut up: a standard menu carries labels and, optionally,
/// routed Quit / Settings rows, and the platform fills in the rest. That makes
/// it the one part of the native bridge a test can exercise on any OS —
/// everything around it is behind the macOS gate in `MenuBar::build`, so a
/// routing bug would otherwise only be observable on the platform it breaks.
///
/// `shortcut` is the registry lookup, threaded rather than reached for so a test
/// can hand over a stub: the chords these rows advertise are otherwise the one
/// thing about them nothing off macOS can check.
fn resolve_standard(
    sm: &StandardMenu,
    activations: &mut HashMap<MenuItemId, NativeMenuActivation>,
    shortcut: &dyn Fn(&'static str) -> Option<KeyStroke>,
) -> NativeMenuNode {
    // The registry's answer, resolved through the primary-accelerator
    // convention exactly as `MenuEntry`'s chord is, so this row cannot
    // advertise one chord while the dispatcher fires another. An id that
    // resolves to nothing (unregistered, or unbound by the user) leaves the
    // row with no key equivalent rather than resurrecting the convention: the
    // app said where the chord comes from, and it currently says none.
    let chord = |shortcut_id: Option<&'static str>, fallback: &str| match shortcut_id {
        Some(sid) => shortcut(sid).map(native_key_equiv),
        None => Some(conventional_chord(fallback)),
    };

    // A routed row is an ordinary activation under an id the model minted
    // once, so it survives every rebuild, unlike the rest of a standard menu,
    // which the platform fills in from labels alone. The App menu's Quit is
    // always routed: to its intent, and to a quit of the application when
    // nothing takes that intent or there is none.
    let quit_item = (sm.role() == StandardMenuRole::App).then(|| {
        activations.insert(
            sm.quit_id(),
            NativeMenuActivation {
                intent: sm.quit_intent_name(),
                action: None,
                quits: true,
            },
        );
        StandardRoutedItem {
            id: sm.quit_id(),
            key_equiv: chord(sm.quit_shortcut_id(), "q"),
        }
    });
    // Settings is routed only when the app routes it: the platform has no
    // selector of its own to fall back on.
    let settings_item = sm.settings_route().map(|(intent, id)| {
        activations.insert(
            id,
            NativeMenuActivation {
                intent: Some(intent),
                action: None,
                quits: false,
            },
        );
        StandardRoutedItem {
            id,
            key_equiv: chord(sm.settings_shortcut_id(), ","),
        }
    });

    NativeMenuNode::Standard {
        role: sm.role(),
        labels: sm.resolve_labels(),
        quit_item,
        settings_item,
    }
}

fn check_delta(check: NativeCheck) -> MenuItemDelta {
    MenuItemDelta {
        check: Some(check),
        ..Default::default()
    }
}

fn tri_to_native(state: CheckState) -> NativeCheck {
    match state {
        CheckState::Checked => NativeCheck::On,
        CheckState::Unchecked => NativeCheck::Off,
        CheckState::Indeterminate => NativeCheck::Mixed,
    }
}

pub(crate) fn strip_title(raw: &str) -> String {
    parse_mnemonic(raw).stripped
}

/// Map a Teksilo [`KeyStroke`] to a platform key equivalent.
///
/// The chord arrives already resolved by the registry, which has applied the
/// primary-accelerator convention (Qt's `Qt::CTRL` → ⌘) to the declared
/// default: an app that writes `KeyStroke::ctrl(Key::S)` gets ⌘S here.
///
/// So the Command flag takes the accelerator, and any **leftover** literal
/// `Ctrl` goes to Control rather than being folded into Command — otherwise a
/// deliberately literal ⌃ chord (a user's own rebind, or a `literal_modifiers`
/// Ctrl+Tab) would be advertised on the wrong key. `Super` maps to Command
/// unconditionally: [`NativeKeyEquivalent`] has no Super flag, and on the one
/// backend that consumes this today ⌘ *is* Super.
fn native_key_equiv(ks: KeyStroke) -> NativeKeyEquivalent {
    NativeKeyEquivalent {
        key: key_to_equiv(ks.key),
        command: ks.modifiers.command() || ks.modifiers.super_key(),
        shift: ks.modifiers.shift(),
        alt: ks.modifiers.alt(),
        control: ks.modifiers.without(Modifiers::COMMAND).ctrl(),
    }
}

fn key_to_equiv(key: Key) -> String {
    let special = match key {
        Key::Enter => "\r",
        Key::Tab => "\t",
        Key::Space => " ",
        Key::Escape => "\u{1b}",
        Key::Backspace => "\u{8}",
        Key::Delete => "\u{7f}",
        Key::ArrowUp => "\u{F700}",
        Key::ArrowDown => "\u{F701}",
        Key::ArrowLeft => "\u{F702}",
        Key::ArrowRight => "\u{F703}",
        Key::Home => "\u{F729}",
        Key::End => "\u{F72B}",
        Key::PageUp => "\u{F72C}",
        Key::PageDown => "\u{F72D}",
        Key::F1 => "\u{F704}",
        Key::F2 => "\u{F705}",
        Key::F3 => "\u{F706}",
        Key::F4 => "\u{F707}",
        Key::F5 => "\u{F708}",
        Key::F6 => "\u{F709}",
        Key::F7 => "\u{F70A}",
        Key::F8 => "\u{F70B}",
        Key::F9 => "\u{F70C}",
        Key::F10 => "\u{F70D}",
        Key::F11 => "\u{F70E}",
        Key::F12 => "\u{F70F}",
        // Letters / digits / arbitrary chars: lowercase single character.
        other => return other.to_char().map(|c| c.to_string()).unwrap_or_default(),
    };
    special.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use teksilo_i18n::LocalizedString;

    fn labels_of(node: &NativeMenuNode) -> &teksilo_platform::native_menu::StandardLabels {
        match node {
            NativeMenuNode::Standard { labels, .. } => labels,
            _ => panic!("expected a standard menu node"),
        }
    }

    fn quit_of(node: &NativeMenuNode) -> Option<&StandardRoutedItem> {
        match node {
            NativeMenuNode::Standard { quit_item, .. } => quit_item.as_ref(),
            _ => panic!("expected a standard menu node"),
        }
    }

    fn settings_of(node: &NativeMenuNode) -> Option<&StandardRoutedItem> {
        match node {
            NativeMenuNode::Standard { settings_item, .. } => settings_item.as_ref(),
            _ => panic!("expected a standard menu node"),
        }
    }

    fn quit_item_of(node: &NativeMenuNode) -> Option<MenuItemId> {
        quit_of(node).map(|r| r.id)
    }

    fn settings_item_of(node: &NativeMenuNode) -> Option<MenuItemId> {
        settings_of(node).map(|r| r.id)
    }

    /// An app that registered no shortcuts at all.
    fn no_shortcuts(_: &str) -> Option<KeyStroke> {
        None
    }

    /// A poster that drops what it is given.
    fn null_poster() -> std::sync::Arc<dyn teksilo_core::AppEventPoster> {
        struct NullPoster;
        impl teksilo_core::AppEventPoster for NullPoster {
            fn post_subscription_event(
                &self,
                _: teksilo_core::SubscriptionId,
                _: Box<dyn std::any::Any + Send>,
            ) {
            }
            fn post_external(&self, _: Box<dyn std::any::Any + Send>) {}
        }
        std::sync::Arc::new(NullPoster)
    }

    /// A registry holding exactly one chord, under `id`.
    fn only(id: &'static str, ks: KeyStroke) -> impl Fn(&str) -> Option<KeyStroke> {
        move |asked| (asked == id).then_some(ks)
    }

    /// A chord as the platform would advertise it: `(key, command, shift)`.
    fn chord(item: Option<&StandardRoutedItem>) -> Option<(String, bool, bool)> {
        item?
            .key_equiv
            .as_ref()
            .map(|k| (k.key.clone(), k.command, k.shift))
    }

    /// Installs a model into the native menu from its `build`, as
    /// `MenuBar` does on macOS, and keeps the binding alive. Calling
    /// [`install`] directly is what lets this run on every OS: `MenuBar` only
    /// calls it on macOS.
    struct Installer {
        model: MenuModel,
        binding: std::cell::RefCell<Option<NativeMenuBinding>>,
    }

    impl std::fmt::Debug for Installer {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("Installer")
        }
    }

    impl teksilo_core::widget::Widget for Installer {
        fn build(&mut self, ctx: &mut BuildContext) -> Vec<teksilo_core::widget_id::WidgetId> {
            *self.binding.borrow_mut() = install(&self.model, ctx);
            Vec::new()
        }

        fn layout_response(
            &self,
            proposal: teksilo_canvas::SizeProposal,
            _ctx: &teksilo_core::widget::LayoutContext,
        ) -> teksilo_core::widget::LayoutResponse {
            proposal.resolve(0.0, 0.0).into()
        }
    }

    /// Install `model` for window 1 through a recording backend, and return
    /// the backend and the handle, with the tree that keeps the installation
    /// alive.
    fn install_recorded(
        model: MenuModel,
        holder: Option<super::super::application::ApplicationMenu>,
    ) -> (
        teksilo_platform::native_menu::MemoryNativeMenuBackend,
        NativeMenuHandle,
        teksilo_core::widget_tree::WidgetTree,
    ) {
        use std::any::{Any, TypeId};
        use std::sync::Arc;
        use teksilo_core::AppEventPoster;
        use teksilo_core::window::state::WindowStateInit;
        use teksilo_core::window::{TeksiloWindowId, WindowPlacement, WindowState};

        struct NullPoster;
        impl AppEventPoster for NullPoster {
            fn post_subscription_event(
                &self,
                _: teksilo_core::SubscriptionId,
                _: Box<dyn Any + Send>,
            ) {
            }
            fn post_external(&self, _: Box<dyn Any + Send>) {}
        }

        let backend = teksilo_platform::native_menu::MemoryNativeMenuBackend::new();
        let handle = NativeMenuHandle::new(backend.clone());
        let mut app_state: HashMap<TypeId, Box<dyn Any>> = HashMap::new();
        app_state.insert(TypeId::of::<NativeMenuHandle>(), Box::new(handle.clone()));
        if let Some(holder) = holder {
            app_state.insert(
                TypeId::of::<super::super::application::ApplicationMenu>(),
                Box::new(holder),
            );
        }
        let poster: Arc<dyn AppEventPoster> = Arc::new(NullPoster);
        let mut tree = teksilo_core::widget_tree::WidgetTree::new()
            .with_theme(teksilo_core::presets::intui::light());
        tree.set_window_state(WindowState::new(WindowStateInit {
            id: TeksiloWindowId::new(1),
            string_id: None,
            placement: WindowPlacement::Floating,
            title: String::new(),
            size: (800, 600),
            position: (0, 0),
            focused: true,
            resizable: true,
            always_on_top: false,
        }));
        tree.set_app_context(std::rc::Rc::new(
            teksilo_core::event_source::TreeAppContext::empty()
                .with_app_state(app_state)
                .with_poster(poster),
        ));
        tree.add(Installer {
            model,
            binding: Default::default(),
        });
        tree.layout(teksilo_canvas::SizeProposal::exact(800.0, 600.0));
        (backend, handle, tree)
    }

    /// The App menu among a snapshot's roots.
    fn app_node(snapshot: &NativeMenuSnapshot) -> &NativeMenuNode {
        snapshot
            .roots
            .iter()
            .find(|node| {
                matches!(
                    node,
                    NativeMenuNode::Standard {
                        role: StandardMenuRole::App,
                        ..
                    }
                )
            })
            .expect("an App menu")
    }

    /// A window's bar follows its registry: a shortcut a row names that the
    /// window comes to hold after the bar installed (the application menu's
    /// copy, given to a window an application-tree action opened) reaches
    /// the native row. The App menu's Quit had no ⌘Q until the window was
    /// built again. Leaving out the per-id bindings in `install` leaves it
    /// without.
    #[test]
    fn a_windows_bar_follows_a_shortcut_its_window_comes_to_hold() {
        use crate::menu::StandardMenu;
        use teksilo_core::event::Key;
        use teksilo_core::shortcut::Shortcut;

        let model = MenuModel::new().standard_menu(
            StandardMenu::app()
                .quit_intent("app.quit")
                .quit_shortcut("app.quit"),
        );
        let (backend, _handle, mut tree) = install_recorded(model, None);
        let quit = |backend: &teksilo_platform::native_menu::MemoryNativeMenuBackend| {
            let snapshot = backend
                .menu_for(teksilo_core::window::TeksiloWindowId::new(1))
                .expect("installed");
            chord(quit_of(app_node(&snapshot)))
        };
        assert_eq!(quit(&backend), None, "no shortcut held yet");
        tree.shortcut_registry_mut().register(
            Shortcut::new("app.quit")
                .primary(KeyStroke::ctrl(Key::Q))
                .build(),
        );
        tree.layout(teksilo_canvas::SizeProposal::exact(800.0, 600.0));
        assert_eq!(
            quit(&backend),
            Some(("q".to_string(), true, false)),
            "the row shows the chord the window now holds"
        );
    }

    /// A window's own menu is the window's alone: it never sets the
    /// application menu. It did, so the application menu with no window
    /// open was the App menu of whichever window installed last.
    #[test]
    fn a_windows_menu_never_sets_the_application_menu() {
        use crate::menu::{MenuEntry, StandardMenu};
        use teksilo_i18n::lit;

        let model = MenuModel::new()
            .standard_menu(StandardMenu::app().quit_intent("app.quit"))
            .menu(lit!("File"), |m| {
                m.item(MenuEntry::new(lit!("New")).intent("app.new"))
            });
        let (backend, _handle, _tree) = install_recorded(model, None);
        assert!(
            backend
                .menu_for(teksilo_core::window::TeksiloWindowId::new(1))
                .is_some()
        );
        assert!(backend.app_menu().is_none());
    }

    /// A window's menu that declares no App menu borrows the application
    /// menu's, so its Quit is the application's.
    #[test]
    fn a_windows_menu_without_an_app_menu_shows_the_applications() {
        use crate::menu::{MenuEntry, StandardMenu};
        use teksilo_i18n::lit;

        let declared = StandardMenu::app().quit_intent("app.quit");
        let quit = declared.quit_id();
        let holder = super::super::application::ApplicationMenu::new();
        holder.set(MenuModel::new().standard_menu(declared));
        let model = MenuModel::new().menu(lit!("File"), |m| {
            m.item(MenuEntry::new(lit!("New")).intent("app.new"))
        });
        let (backend, handle, _tree) = install_recorded(model, Some(holder));
        let window = teksilo_core::window::TeksiloWindowId::new(1);
        let snapshot = backend.menu_for(window).expect("installed");
        assert_eq!(quit_item_of(app_node(&snapshot)), Some(quit));
        let activation = handle.activation(window, quit).expect("routed");
        assert_eq!(activation.intent, Some("app.quit"));
        assert!(activation.quits);
    }

    /// A window's menu that declares no Window or Help menu shows the
    /// application menu's, Window before Help, at the end of its bar; one it
    /// declares itself is kept, and the application's own rows under the same
    /// title are not borrowed. The `native-menu` example's Inspector window
    /// had no Window menu, so a window minimised while it was key came back
    /// only from the Dock.
    #[test]
    fn a_windows_menu_keeps_the_applications_window_and_help_menus() {
        use crate::menu::{MenuEntry, StandardMenu};
        use teksilo_i18n::lit;

        let titles = |snapshot: &NativeMenuSnapshot| -> Vec<String> {
            snapshot
                .roots
                .iter()
                .map(|node| match node {
                    NativeMenuNode::Submenu { title, .. } => title.clone(),
                    NativeMenuNode::Standard { role, labels, .. } => match role {
                        StandardMenuRole::App => "App".to_string(),
                        _ => labels.title.clone(),
                    },
                    other => panic!("a menu, got {other:?}"),
                })
                .collect()
        };
        let application = || {
            MenuModel::new()
                .standard_menu(StandardMenu::app())
                .menu(lit!("&Window"), |m| {
                    m.item(MenuEntry::new(lit!("Inspector")).intent("app.inspector"))
                })
                .standard_menu(StandardMenu::help())
                .standard_menu(StandardMenu::window())
        };
        let window = teksilo_core::window::TeksiloWindowId::new(1);

        let holder = super::super::application::ApplicationMenu::new();
        holder.set(application());
        let model = MenuModel::new().menu(lit!("Inspector"), |m| {
            m.item(MenuEntry::new(lit!("Refresh")).intent("inspector.refresh"))
        });
        let (backend, _handle, _tree) = install_recorded(model, Some(holder));
        assert_eq!(
            titles(&backend.menu_for(window).expect("installed")),
            ["App", "Inspector", "Window", "Help"]
        );

        // A Help menu of its own: the borrowed Window menu goes before it.
        let holder = super::super::application::ApplicationMenu::new();
        holder.set(application());
        let model = MenuModel::new()
            .menu(lit!("Inspector"), |m| {
                m.item(MenuEntry::new(lit!("Refresh")).intent("inspector.refresh"))
            })
            .standard_menu(StandardMenu::help().title(lit!("Inspector Help")));
        let (backend, _handle, _tree) = install_recorded(model, Some(holder));
        assert_eq!(
            titles(&backend.menu_for(window).expect("installed")),
            ["App", "Inspector", "Window", "Inspector Help"]
        );

        // No application menu: nothing to borrow.
        let model = MenuModel::new().menu(lit!("Inspector"), |m| {
            m.item(MenuEntry::new(lit!("Refresh")).intent("inspector.refresh"))
        });
        let (backend, _handle, _tree) = install_recorded(model, None);
        assert_eq!(
            titles(&backend.menu_for(window).expect("installed")),
            ["App", "Inspector"]
        );
    }

    /// A window's menu that borrows the application menu's App menu follows
    /// the application menu: declared again, or changed in place, the
    /// window's native menu is installed again with the new App menu. It
    /// kept the App menu it was first installed with.
    #[test]
    fn a_windows_menu_follows_the_application_menu_it_borrows_from() {
        use crate::menu::{MenuEntry, StandardMenu};
        use teksilo_i18n::lit;

        let holder = super::super::application::ApplicationMenu::new();
        holder.set(MenuModel::new().standard_menu(StandardMenu::app().quit_intent("app.quit")));
        let model = MenuModel::new().menu(lit!("File"), |m| {
            m.item(MenuEntry::new(lit!("New")).intent("app.new"))
        });
        let (backend, handle, mut tree) = install_recorded(model, Some(holder.clone()));
        let window = teksilo_core::window::TeksiloWindowId::new(1);
        let quit_intent = |backend: &teksilo_platform::native_menu::MemoryNativeMenuBackend| {
            let snapshot = backend.menu_for(window).expect("installed");
            let quit = quit_item_of(app_node(&snapshot)).expect("a Quit row");
            handle.activation(window, quit).and_then(|a| a.intent)
        };
        assert_eq!(quit_intent(&backend), Some("app.quit"));

        // Declared again.
        let again = MenuModel::new().standard_menu(StandardMenu::app().quit_intent("app.leave"));
        holder.set(again.clone());
        tree.layout(teksilo_canvas::SizeProposal::exact(800.0, 600.0));
        assert_eq!(quit_intent(&backend), Some("app.leave"));

        // Changed in place.
        again.modify(|nodes| {
            nodes.clear();
            nodes.push(MenuNode::Standard(
                StandardMenu::app().quit_intent("app.exit"),
            ));
        });
        tree.layout(teksilo_canvas::SizeProposal::exact(800.0, 600.0));
        assert_eq!(quit_intent(&backend), Some("app.exit"));
    }

    /// The application menu is installed whole, every row's activation
    /// recorded, from the application tree's declaration.
    #[test]
    fn the_application_menu_is_installed_whole() {
        use crate::menu::{MenuEntry, StandardMenu};
        use teksilo_i18n::lit;

        let new = MenuEntry::new(lit!("New")).intent("app.new");
        let new_id = new.id();
        let app = StandardMenu::app().settings_intent("app.settings");
        let quit = app.quit_id();
        let model = MenuModel::new()
            .standard_menu(app)
            .menu(lit!("File"), |m| m.item(new));
        let backend = teksilo_platform::native_menu::MemoryNativeMenuBackend::new();
        let handle = NativeMenuHandle::new(backend.clone());
        let _binding = install_application(Some(&model), &handle, null_poster(), &no_shortcuts);

        let installed = backend.app_menu().expect("the application menu");
        assert_eq!(installed.roots.len(), 2, "the App menu and File");
        assert_eq!(items_of(&installed, "File")[0].0, new_id);
        assert_eq!(
            handle.app_activation(new_id).and_then(|a| a.intent),
            Some("app.new")
        );
        let quit = handle.app_activation(quit).expect("Quit is routed");
        assert_eq!(
            quit.intent, None,
            "no intent: it asks the application to quit"
        );
        assert!(quit.quits);
    }

    /// With no application menu declared, the native one is a default App
    /// menu whose Quit asks the application to quit.
    #[test]
    fn with_no_application_menu_declared_quit_still_quits() {
        let backend = teksilo_platform::native_menu::MemoryNativeMenuBackend::new();
        let handle = NativeMenuHandle::new(backend.clone());
        let _binding = install_application(None, &handle, null_poster(), &no_shortcuts);
        let installed = backend.app_menu().expect("the application menu");
        assert_eq!(installed.roots.len(), 1);
        let quit = quit_item_of(app_node(&installed)).expect("a Quit row");
        let activation = handle.app_activation(quit).expect("routed");
        assert!(activation.quits);
    }

    /// The application menu is the application tree's, whatever the windows
    /// install and in whatever order: two windows with App menus of their
    /// own, installed and cleared, leave it as declared.
    #[test]
    fn the_application_menu_does_not_follow_the_windows_installs() {
        use crate::menu::StandardMenu;

        let declared = StandardMenu::app().quit_intent("app.quit");
        let quit = declared.quit_id();
        let holder = super::super::application::ApplicationMenu::new();
        holder.set(MenuModel::new().standard_menu(declared));
        let backend = teksilo_platform::native_menu::MemoryNativeMenuBackend::new();
        let handle = NativeMenuHandle::new(backend.clone());
        holder.sync_native(&handle, null_poster(), 0, &no_shortcuts);
        for (window, intent) in [(1, "window.one.quit"), (2, "window.two.quit")] {
            let window = teksilo_core::window::TeksiloWindowId::new(window);
            let model = MenuModel::new().standard_menu(StandardMenu::app().quit_intent(intent));
            let mut activations = HashMap::new();
            let snapshot = resolve_model(Some(&model), StandardMenu::app, &|_| None, &no_shortcuts);
            activations.extend(snapshot.activations);
            handle.set_window_menu(window, snapshot.snapshot, activations, null_poster());
        }
        handle.clear_window(teksilo_core::window::TeksiloWindowId::new(2));
        handle.clear_window(teksilo_core::window::TeksiloWindowId::new(1));
        let installed = backend.app_menu().expect("the application menu");
        assert_eq!(quit_item_of(app_node(&installed)), Some(quit));
        assert_eq!(
            handle.app_activation(quit).and_then(|a| a.intent),
            Some("app.quit")
        );
    }

    /// The application menu is installed again only when what it is built
    /// from changed.
    #[test]
    fn the_application_menu_is_installed_again_only_when_it_changed() {
        use crate::menu::MenuEntry;
        use teksilo_i18n::lit;

        let holder = super::super::application::ApplicationMenu::new();
        let model = MenuModel::new().menu(lit!("File"), |m| m);
        holder.set(model.clone());
        let backend = teksilo_platform::native_menu::MemoryNativeMenuBackend::new();
        let handle = NativeMenuHandle::new(backend.clone());
        let file_rows = |backend: &teksilo_platform::native_menu::MemoryNativeMenuBackend| {
            items_of(&backend.app_menu().expect("installed"), "File").len()
        };
        holder.sync_native(&handle, null_poster(), 0, &no_shortcuts);
        assert_eq!(file_rows(&backend), 0);
        model.modify(|nodes| {
            if let Some(MenuNode::Submenu { children, .. }) = nodes.first_mut() {
                children.push(MenuNode::Item(MenuEntry::new(lit!("New"))));
            }
        });
        holder.sync_native(&handle, null_poster(), 0, &no_shortcuts);
        assert_eq!(file_rows(&backend), 1, "the model changed");
    }

    /// An English and French catalog installed on this thread, with English
    /// active, and a title resolved from it under `key`. The caller clears
    /// the thread-local when it is done.
    fn bilingual() -> (
        std::rc::Rc<teksilo_i18n::I18nManager>,
        impl Fn(&'static str) -> LocalizedString,
    ) {
        use teksilo_i18n::{I18nConfig, I18nManager, thread_local};
        thread_local::clear();
        let cfg = I18nConfig::test_only("en-US", &[("file", "File"), ("quit", "Quit")])
            .with_locale("fr-FR", &[("file", "Fichier"), ("quit", "Quitter")]);
        let mgr = I18nManager::from_config(&cfg);
        thread_local::install(mgr.clone());
        let title = |key: &'static str| {
            teksilo_i18n::localized(move || teksilo_i18n::resolve_message(key, &[]))
        };
        (mgr, title)
    }

    /// The top-level titles of a snapshot, and its App menu's Quit label.
    fn titles(snapshot: &NativeMenuSnapshot) -> (Vec<String>, String) {
        let tops = snapshot
            .roots
            .iter()
            .filter_map(|node| match node {
                NativeMenuNode::Submenu { title, .. } => Some(title.clone()),
                _ => None,
            })
            .collect();
        (tops, labels_of(app_node(snapshot)).quit.clone())
    }

    /// The application menu's menu titles and App menu labels follow a
    /// locale change: the menu is installed again at the next sync, as
    /// `teksilo-app` makes after every turn. Only the rows' titles followed,
    /// by their observers; a menu title has no id to update in place.
    #[test]
    fn the_application_menus_titles_follow_the_locale() {
        use crate::menu::StandardMenu;
        let (mgr, title) = bilingual();
        let holder = super::super::application::ApplicationMenu::new();
        holder.set(
            MenuModel::new()
                .standard_menu(StandardMenu::app().quit(title("quit")))
                .menu(title("file"), |m| m),
        );
        let backend = teksilo_platform::native_menu::MemoryNativeMenuBackend::new();
        let handle = NativeMenuHandle::new(backend.clone());
        holder.sync_native(&handle, null_poster(), 0, &no_shortcuts);
        assert_eq!(
            titles(&backend.app_menu().expect("installed")),
            (vec!["File".to_string()], "Quit".to_string())
        );
        mgr.set_locale("fr-FR".parse().unwrap());
        holder.sync_native(&handle, null_poster(), 0, &no_shortcuts);
        let after = titles(&backend.app_menu().expect("installed"));
        teksilo_i18n::thread_local::clear();
        assert_eq!(after, (vec!["Fichier".to_string()], "Quitter".to_string()));
    }

    /// A window's own `from_model` menu follows a locale change the same
    /// way: its bar is built again and installs the menu again.
    #[test]
    fn a_windows_menu_titles_follow_the_locale() {
        use crate::menu::StandardMenu;
        let (mgr, title) = bilingual();
        let model = MenuModel::new()
            .standard_menu(StandardMenu::app().quit(title("quit")))
            .menu(title("file"), |m| m);
        let (backend, _handle, mut tree) = install_recorded(model, None);
        let window = teksilo_core::window::TeksiloWindowId::new(1);
        assert_eq!(
            titles(&backend.menu_for(window).expect("installed")),
            (vec!["File".to_string()], "Quit".to_string())
        );
        mgr.set_locale("fr-FR".parse().unwrap());
        tree.set_locale("fr-FR".to_string());
        tree.layout(teksilo_canvas::SizeProposal::exact(800.0, 600.0));
        let after = titles(&backend.menu_for(window).expect("installed"));
        teksilo_i18n::thread_local::clear();
        assert_eq!(after, (vec!["Fichier".to_string()], "Quitter".to_string()));
    }

    /// The first menu named `menu`'s items, as `(id, title, visible)`.
    fn items_of(snapshot: &NativeMenuSnapshot, menu: &str) -> Vec<(MenuItemId, String, bool)> {
        snapshot
            .roots
            .iter()
            .find_map(|node| match node {
                NativeMenuNode::Submenu { title, children } if title == menu => Some(children),
                _ => None,
            })
            .expect("the menu is in the snapshot")
            .iter()
            .filter_map(|node| match node {
                NativeMenuNode::Item {
                    id, title, visible, ..
                } => Some((*id, title.clone(), *visible)),
                _ => None,
            })
            .collect()
    }

    /// A hidden row is installed hidden, in its place, and its signal shows
    /// and hides it in the native menu with no rebuild. It used to be left
    /// out of the native menu and come back only when something rebuilt it.
    #[test]
    fn a_hidden_row_is_installed_hidden_and_follows_its_signal() {
        use crate::menu::MenuEntry;
        use teksilo_i18n::lit;

        let shown = Signal::new(false);
        let model = MenuModel::new().menu(lit!("File"), |m| {
            m.item(MenuEntry::new(lit!("New")))
                .item(MenuEntry::new(lit!("Recent")).visible(shown.clone()))
                .item(MenuEntry::new(lit!("Never")).visible(false))
        });
        let (backend, _, _tree) = install_recorded(model, None);

        let snapshot = backend
            .menu_for(teksilo_core::window::TeksiloWindowId::new(1))
            .expect("the menu was installed");
        let items = items_of(&snapshot, "File");
        let titles: Vec<(&str, bool)> = items
            .iter()
            .map(|(_, title, visible)| (title.as_str(), *visible))
            .collect();
        assert_eq!(
            titles,
            [("New", true), ("Recent", false), ("Never", false)],
            "hidden rows keep their place, hidden"
        );
        let recent = items[1].0;

        let visibility = |backend: &teksilo_platform::native_menu::MemoryNativeMenuBackend| {
            backend
                .deltas()
                .into_iter()
                .filter_map(|(id, delta)| delta.visible.map(|visible| (id, visible)))
                .collect::<Vec<_>>()
        };
        assert!(visibility(&backend).is_empty(), "nothing changed yet");
        shown.set(true);
        assert_eq!(visibility(&backend), [(recent, true)]);
        shown.set(false);
        assert_eq!(visibility(&backend), [(recent, true), (recent, false)]);
    }

    /// Settings has no `terminate:`-style fallback: no platform opens an
    /// arbitrary app's settings on its own. So an unset route must omit the row
    /// rather than render one that does nothing when chosen.
    #[test]
    fn a_standard_app_menu_has_no_settings_row_by_default() {
        let mut activations = HashMap::new();
        let node = resolve_standard(&StandardMenu::app(), &mut activations, &no_shortcuts);
        assert_eq!(settings_item_of(&node), None);
    }

    /// A settings intent mints an id and routes it, exactly like a quit intent.
    #[test]
    fn a_settings_intent_becomes_a_routed_item_with_an_activation() {
        let mut activations = HashMap::new();
        let node = resolve_standard(
            &StandardMenu::app().settings_intent("app.settings"),
            &mut activations,
            &no_shortcuts,
        );
        let id = settings_item_of(&node).expect("a routed settings carries an item id");
        assert_eq!(
            activations.get(&id).map(|a| a.intent),
            Some(Some("app.settings"))
        );
    }

    /// Both slots on one App menu must get distinct ids, or choosing Settings
    /// would fire Quit.
    #[test]
    fn quit_and_settings_are_routed_under_distinct_ids() {
        let mut activations = HashMap::new();
        let node = resolve_standard(
            &StandardMenu::app()
                .quit_intent("app.quit")
                .settings_intent("app.settings"),
            &mut activations,
            &no_shortcuts,
        );
        let quit = quit_item_of(&node).expect("quit id");
        let settings = settings_item_of(&node).expect("settings id");
        assert_ne!(quit, settings);
        assert_eq!(activations.len(), 2);
        assert_eq!(activations[&quit].intent, Some("app.quit"));
        assert_eq!(activations[&settings].intent, Some("app.settings"));
    }

    /// Same stability guarantee as the quit id: minted with the model, so a
    /// later `update_item` delta still addresses a live menu item.
    #[test]
    fn the_routed_settings_id_is_stable_across_installs() {
        let menu = StandardMenu::app().settings_intent("app.settings");
        let mut first = HashMap::new();
        let mut second = HashMap::new();
        assert_eq!(
            settings_item_of(&resolve_standard(&menu, &mut first, &no_shortcuts)),
            settings_item_of(&resolve_standard(&menu, &mut second, &no_shortcuts)),
        );
    }

    /// The label rides the same i18n path as the rest of the App menu chrome,
    /// so the platform crate never sees an English literal it did not get from
    /// the widget layer.
    #[test]
    fn the_settings_label_resolves_through_the_widget_layer() {
        let mut activations = HashMap::new();
        let node = resolve_standard(
            &StandardMenu::app().settings(LocalizedString::literal("Réglages…")),
            &mut activations,
            &no_shortcuts,
        );
        assert_eq!(labels_of(&node).settings, "Réglages…");
    }

    /// Services, Hide Others and Show All are labelled like the rest of the
    /// App menu's chrome: English defaults, replaced through the widget
    /// layer, so the platform crate sees no English literal of its own.
    #[test]
    fn the_app_menu_labels_services_hide_others_and_show_all() {
        let mut activations = HashMap::new();
        let node = resolve_standard(&StandardMenu::app(), &mut activations, &no_shortcuts);
        let labels = labels_of(&node);
        assert_eq!(
            [&labels.services, &labels.hide_others, &labels.show_all],
            ["Services", "Hide Others", "Show All"]
        );

        let node = resolve_standard(
            &StandardMenu::app()
                .services(LocalizedString::literal("Services (fr)"))
                .hide_others(LocalizedString::literal("Masquer les autres"))
                .show_all(LocalizedString::literal("Tout afficher")),
            &mut activations,
            &no_shortcuts,
        );
        let labels = labels_of(&node);
        assert_eq!(
            [&labels.services, &labels.hide_others, &labels.show_all],
            ["Services (fr)", "Masquer les autres", "Tout afficher"]
        );
    }

    /// By default Quit asks the application to quit: it is routed with no
    /// intent and marked as Quit, never left to `terminate:`, which ends the
    /// process past every close guard and past winit's exit.
    #[test]
    fn a_standard_app_menus_quit_asks_the_application_to_quit_by_default() {
        let mut activations = HashMap::new();
        let node = resolve_standard(&StandardMenu::app(), &mut activations, &no_shortcuts);
        let id = quit_item_of(&node).expect("Quit is routed");
        assert_eq!(activations[&id].intent, None);
        assert!(activations[&id].quits);
        assert_eq!(chord(quit_of(&node)), Some(("q".into(), true, false)));
    }

    /// Only the App menu has a Quit row.
    #[test]
    fn a_window_or_help_menu_has_no_quit_row() {
        let mut activations = HashMap::new();
        for menu in [StandardMenu::window(), StandardMenu::help()] {
            assert_eq!(
                quit_item_of(&resolve_standard(&menu, &mut activations, &no_shortcuts)),
                None
            );
        }
        assert!(activations.is_empty());
    }

    /// With a quit intent the item carries an id, and that id resolves to the
    /// intent — the whole point being that ⌘Q reaches the app instead of
    /// terminating past it.
    #[test]
    fn a_quit_intent_becomes_a_routed_item_with_an_activation() {
        let mut activations = HashMap::new();
        let node = resolve_standard(
            &StandardMenu::app().quit_intent("app.quit"),
            &mut activations,
            &no_shortcuts,
        );
        let id = quit_item_of(&node).expect("a routed quit carries an item id");
        let activation = activations
            .get(&id)
            .expect("the routed id resolves to an activation");
        assert_eq!(activation.intent, Some("app.quit"));
        assert!(activation.quits, "and asks to quit when nothing takes it");
        assert!(
            activation.action.is_none(),
            "routing by name only — no closure to run on the side"
        );
    }

    /// The id is minted with the model, not with the snapshot. A fresh one per
    /// install would still route (the map is rebuilt alongside it), but any
    /// `update_item` delta held from an earlier build would address a menu item
    /// that no longer exists.
    #[test]
    fn the_routed_quit_id_is_stable_across_installs() {
        let menu = StandardMenu::app().quit_intent("app.quit");
        let mut first = HashMap::new();
        let mut second = HashMap::new();
        assert_eq!(
            quit_item_of(&resolve_standard(&menu, &mut first, &no_shortcuts)),
            quit_item_of(&resolve_standard(&menu, &mut second, &no_shortcuts)),
        );
    }

    /// Two App menus — one per window, as a multi-window app builds them — must
    /// not share an id, or the second window's activation map overwrites the
    /// first's and closing either window unroutes both.
    #[test]
    fn two_app_menus_get_distinct_routed_ids() {
        let mut activations = HashMap::new();
        let a = resolve_standard(
            &StandardMenu::app().quit_intent("app.quit"),
            &mut activations,
            &no_shortcuts,
        );
        let b = resolve_standard(
            &StandardMenu::app().quit_intent("app.quit"),
            &mut activations,
            &no_shortcuts,
        );
        assert_ne!(quit_item_of(&a), quit_item_of(&b));
        assert_eq!(activations.len(), 2);
    }

    /// Routing changes what Quit *does*, never what it says: the label still
    /// comes from the app's i18n layer, as every other standard label does.
    #[test]
    fn routing_leaves_the_localized_labels_alone() {
        let mut activations = HashMap::new();
        let node = resolve_standard(
            &StandardMenu::app()
                .quit(LocalizedString::literal("Quitter"))
                .quit_intent("app.quit"),
            &mut activations,
            &no_shortcuts,
        );
        assert_eq!(labels_of(&node).quit, "Quitter");
    }

    // ── The chord a routed row advertises ───────────────────────────────

    /// With no shortcut named, the row falls back to the chord a Mac user
    /// reaches for. This is the case every app gets without thinking about it,
    /// so it has to be the conventional one.
    #[test]
    fn an_unnamed_shortcut_falls_back_to_the_conventional_chord() {
        let mut activations = HashMap::new();
        let node = resolve_standard(
            &StandardMenu::app()
                .quit_intent("app.quit")
                .settings_intent("app.settings"),
            &mut activations,
            &no_shortcuts,
        );
        assert_eq!(chord(quit_of(&node)), Some(("q".into(), true, false)));
        assert_eq!(chord(settings_of(&node)), Some((",".into(), true, false)));
    }

    /// Named, the chord comes from the registry — which is the whole point.
    /// A `Ctrl` declaration has already been rewritten to the primary
    /// accelerator by the time it reaches here, so it arrives as ⌘.
    #[test]
    fn a_named_shortcut_supplies_the_chord() {
        let mut activations = HashMap::new();
        let node = resolve_standard(
            &StandardMenu::app()
                .quit_intent("app.quit")
                .quit_shortcut("app.quit"),
            &mut activations,
            &only("app.quit", KeyStroke::command(Key::Q)),
        );
        assert_eq!(chord(quit_of(&node)), Some(("q".into(), true, false)));
    }

    /// The case the fallback cannot serve: a user who rebound Quit. The row
    /// must advertise — and therefore fire — the new chord, not the old one.
    /// Left hardcoded, ⌘Q stays live after the user moved the command away from
    /// it, *and* shadows wherever they moved it to, since the platform
    /// dispatches a main-menu key equivalent before the responder chain.
    #[test]
    fn a_rebound_shortcut_moves_the_rows_chord_with_it() {
        let mut activations = HashMap::new();
        let node = resolve_standard(
            &StandardMenu::app()
                .quit_intent("app.quit")
                .quit_shortcut("app.quit"),
            &mut activations,
            &only("app.quit", KeyStroke::command_shift(Key::Q)),
        );
        assert_eq!(
            chord(quit_of(&node)),
            Some(("q".into(), true, true)),
            "the row follows the rebind rather than keeping the convention"
        );
    }

    /// Naming a shortcut that resolves to nothing — unregistered, or unbound by
    /// the user — leaves the row with no key equivalent. Falling back to the
    /// convention here would resurrect a chord the user deliberately cleared,
    /// which is the same defect as never having read the registry.
    #[test]
    fn a_named_but_unbound_shortcut_leaves_the_row_chordless() {
        let mut activations = HashMap::new();
        let node = resolve_standard(
            &StandardMenu::app()
                .quit_intent("app.quit")
                .quit_shortcut("app.quit"),
            &mut activations,
            &no_shortcuts,
        );
        assert!(quit_of(&node).is_some(), "the row is still there");
        assert_eq!(chord(quit_of(&node)), None, "it just has no chord");
    }

    /// The two rows read their own ids, not each other's.
    #[test]
    fn each_row_reads_its_own_shortcut() {
        let mut activations = HashMap::new();
        let node = resolve_standard(
            &StandardMenu::app()
                .quit_intent("app.quit")
                .quit_shortcut("app.quit")
                .settings_intent("app.settings")
                .settings_shortcut("app.settings"),
            &mut activations,
            &only("app.settings", KeyStroke::command(Key::Character(','))),
        );
        assert_eq!(chord(quit_of(&node)), None, "quit's id resolves to nothing");
        assert_eq!(chord(settings_of(&node)), Some((",".into(), true, false)));
    }
}
