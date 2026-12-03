// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! The [`MenuModel`] data type and its builders.

use std::cell::{Ref, RefCell};
use std::rc::Rc;

use teksilo_core::signal::{Prop, Signal};
use teksilo_core::widget::EventContext;
use teksilo_core::{Intent, MenuItemId};
use teksilo_data::CheckState;
use teksilo_i18n::LocalizedString;
use teksilo_platform::native_menu::{MenuActionFn, NativeMenuActivation, StandardMenuRole};

use crate::menu_item::MenuItem;
use crate::menu_list::MenuList;

use super::application::{ApplicationMenu, ApplicationMenuActivation};

/// Checkable / radio state for a menu item, mirroring the [`MenuItem`] modes.
#[derive(Clone)]
pub enum MenuItemState {
    /// A plain command, no check column.
    Plain,
    /// Two-state checkbox bound to a `Signal<bool>`; activation flips it.
    Check(Signal<bool>),
    /// Reflect-only checkmark mirroring a `Signal<bool>`; activation does NOT
    /// write it (the `intent`/`on_activate` owns the change). For commands that
    /// mirror externally-owned state — "View ▸ Sidebar / Full Screen".
    ReflectCheck(Signal<bool>),
    /// Tri-state checkbox bound to a `Signal<CheckState>`.
    TriCheck(Signal<CheckState>),
    /// Radio item: selected iff `selected == value`; activation writes `value`.
    Radio {
        /// This item's value within the group.
        value: usize,
        /// The shared selection signal.
        selected: Signal<usize>,
    },
    /// Reflect-only radio item: selected iff `selected == value`, but activation
    /// does NOT write it (the `intent`/`on_activate` owns the change). For a
    /// selection owned and changed elsewhere.
    ReflectRadio {
        /// This item's value within the group.
        value: usize,
        /// The shared selection signal.
        selected: Signal<usize>,
    },
}

impl MenuItemState {
    /// Bind `item` to this state: the one mapping from a model state to a
    /// [`MenuItem`] mode, shared by the in-window row and the native one so
    /// both write the same thing when chosen.
    fn bind(&self, item: MenuItem) -> MenuItem {
        match self {
            MenuItemState::Plain => item,
            MenuItemState::Check(s) => item.checked(s.clone()),
            MenuItemState::ReflectCheck(s) => item.reflect_checked(s.clone()),
            MenuItemState::TriCheck(s) => item.check_state(s.clone()),
            MenuItemState::Radio { value, selected } => item.radio(*value, selected.clone()),
            MenuItemState::ReflectRadio { value, selected } => {
                item.reflect_radio(*value, selected.clone())
            }
        }
    }
}

/// One leaf command in the menu tree. Both the builder and the stored spec.
#[derive(Clone)]
pub struct MenuEntry {
    pub(crate) title: LocalizedString,
    pub(crate) intent: Option<&'static str>,
    pub(crate) action: Option<Rc<dyn Fn(&mut EventContext)>>,
    pub(crate) shortcut_id: Option<&'static str>,
    pub(crate) enabled: Prop<bool>,
    pub(crate) visible: Prop<bool>,
    pub(crate) state: MenuItemState,
    pub(crate) id: MenuItemId,
}

impl MenuEntry {
    /// Start a new leaf item with the given (possibly mnemonic-bearing,
    /// localized) title. Allocates a process-unique [`MenuItemId`].
    pub fn new(title: impl Into<LocalizedString>) -> Self {
        Self {
            title: title.into(),
            intent: None,
            action: None,
            shortcut_id: None,
            enabled: Prop::Static(true),
            visible: Prop::Static(true),
            state: MenuItemState::Plain,
            id: MenuItemId::next(),
        }
    }

    /// Fire this intent by name when the item is chosen (in-window or native).
    ///
    /// It is sent from the focused widget, as the entry's shortcut is, once
    /// an in-window menu has closed and given focus back to the widget the
    /// user was working in: an action on that widget, on one of its
    /// ancestors or on the window's root takes it, so
    /// [`register_action`](teksilo_core::BuildContext::register_action) on
    /// the root is enough for a command of the window. An intent the window
    /// leaves goes to the application tree, where the
    /// [application menu](crate::menu::ApplicationMenuExt)'s commands live.
    ///
    /// A row with an intent and no [`on_activate`](Self::on_activate)
    /// closure is enabled only while something on that route takes the
    /// intent: an enabled action on the walk from the focus to the window's
    /// root, a global action of the window, or one of the application
    /// tree's. In the window the row follows that while its menu is open
    /// (focus, the actions, the application's); in the macOS menu bar it is
    /// brought up to date after every turn of the event loop. An action that
    /// may decline when it runs (`on_invoke_with_response`, such as a text
    /// field's `edit.copy` with nothing selected) counts as taking it, so the
    /// row stays enabled. Its own [`enabled`](Self::enabled) state still
    /// applies on top. A row with a closure always does something, and so
    /// does a two-way [`checkable`](Self::checkable),
    /// [`tri_checkable`](Self::tri_checkable) or [`radio`](Self::radio) row,
    /// which writes its state when chosen: only `enabled` decides for those.
    pub fn intent(mut self, name: &'static str) -> Self {
        self.intent = Some(name);
        self
    }

    /// Run this closure when the item is chosen, before the `intent` is
    /// dispatched if both are set. The escape hatch for behaviour that isn't
    /// a plain intent. In a window's own menu it runs in that window; in the
    /// [application menu](crate::menu::ApplicationMenuExt) it runs in the
    /// application tree, where the state it captured lives.
    pub fn on_activate(mut self, f: impl Fn(&mut EventContext) + 'static) -> Self {
        self.action = Some(Rc::new(f));
        self
    }

    /// Bind the displayed shortcut to a `ShortcutRegistry` entry by id. The
    /// in-window item shows the resolved chord; the native item gets a key
    /// equivalent (and the OS fires it directly).
    pub fn shortcut(mut self, id: &'static str) -> Self {
        self.shortcut_id = Some(id);
        self
    }

    /// Enabled state (static or signal-bound).
    pub fn enabled(mut self, enabled: impl Into<Prop<bool>>) -> Self {
        self.enabled = enabled.into();
        self
    }

    /// Visibility (static or signal-bound). A hidden item collapses to zero
    /// height in the in-window menu, and the native menu installs it hidden
    /// and shows it again in place; both follow a bound signal as it
    /// changes.
    pub fn visible(mut self, visible: impl Into<Prop<bool>>) -> Self {
        self.visible = visible.into();
        self
    }

    /// Make this a two-state checkbox item bound to `state`. Activation flips
    /// `state` — use when the signal *is* the source of truth.
    pub fn checkable(mut self, state: Signal<bool>) -> Self {
        self.state = MenuItemState::Check(state);
        self
    }

    /// Show a checkmark that **reflects** `state` read-only. Activation does not
    /// write it — pair with [`intent`](Self::intent) / [`on_activate`](Self::on_activate)
    /// that drive the change; the checkmark then follows `state` reactively. Use
    /// when the truth is owned elsewhere (e.g. `DockingModel::dock_open_signal`),
    /// where two-way [`checkable`](Self::checkable) would fight the model.
    pub fn checked(mut self, state: Signal<bool>) -> Self {
        self.state = MenuItemState::ReflectCheck(state);
        self
    }

    /// Make this a tri-state checkbox item bound to `state`.
    pub fn tri_checkable(mut self, state: Signal<CheckState>) -> Self {
        self.state = MenuItemState::TriCheck(state);
        self
    }

    /// Make this a radio item: selected iff `selected.get() == value`.
    /// Choosing it writes `value` into `selected`, before the
    /// [`intent`](Self::intent) / [`on_activate`](Self::on_activate) run. Use
    /// it when the signal *is* the source of truth.
    pub fn radio(mut self, value: usize, selected: Signal<usize>) -> Self {
        self.state = MenuItemState::Radio { value, selected };
        self
    }

    /// Make this a radio item whose dot **reflects** `selected.get() == value`
    /// read-only. Choosing it does not write `selected`: pair it with an
    /// [`intent`](Self::intent) / [`on_activate`](Self::on_activate) that asks
    /// the selection's owner for the change; the dot then follows `selected`
    /// reactively. Use when the selection is owned elsewhere (a model, a setter
    /// that validates or persists, a change callback that fires once per real
    /// change), where two-way [`radio`](Self::radio) would write it first and
    /// leave the owner nothing to do. The radio counterpart of
    /// [`checked`](Self::checked); see
    /// [`MenuItem::reflect_radio`](crate::menu_item::MenuItem::reflect_radio).
    pub fn reflect_radio(mut self, value: usize, selected: Signal<usize>) -> Self {
        self.state = MenuItemState::ReflectRadio { value, selected };
        self
    }

    /// The stable id of this item.
    pub fn id(&self) -> MenuItemId {
        self.id
    }

    /// Build the live [`MenuItem`] widget for the in-window menu.
    ///
    /// The row sends its intent from the window's focus, as the entry's
    /// shortcut and the native menu bar do, resolved once the menu has closed
    /// and given focus back: Edit ▸ Copy copies in the focused field, and an
    /// action registered on the window's root or anywhere between it and the
    /// focus answers. Sent from the row, the intent would walk from the menu
    /// to the bar's trigger and miss the focused widget.
    ///
    /// A row of the [application menu](crate::menu::ApplicationMenuExt) with
    /// a closure hands both to the application tree instead (`origin`): the
    /// closure runs there, then the intent goes from the window's focus.
    pub(crate) fn to_menu_item(&self, origin: &RowOrigin) -> MenuItem {
        // Pass the enabled `Prop` through (not its current value) so a bound
        // signal greys the in-window item out reactively.
        let mut mi = MenuItem::new(self.title.clone()).enabled(self.enabled.clone());
        if let Some(id) = self.shortcut_id {
            mi = mi.for_shortcut(id);
        }
        // A row whose only effect is its intent greys out while nothing on
        // the intent's route takes it. A closure always does something, and
        // so does the state write of a two-way check or radio row.
        if let Some(name) = self.only_sends() {
            mi = mi.enabled_while_handled(name);
        }
        let intent = self.intent;
        let action = self.action.clone();
        let origin = origin.clone();
        mi = mi.on_activate_fn(move |ctx| {
            if let (RowOrigin::Application(menu), Some(action)) = (&origin, &action) {
                menu.queue(ApplicationMenuActivation {
                    window: ctx.window().map(|window| window.id()),
                    intent,
                    action: Some(action.clone()),
                });
                return;
            }
            if let Some(name) = intent {
                ctx.send_intent_from_focus(Intent::new(name));
            }
            if let Some(a) = &action {
                a(ctx);
            }
        });
        self.state.bind(mi)
    }

    /// The intent this row sends, when sending it is all choosing the row
    /// does: no closure, and no state write (a two-way check, tri-state or
    /// radio row writes its state). Such a row greys out while nothing on
    /// the intent's route takes it, in the window and in the native bar,
    /// where [`native_activation`](Self::native_activation) folds the write
    /// into the action.
    fn only_sends(&self) -> Option<&'static str> {
        let writes = matches!(
            self.state,
            MenuItemState::Check(_) | MenuItemState::TriCheck(_) | MenuItemState::Radio { .. }
        );
        self.intent.filter(|_| self.action.is_none() && !writes)
    }

    /// What choosing this item in the native menu bar does: the intent, and
    /// the action preceded by the same state write the in-window row makes.
    ///
    /// The write leads the action so the action reads the new value, as it
    /// does in-window. The intent needs no such care: `send_intent` only
    /// queues it, and the router dispatches it after the action returns, by
    /// which time the write has happened.
    pub(crate) fn native_activation(&self) -> NativeMenuActivation {
        let write = self
            .state
            .bind(MenuItem::new(self.title.clone()))
            .activation_write();
        let action = match (write, self.action.clone()) {
            (None, action) => action,
            (Some(write), action) => {
                let with_write: MenuActionFn = Rc::new(move |ctx| {
                    write();
                    if let Some(a) = &action {
                        a(ctx);
                    }
                });
                Some(with_write)
            }
        };
        NativeMenuActivation {
            intent: self.intent,
            action,
            quits: false,
        }
    }
}

/// One node of the menu tree.
// A standard menu's labels make it the large variant. A model holds a
// handful of standard menus, so boxing them would cost every declaration for
// no measurable saving.
#[allow(clippy::large_enum_variant)]
#[derive(Clone)]
pub enum MenuNode {
    /// A leaf command.
    Item(MenuEntry),
    /// A submenu.
    Submenu {
        /// Stable id, so the submenu can be addressed by runtime mutators
        /// ([`MenuModel::push_item`], [`MenuModel::remove`]).
        id: MenuItemId,
        /// Submenu title.
        title: LocalizedString,
        /// Child nodes.
        children: Vec<MenuNode>,
    },
    /// A separator line.
    Separator,
    /// A platform-standard menu (macOS App / Window / Help) with localized
    /// chrome. Rendered by the native backend; ignored by the in-window bar.
    Standard(StandardMenu),
}

/// A platform-standard menu (macOS App / Window / Help) with **localized**
/// labels. The framework wires the system selectors (About, Services, Hide,
/// Hide Others, Show All; Minimize, Zoom) and routes Quit and Settings; you
/// supply the strings. The defaults are English `lit!`s, so pass
/// `tr!`-resolved [`LocalizedString`]s for a localized app menu. This keeps
/// the OS menu bar inside the i18n net like every other widget.
#[derive(Clone)]
pub struct StandardMenu {
    role: StandardMenuRole,
    title: LocalizedString,
    about: LocalizedString,
    settings: LocalizedString,
    services: LocalizedString,
    hide: LocalizedString,
    hide_others: LocalizedString,
    show_all: LocalizedString,
    quit: LocalizedString,
    minimize: LocalizedString,
    zoom: LocalizedString,
    /// Set by [`quit_intent`](Self::quit_intent): the intent the Quit row
    /// fires. `None` asks the application to quit directly.
    quit_route: Option<&'static str>,
    /// The id the App menu's Quit row is built under. Minted once here rather
    /// than per install, so the id an activation is recorded against survives
    /// every rebuild of the model.
    quit_id: MenuItemId,
    /// Set by [`settings_intent`](Self::settings_intent), same shape as
    /// `quit_route`. `None` omits the item entirely — there is no platform
    /// default to fall back on.
    settings_route: Option<(&'static str, MenuItemId)>,
    /// Shortcut ids for the two routed rows, if the app named one. Unset, the
    /// row falls back to the platform's conventional chord — see
    /// [`quit_shortcut`](Self::quit_shortcut).
    quit_shortcut: Option<&'static str>,
    settings_shortcut: Option<&'static str>,
}

impl StandardMenu {
    /// The application menu: About, Services, Hide, Hide Others, Show All and
    /// Quit, plus Settings when [`settings_intent`](Self::settings_intent) is
    /// set, in the order macOS has them. `title` is the bold app-name submenu
    /// label: set it to your localized app name.
    pub fn app() -> Self {
        Self {
            role: StandardMenuRole::App,
            title: LocalizedString::literal("App"),
            about: LocalizedString::literal("About"),
            settings: LocalizedString::literal("Settings…"),
            services: LocalizedString::literal("Services"),
            hide: LocalizedString::literal("Hide"),
            hide_others: LocalizedString::literal("Hide Others"),
            show_all: LocalizedString::literal("Show All"),
            quit: LocalizedString::literal("Quit"),
            minimize: LocalizedString::literal(""),
            zoom: LocalizedString::literal(""),
            quit_route: None,
            quit_id: MenuItemId::next(),
            settings_route: None,
            quit_shortcut: None,
            settings_shortcut: None,
        }
    }

    /// The Window menu (Minimize / Zoom + the live window list).
    ///
    /// For rows of your own in it, declare an ordinary menu with the same
    /// title: on macOS its rows are shown in this menu, below Zoom, rather
    /// than as a second Window menu, and the in-window bar, which ignores
    /// standard menus, shows that menu.
    pub fn window() -> Self {
        Self {
            role: StandardMenuRole::Window,
            title: LocalizedString::literal("Window"),
            about: LocalizedString::literal(""),
            settings: LocalizedString::literal(""),
            services: LocalizedString::literal(""),
            hide: LocalizedString::literal(""),
            hide_others: LocalizedString::literal(""),
            show_all: LocalizedString::literal(""),
            quit: LocalizedString::literal(""),
            minimize: LocalizedString::literal("Minimize"),
            zoom: LocalizedString::literal("Zoom"),
            quit_route: None,
            quit_id: MenuItemId::next(),
            settings_route: None,
            quit_shortcut: None,
            settings_shortcut: None,
        }
    }

    /// The Help menu. An ordinary menu with the same title has its rows
    /// shown in it on macOS, as for [`window`](Self::window).
    pub fn help() -> Self {
        Self {
            role: StandardMenuRole::Help,
            title: LocalizedString::literal("Help"),
            about: LocalizedString::literal(""),
            settings: LocalizedString::literal(""),
            services: LocalizedString::literal(""),
            hide: LocalizedString::literal(""),
            hide_others: LocalizedString::literal(""),
            show_all: LocalizedString::literal(""),
            quit: LocalizedString::literal(""),
            minimize: LocalizedString::literal(""),
            zoom: LocalizedString::literal(""),
            quit_route: None,
            quit_id: MenuItemId::next(),
            settings_route: None,
            quit_shortcut: None,
            settings_shortcut: None,
        }
    }

    /// Default standard menu for a role.
    pub fn for_role(role: StandardMenuRole) -> Self {
        match role {
            StandardMenuRole::App => Self::app(),
            StandardMenuRole::Window => Self::window(),
            StandardMenuRole::Help => Self::help(),
        }
    }

    /// This menu's role.
    pub fn role(&self) -> StandardMenuRole {
        self.role
    }

    /// Submenu title (the app name for `App`; the menu label for Window / Help).
    pub fn title(mut self, title: impl Into<LocalizedString>) -> Self {
        self.title = title.into();
        self
    }
    /// "About …" label (App).
    pub fn about(mut self, label: impl Into<LocalizedString>) -> Self {
        self.about = label.into();
        self
    }
    /// "Settings…" label (App). macOS 13+ says "Settings…"; older releases said
    /// "Preferences…" — pass whichever your app targets, localized.
    ///
    /// The label alone does not create the item: pair it with
    /// [`settings_intent`](Self::settings_intent).
    pub fn settings(mut self, label: impl Into<LocalizedString>) -> Self {
        self.settings = label.into();
        self
    }
    /// "Services" label (App): the submenu macOS fills with the services
    /// that apply to the current selection.
    pub fn services(mut self, label: impl Into<LocalizedString>) -> Self {
        self.services = label.into();
        self
    }
    /// "Hide …" label (App).
    pub fn hide(mut self, label: impl Into<LocalizedString>) -> Self {
        self.hide = label.into();
        self
    }
    /// "Hide Others" label (App).
    pub fn hide_others(mut self, label: impl Into<LocalizedString>) -> Self {
        self.hide_others = label.into();
        self
    }
    /// "Show All" label (App).
    pub fn show_all(mut self, label: impl Into<LocalizedString>) -> Self {
        self.show_all = label.into();
        self
    }
    /// "Quit …" label (App).
    pub fn quit(mut self, label: impl Into<LocalizedString>) -> Self {
        self.quit = label.into();
        self
    }
    /// "Minimize" label (Window).
    pub fn minimize(mut self, label: impl Into<LocalizedString>) -> Self {
        self.minimize = label.into();
        self
    }
    /// "Zoom" label (Window).
    pub fn zoom(mut self, label: impl Into<LocalizedString>) -> Self {
        self.zoom = label.into();
        self
    }

    /// Send `intent` from the App menu's **Quit** row, keeping its ⌘Q key
    /// equivalent.
    ///
    /// By default Quit asks the application to quit, as
    /// `EventContext::quit` does: every window's close guard is asked
    /// in turn, and the application ends once no window is left. Set an
    /// intent when quitting has to pass through the app first in a way the
    /// guards do not cover: a session to write out, a background job to stop.
    /// The intent is sent from the focused window's focus, or in the
    /// application tree with no window focused, like any row's.
    ///
    /// When nothing on that route takes the intent, Quit still asks the
    /// application to quit, so ⌘Q never goes dead, also with no window open
    /// in an application that handles its quit command in its windows only.
    /// An action that takes the intent owns the exit: nothing quits on the
    /// app's behalf once it has run. Register that action in the application
    /// tree: the intent is never sent to a window other than the focused
    /// one, so an action only some windows register is skipped (and the
    /// application quits directly) while another window is key.
    ///
    /// An in-app ⌘Q shortcut is **not** a substitute. AppKit dispatches
    /// main-menu key equivalents before the responder chain, so the App menu's
    /// item wins and the app's own shortcut never sees the keystroke.
    ///
    /// ```ignore
    /// StandardMenu::app()
    ///     .title(tr!(app_name()))
    ///     .quit(tr!(quit()))
    ///     .quit_intent("app.quit")   // the guarded action, same as File ▸ Quit
    /// ```
    pub fn quit_intent(mut self, intent: &'static str) -> Self {
        self.quit_route = Some(intent);
        self
    }

    /// The intent [`quit_intent`](Self::quit_intent) installed, or `None` if
    /// Quit asks the application to quit directly.
    ///
    /// Public so an app can *test* where its Quit goes. Everything the
    /// routing does happens on macOS, where a downstream test suite generally
    /// does not run, so without a getter the wiring would be invisible from
    /// the app's side.
    pub fn quit_intent_name(&self) -> Option<&'static str> {
        self.quit_route
    }

    /// The id the App menu's Quit row is built under.
    pub(crate) fn quit_id(&self) -> MenuItemId {
        self.quit_id
    }

    /// Put **Settings…** in the App menu, routed through `intent`, with the
    /// platform's own placement and key equivalent (⌘, on macOS).
    ///
    /// macOS keeps app settings in the application menu, not in File or Edit,
    /// and ⌘, is the only chord users try. Neither is reachable from a plain
    /// `MenuEntry`: the App menu is filled in by the platform, so an entry the
    /// model declares lands in some other menu instead.
    ///
    /// Unlike [`quit_intent`](Self::quit_intent) this is the *only* way to get
    /// the item at all — no platform opens an app's settings on its own, so
    /// leaving it unset omits the row rather than falling back to a system
    /// behaviour. Route it to the same intent your in-window "Settings" command
    /// fires, and the two stay one command.
    ///
    /// ```ignore
    /// StandardMenu::app()
    ///     .title(tr!(app_name()))
    ///     .settings(tr!(settings()))
    ///     .settings_intent("app.settings")
    /// ```
    pub fn settings_intent(mut self, intent: &'static str) -> Self {
        self.settings_route = Some((intent, MenuItemId::next()));
        self
    }

    /// The intent [`settings_intent`](Self::settings_intent) installed, or
    /// `None` if the App menu carries no Settings item.
    ///
    /// Public for the same reason as
    /// [`quit_intent_name`](Self::quit_intent_name): the wiring only takes
    /// effect on macOS, where an app's test suite generally does not run, so
    /// without a getter a missing route is invisible from the app's side.
    pub fn settings_intent_name(&self) -> Option<&'static str> {
        self.settings_route.map(|(intent, _)| intent)
    }

    /// Advertise the registered shortcut `id` on the **Quit** row, instead
    /// of the platform's conventional chord (⌘Q on macOS).
    ///
    /// Worth naming whenever the app registers a quit shortcut of its own —
    /// which is to say whenever [`quit_intent`](Self::quit_intent) is set, since
    /// the intent has to be reachable somehow. The chord then comes from the
    /// `ShortcutRegistry` like every other menu row's: it follows the
    /// primary-accelerator convention, and it follows a user's rebind. Left
    /// unset, this row is the one place in the app advertising a chord nothing
    /// registered — still live after the user moved the command elsewhere, and
    /// shadowing the chord they moved it to, because the platform dispatches a
    /// main-menu key equivalent before the responder chain.
    pub fn quit_shortcut(mut self, id: &'static str) -> Self {
        self.quit_shortcut = Some(id);
        self
    }

    /// Advertise the registered shortcut `id` on the routed **Settings…** row,
    /// instead of the platform's conventional chord (⌘, on macOS). Same
    /// reasoning as [`quit_shortcut`](Self::quit_shortcut).
    pub fn settings_shortcut(mut self, id: &'static str) -> Self {
        self.settings_shortcut = Some(id);
        self
    }

    /// The shortcut id named for the Quit row, if any.
    pub fn quit_shortcut_id(&self) -> Option<&'static str> {
        self.quit_shortcut
    }

    /// The shortcut id named for the Settings row, if any.
    pub fn settings_shortcut_id(&self) -> Option<&'static str> {
        self.settings_shortcut
    }

    pub(crate) fn settings_route(&self) -> Option<(&'static str, MenuItemId)> {
        self.settings_route
    }

    /// Resolve to the platform's localized-label struct (widget-layer i18n
    /// resolution happens here, so the platform never hardcodes English).
    pub(crate) fn resolve_labels(&self) -> teksilo_platform::native_menu::StandardLabels {
        teksilo_platform::native_menu::StandardLabels {
            // Without its `&` marker, as a submenu title is: the macOS bar
            // folds an app menu of the same title into this one.
            title: super::native::strip_title(&self.title.resolve_now()),
            about: self.about.resolve_now(),
            settings: self.settings.resolve_now(),
            services: self.services.resolve_now(),
            hide: self.hide.resolve_now(),
            hide_others: self.hide_others.resolve_now(),
            show_all: self.show_all.resolve_now(),
            quit: self.quit.resolve_now(),
            minimize: self.minimize.resolve_now(),
            zoom: self.zoom.resolve_now(),
        }
    }
}

/// Builder for the contents of one (sub)menu — a sequence of items, separators,
/// and nested submenus.
#[derive(Clone, Default)]
pub struct MenuItems {
    pub(crate) nodes: Vec<MenuNode>,
}

impl MenuItems {
    /// An empty contents builder.
    pub fn new() -> Self {
        Self::default()
    }

    /// Append a leaf command.
    pub fn item(mut self, entry: MenuEntry) -> Self {
        self.nodes.push(MenuNode::Item(entry));
        self
    }

    /// Append several leaf commands from an iterator, in order.
    ///
    /// The loop form of [`item`](Self::item), and the usual one for a menu whose
    /// rows come from data (a recent-files list, a window list).
    pub fn items(self, entries: impl IntoIterator<Item = MenuEntry>) -> Self {
        entries.into_iter().fold(self, Self::item)
    }

    /// Append a separator.
    pub fn separator(mut self) -> Self {
        self.nodes.push(MenuNode::Separator);
        self
    }

    /// Append a nested submenu (auto-assigned id).
    pub fn submenu(
        self,
        title: impl Into<LocalizedString>,
        build: impl FnOnce(MenuItems) -> MenuItems,
    ) -> Self {
        self.submenu_with_id(MenuItemId::next(), title, build)
    }

    /// Append a nested submenu with a caller-supplied id, so it can be
    /// addressed later by [`MenuModel::push_item`] / [`MenuModel::remove`].
    pub fn submenu_with_id(
        mut self,
        id: MenuItemId,
        title: impl Into<LocalizedString>,
        build: impl FnOnce(MenuItems) -> MenuItems,
    ) -> Self {
        let children = build(MenuItems::new()).nodes;
        self.nodes.push(MenuNode::Submenu {
            id,
            title: title.into(),
            children,
        });
        self
    }
}

/// A declarative menu tree shared by the in-window `MenuBar`
/// and the native OS menu bar. Cloneable by handle (`Rc` inside); a clone shares
/// the same nodes and `version` signal, so mutating one updates every view.
#[derive(Clone)]
pub struct MenuModel {
    nodes: Rc<RefCell<Vec<MenuNode>>>,
    version: Signal<u64>,
}

impl Default for MenuModel {
    fn default() -> Self {
        Self::new()
    }
}

impl MenuModel {
    /// Whether `self` and `other` are handles to the same model.
    pub(crate) fn same(&self, other: &MenuModel) -> bool {
        Rc::ptr_eq(&self.nodes, &other.nodes)
    }

    /// An empty model.
    pub fn new() -> Self {
        Self {
            nodes: Rc::new(RefCell::new(Vec::new())),
            version: Signal::new(0),
        }
    }

    /// Append a top-level menu with the given title and contents (auto id).
    pub fn menu(
        self,
        title: impl Into<LocalizedString>,
        build: impl FnOnce(MenuItems) -> MenuItems,
    ) -> Self {
        self.menu_with_id(MenuItemId::next(), title, build)
    }

    /// Append a top-level menu with a caller-supplied id, so it can be addressed
    /// later by [`push_item`](Self::push_item) / [`remove`](Self::remove).
    pub fn menu_with_id(
        self,
        id: MenuItemId,
        title: impl Into<LocalizedString>,
        build: impl FnOnce(MenuItems) -> MenuItems,
    ) -> Self {
        let children = build(MenuItems::new()).nodes;
        self.nodes.borrow_mut().push(MenuNode::Submenu {
            id,
            title: title.into(),
            children,
        });
        self.bump();
        self
    }

    /// Append a platform-standard top-level menu (macOS App / Window / Help)
    /// with default (English) labels. Use [`standard_menu`](Self::standard_menu)
    /// to supply localized labels.
    pub fn standard(self, role: StandardMenuRole) -> Self {
        self.standard_menu(StandardMenu::for_role(role))
    }

    /// Append a platform-standard top-level menu with localized labels.
    pub fn standard_menu(self, menu: StandardMenu) -> Self {
        self.nodes.borrow_mut().push(MenuNode::Standard(menu));
        self.bump();
        self
    }

    /// Append several platform-standard top-level menus from an iterator.
    ///
    /// The loop form of [`standard_menu`](Self::standard_menu). Use it to place
    /// the whole standard set in one call; build each entry with
    /// [`StandardMenu::for_role`] when the labels stay at their defaults.
    pub fn standard_menus(self, menus: impl IntoIterator<Item = StandardMenu>) -> Self {
        menus.into_iter().fold(self, Self::standard_menu)
    }

    /// What a debug build says about a model that declares more than one
    /// App menu ([`StandardMenu::app`] at the top level): the macOS menu bar
    /// has one application menu and shows the first, and the in-window bar
    /// shows none, so the others would vanish without a word on every
    /// platform. `None` for a model with one or none.
    pub(crate) fn second_app_menu_warning(&self) -> Option<String> {
        let app_menus = self
            .nodes
            .borrow()
            .iter()
            .filter(|node| {
                matches!(node, MenuNode::Standard(menu) if menu.role() == StandardMenuRole::App)
            })
            .count();
        (app_menus > 1).then(|| {
            format!(
                "teksilo: a MenuModel declares {app_menus} App menus (StandardMenu::app()); \
                 the macOS menu bar shows the first and drops the others. Declare one."
            )
        })
    }

    /// Say [`second_app_menu_warning`](Self::second_app_menu_warning) once
    /// per process, in a debug build. Called wherever a model is shown or
    /// declared, on every platform, so a developer who never runs macOS
    /// hears of it too.
    // Used by teksilo-widgets.
    #[doc(hidden)]
    pub fn warn_second_app_menu(&self) {
        #[cfg(debug_assertions)]
        {
            static WARNED: std::sync::atomic::AtomicBool =
                std::sync::atomic::AtomicBool::new(false);
            if let Some(warning) = self.second_app_menu_warning()
                && !WARNED.swap(true, std::sync::atomic::Ordering::Relaxed)
            {
                eprintln!("{warning}");
            }
        }
    }

    /// A `Signal<u64>` bumped whenever the tree's *structure* changes. The
    /// native bridge re-installs the menu on a bump; per-item state changes go
    /// through the finer-grained `update_item` path instead.
    pub fn version(&self) -> Signal<u64> {
        self.version.clone()
    }

    /// Borrow the top-level nodes.
    pub fn nodes(&self) -> Ref<'_, Vec<MenuNode>> {
        self.nodes.borrow()
    }

    // ── Runtime structural mutation ────────────────────────────────────────
    //
    // These `&self` mutators change the menu *structure* at runtime and bump
    // `version`. A `MenuBar::from_model` bar binds `version` at `Rebuild` level,
    // so a bump re-derives the in-window dropdowns AND re-installs the native
    // menu. Per-item *state* (enabled / check / radio) does NOT need these —
    // bind a `Signal` to the `MenuEntry` instead (reactive without a rebuild).

    /// Mutate the node tree directly, then bump `version`. The escape hatch for
    /// any structural change the typed helpers don't cover (reorder, retitle,
    /// bulk edits). `MenuNode` / `MenuEntry` are public, so the closure can
    /// build whatever it needs.
    pub fn modify(&self, f: impl FnOnce(&mut Vec<MenuNode>)) {
        f(&mut self.nodes.borrow_mut());
        self.bump();
    }

    /// Append a top-level menu at runtime, returning its id. Mirrors
    /// [`menu`](Self::menu) but takes `&self`.
    pub fn push_menu(
        &self,
        title: impl Into<LocalizedString>,
        build: impl FnOnce(MenuItems) -> MenuItems,
    ) -> MenuItemId {
        let id = MenuItemId::next();
        let children = build(MenuItems::new()).nodes;
        self.nodes.borrow_mut().push(MenuNode::Submenu {
            id,
            title: title.into(),
            children,
        });
        self.bump();
        id
    }

    /// Append `entry` to the submenu identified by `into` (a top-level menu or
    /// nested submenu id). Returns `true` if the submenu was found.
    pub fn push_item(&self, into: MenuItemId, entry: MenuEntry) -> bool {
        let ok = {
            let mut nodes = self.nodes.borrow_mut();
            push_into_submenu(&mut nodes, into, MenuNode::Item(entry))
        };
        if ok {
            self.bump();
        }
        ok
    }

    /// Append a separator to the submenu identified by `into`. Returns `true`
    /// if the submenu was found.
    pub fn push_separator(&self, into: MenuItemId) -> bool {
        let ok = {
            let mut nodes = self.nodes.borrow_mut();
            push_into_submenu(&mut nodes, into, MenuNode::Separator)
        };
        if ok {
            self.bump();
        }
        ok
    }

    /// Insert a top-level menu at `index`, under a caller-supplied id.
    ///
    /// [`push_menu`](Self::push_menu) appends, which puts a menu after Help —
    /// fine for something added once at startup, wrong for a menu that comes and
    /// goes, since a writer looking for it needs it in the same place every
    /// time. The id is the caller's for the same reason: a menu that will be
    /// removed again has to be nameable before it exists.
    ///
    /// `index` is clamped, so a model that has since grown or shrunk cannot
    /// panic a caller holding a stale position.
    pub fn insert_menu_at(
        &self,
        index: usize,
        id: MenuItemId,
        title: impl Into<LocalizedString>,
        build: impl FnOnce(MenuItems) -> MenuItems,
    ) {
        let children = build(MenuItems::new()).nodes;
        {
            let mut nodes = self.nodes.borrow_mut();
            let at = index.min(nodes.len());
            nodes.insert(
                at,
                MenuNode::Submenu {
                    id,
                    title: title.into(),
                    children,
                },
            );
        }
        self.bump();
    }

    /// Whether a node with this id is anywhere in the tree.
    ///
    /// The companion to [`remove`](Self::remove) for callers that add and
    /// remove the same node as state changes: without it, "is it already
    /// there?" can only be answered by removing it and seeing what comes back,
    /// which bumps the version and re-installs the native menu for nothing.
    pub fn contains(&self, id: MenuItemId) -> bool {
        fn find(nodes: &[MenuNode], id: MenuItemId) -> bool {
            nodes.iter().any(|n| match n {
                MenuNode::Item(entry) => entry.id == id,
                MenuNode::Submenu {
                    id: sid, children, ..
                } => *sid == id || find(children, id),
                _ => false,
            })
        }
        find(&self.nodes.borrow(), id)
    }

    /// Remove the item or submenu with the given id, anywhere in the tree.
    /// Returns `true` if a node was removed.
    pub fn remove(&self, id: MenuItemId) -> bool {
        let removed = {
            let mut nodes = self.nodes.borrow_mut();
            remove_by_id(&mut nodes, id)
        };
        if removed {
            self.bump();
        }
        removed
    }

    fn bump(&self) {
        let v = self.version.get();
        self.version.set(v.wrapping_add(1));
    }
}

/// Append `node` to the children of the submenu with id `into` (searched
/// recursively). Returns whether the submenu was found.
fn push_into_submenu(nodes: &mut [MenuNode], into: MenuItemId, node: MenuNode) -> bool {
    // Two-phase to avoid moving `node` into a non-matching branch: first locate.
    fn find(nodes: &mut [MenuNode], into: MenuItemId) -> Option<&mut Vec<MenuNode>> {
        for n in nodes {
            if let MenuNode::Submenu { id, children, .. } = n {
                if *id == into {
                    return Some(children);
                }
                if let Some(found) = find(children, into) {
                    return Some(found);
                }
            }
        }
        None
    }
    match find(nodes, into) {
        Some(children) => {
            children.push(node);
            true
        }
        None => false,
    }
}

/// Remove the first node whose id matches (item or submenu), recursively.
fn remove_by_id(nodes: &mut Vec<MenuNode>, id: MenuItemId) -> bool {
    if let Some(pos) = nodes.iter().position(|n| match n {
        MenuNode::Item(e) => e.id == id,
        MenuNode::Submenu { id: sid, .. } => *sid == id,
        _ => false,
    }) {
        nodes.remove(pos);
        return true;
    }
    for n in nodes.iter_mut() {
        if let MenuNode::Submenu { children, .. } = n {
            if remove_by_id(children, id) {
                return true;
            }
        }
    }
    false
}

/// Where the rows of an in-window menu built from a model come from, which
/// decides where a row's closure runs.
#[derive(Clone)]
// Used by teksilo-widgets.
#[doc(hidden)]
pub enum RowOrigin {
    /// A window's own menu ([`MenuBar::from_model`](crate::menu_bar::MenuBar::from_model)):
    /// a closure runs in the window.
    Window,
    /// The application menu ([`MenuBar::application`](crate::menu_bar::MenuBar::application)):
    /// a closure runs in the application tree.
    Application(ApplicationMenu),
}

/// Build the in-window dropdown [`MenuList`] for a slice of nodes. Standard
/// roles are skipped (they only exist in the native bar).
// Used by teksilo-widgets.
#[doc(hidden)]
pub fn build_menu_list(nodes: &[MenuNode], origin: &RowOrigin) -> MenuList {
    let mut list = MenuList::new();
    for node in nodes {
        match node {
            MenuNode::Item(entry) => {
                // `item_when` gates visibility reactively (Static(true) ⇒ always
                // shown, equivalent to `.item`).
                list = list.item_when(entry.to_menu_item(origin), entry.visible.clone());
            }
            MenuNode::Separator => {
                list = list.separator();
            }
            MenuNode::Submenu {
                title, children, ..
            } => {
                let children = children.clone();
                let origin = origin.clone();
                list = list.item(MenuItem::submenu(title.clone(), move || {
                    Box::new(build_menu_list(&children, &origin))
                }));
            }
            MenuNode::Standard(_) => {}
        }
    }
    list
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use teksilo_canvas::SizeProposal;
    use teksilo_core::action::Action;
    use teksilo_core::build_context::BuildContext;
    use teksilo_core::telemetry::IntentSource;
    use teksilo_core::widget::{LayoutContext, LayoutResponse, Widget};
    use teksilo_core::widget_id::WidgetId;
    use teksilo_core::widget_tree::WidgetTree;
    use teksilo_i18n::lit;

    // What choosing an entry writes, in the native bar and in-window.

    const CHOSEN: &str = "test.chosen";

    /// An application whose `CHOSEN` action records what `read` returns when
    /// the intent reaches it.
    struct App {
        read: Rc<dyn Fn() -> i64>,
        heard: Rc<RefCell<Vec<i64>>>,
    }

    impl std::fmt::Debug for App {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("App")
        }
    }

    impl Widget for App {
        fn build(&mut self, ctx: &mut BuildContext) -> Vec<WidgetId> {
            let read = self.read.clone();
            let heard = self.heard.clone();
            ctx.register_action_global(
                Action::new(CHOSEN).on_invoke(move |_, _| heard.borrow_mut().push(read())),
            );
            vec![]
        }

        fn layout_response(&self, proposal: SizeProposal, _ctx: &LayoutContext) -> LayoutResponse {
            proposal.resolve(0.0, 0.0).into()
        }
    }

    /// `entry` with `CHOSEN` as its intent and an action, both recording what
    /// `read` returns when they run, and the tree whose application handles
    /// the intent.
    struct Choice {
        tree: WidgetTree,
        entry: MenuEntry,
        /// What the entry's action read.
        acted: Rc<RefCell<Vec<i64>>>,
        /// What the intent's action read.
        heard: Rc<RefCell<Vec<i64>>>,
    }

    impl Choice {
        fn new(entry: MenuEntry, read: impl Fn() -> i64 + 'static) -> Self {
            let read: Rc<dyn Fn() -> i64> = Rc::new(read);
            let acted: Rc<RefCell<Vec<i64>>> = Rc::new(RefCell::new(Vec::new()));
            let heard: Rc<RefCell<Vec<i64>>> = Rc::new(RefCell::new(Vec::new()));
            let entry = entry.intent(CHOSEN).on_activate({
                let read = read.clone();
                let acted = acted.clone();
                move |_| acted.borrow_mut().push(read())
            });
            let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
            tree.add(App {
                read,
                heard: heard.clone(),
            });
            tree.layout(SizeProposal::exact(400.0, 300.0));
            Self {
                tree,
                entry,
                acted,
                heard,
            }
        }

        /// Choose the entry in the native menu bar: run its activation the way
        /// `teksilo-app`'s `native_menu_route::fire_native_menu_item` does
        /// when the window whose menu it is has the focus, the action
        /// anchored at the root and then the intent from focus.
        fn choose_natively(&mut self) {
            let activation = self.entry.native_activation();
            assert_eq!(
                activation.intent,
                Some(CHOSEN),
                "the activation carries the entry's intent"
            );
            self.tree
                .run_with_event_context(&mut teksilo_core::window::NoopWindowOps, |ctx| {
                    ctx.with_intent_source(IntentSource::Menu, |ctx| {
                        if let Some(action) = &activation.action {
                            action(ctx);
                        }
                        if let Some(name) = activation.intent {
                            ctx.send_intent_from_focus(Intent::new(name));
                        }
                    });
                });
        }

        /// Choose the entry in the in-window menu: click its row.
        fn choose_in_window(&mut self) {
            self.tree
                .add(MenuList::new().item(self.entry.to_menu_item(&RowOrigin::Window)));
            self.tree.layout(SizeProposal::exact(400.0, 300.0));
            let row = self.tree.find_by_label("Pages").expect("the entry's row");
            self.tree.click(row);
        }

        /// What the action and the intent each read, in that order.
        fn reads(&self) -> (Vec<i64>, Vec<i64>) {
            (self.acted.borrow().clone(), self.heard.borrow().clone())
        }
    }

    fn radio_choice(reflect: bool) -> (Choice, Signal<usize>) {
        let selected = Signal::new(0_usize);
        let entry = MenuEntry::new(lit!("Pages"));
        let entry = if reflect {
            entry.reflect_radio(1, selected.clone())
        } else {
            entry.radio(1, selected.clone())
        };
        let read = selected.clone();
        (Choice::new(entry, move || read.get() as i64), selected)
    }

    #[test]
    fn a_radio_chosen_natively_selects_its_value_before_the_action_and_intent_run() {
        let (mut choice, selected) = radio_choice(false);
        choice.choose_natively();
        assert_eq!(selected.get(), 1);
        assert_eq!(choice.reads(), (vec![1], vec![1]));
    }

    #[test]
    fn a_reflect_radio_chosen_natively_leaves_the_selection_to_its_owner() {
        let (mut choice, selected) = radio_choice(true);
        choice.choose_natively();
        assert_eq!(
            selected.get(),
            0,
            "reflect_radio must not write the selection"
        );
        assert_eq!(choice.reads(), (vec![0], vec![0]));
    }

    #[test]
    fn a_radio_chosen_in_window_selects_its_value_before_the_action_and_intent_run() {
        let (mut choice, selected) = radio_choice(false);
        choice.choose_in_window();
        assert_eq!(selected.get(), 1);
        assert_eq!(choice.reads(), (vec![1], vec![1]));
    }

    #[test]
    fn a_reflect_radio_chosen_in_window_leaves_the_selection_to_its_owner() {
        let (mut choice, selected) = radio_choice(true);
        choice.choose_in_window();
        assert_eq!(
            selected.get(),
            0,
            "reflect_radio must not write the selection"
        );
        assert_eq!(choice.reads(), (vec![0], vec![0]));
    }

    #[test]
    fn a_checkable_chosen_natively_flips_before_the_action_and_intent_run() {
        let state = Signal::new(false);
        let read = state.clone();
        let mut choice = Choice::new(
            MenuEntry::new(lit!("Pages")).checkable(state.clone()),
            move || read.get() as i64,
        );
        choice.choose_natively();
        assert!(state.get());
        assert_eq!(choice.reads(), (vec![1], vec![1]));
    }

    #[test]
    fn a_reflect_check_chosen_natively_leaves_the_state_to_its_owner() {
        let state = Signal::new(false);
        let read = state.clone();
        let mut choice = Choice::new(
            MenuEntry::new(lit!("Pages")).checked(state.clone()),
            move || read.get() as i64,
        );
        choice.choose_natively();
        assert!(!state.get(), "checked must not write the state");
        assert_eq!(choice.reads(), (vec![0], vec![0]));
    }

    #[test]
    fn a_tri_checkable_chosen_natively_moves_as_it_does_in_window() {
        let code = |s: CheckState| match s {
            CheckState::Unchecked => 0,
            CheckState::Checked => 1,
            CheckState::Indeterminate => 2,
        };
        for (from, to) in [
            (CheckState::Unchecked, CheckState::Checked),
            (CheckState::Checked, CheckState::Unchecked),
            (CheckState::Indeterminate, CheckState::Checked),
        ] {
            let state = Signal::new(from);
            let read = state.clone();
            let mut choice = Choice::new(
                MenuEntry::new(lit!("Pages")).tri_checkable(state.clone()),
                move || code(read.get()),
            );
            choice.choose_natively();
            assert_eq!(state.get(), to, "from {from:?}");
            assert_eq!(choice.reads(), (vec![code(to)], vec![code(to)]));
        }
    }

    #[test]
    fn a_plain_entry_chosen_natively_runs_its_action_and_intent_once() {
        let calls = Rc::new(Cell::new(0_i64));
        let read = calls.clone();
        let mut choice = Choice::new(MenuEntry::new(lit!("Pages")), move || {
            read.set(read.get() + 1);
            read.get()
        });
        choice.choose_natively();
        assert_eq!(choice.reads(), (vec![1], vec![2]));
        assert_eq!(calls.get(), 2);
    }

    #[test]
    fn menu_appends_nodes_and_bumps_version() {
        let model = MenuModel::new();
        let v0 = model.version().get();
        let model = model
            .menu(lit!("File"), |m| {
                m.item(MenuEntry::new(lit!("New"))).separator()
            })
            .standard(StandardMenuRole::Window);
        assert!(
            model.version().get() > v0,
            "structural change bumps version"
        );
        let nodes = model.nodes();
        assert_eq!(nodes.len(), 2);
        assert!(matches!(nodes[0], MenuNode::Submenu { .. }));
        let MenuNode::Standard(sm) = &nodes[1] else {
            panic!("expected standard menu");
        };
        assert_eq!(sm.role(), StandardMenuRole::Window);
    }

    #[test]
    fn each_entry_gets_a_unique_id() {
        let a = MenuEntry::new(lit!("A"));
        let b = MenuEntry::new(lit!("B"));
        assert_ne!(a.id(), b.id());
    }

    #[test]
    fn push_item_into_submenu_by_id_and_remove() {
        let recent = teksilo_core::MenuItemId::next();
        let model = MenuModel::new().menu_with_id(recent, lit!("File"), |m| m);
        let v0 = model.version().get();

        // Add into the addressed submenu.
        let doc = MenuEntry::new(lit!("doc.txt"));
        let doc_id = doc.id();
        assert!(model.push_item(recent, doc));
        assert!(model.version().get() > v0, "push bumps version");

        // It landed inside the File submenu.
        {
            let nodes = model.nodes();
            let MenuNode::Submenu { children, .. } = &nodes[0] else {
                panic!("expected submenu");
            };
            assert_eq!(children.len(), 1);
        }

        // Push to a non-existent submenu is a no-op (returns false).
        assert!(!model.push_item(teksilo_core::MenuItemId::next(), MenuEntry::new(lit!("x"))));

        // Remove the item by id.
        assert!(model.remove(doc_id));
        {
            let nodes = model.nodes();
            let MenuNode::Submenu { children, .. } = &nodes[0] else {
                panic!("expected submenu");
            };
            assert!(children.is_empty());
        }
        assert!(!model.remove(doc_id), "second remove is a no-op");
    }

    #[test]
    fn push_menu_and_modify_at_runtime() {
        let model = MenuModel::new();
        let id = model.push_menu(lit!("Edit"), |m| m.item(MenuEntry::new(lit!("Cut"))));
        assert_eq!(model.nodes().len(), 1);

        // Escape hatch: append a top-level separator-bearing menu via modify.
        model.modify(|nodes| {
            nodes.push(MenuNode::Separator);
        });
        assert_eq!(model.nodes().len(), 2);

        // The pushed menu is addressable.
        assert!(model.remove(id));
        assert_eq!(model.nodes().len(), 1);
    }

    #[test]
    fn submenu_nesting_is_preserved() {
        let model = MenuModel::new().menu(lit!("File"), |m| {
            m.submenu(lit!("Recent"), |s| s.item(MenuEntry::new(lit!("doc.txt"))))
        });
        let nodes = model.nodes();
        let MenuNode::Submenu { children, .. } = &nodes[0] else {
            panic!("expected submenu");
        };
        assert!(matches!(children[0], MenuNode::Submenu { .. }));
    }

    /// A row greys out while nothing takes its intent in the window exactly
    /// when it does in the native bar: when choosing it does nothing but
    /// send the intent. A two-way check or radio row writes its state, which
    /// the native bar folds into the row's action, so it never greys out in
    /// either.
    #[test]
    fn a_row_greys_out_in_the_window_exactly_when_it_does_natively() {
        let check = Signal::new(false);
        let tri = Signal::new(CheckState::Unchecked);
        let selected = Signal::new(0usize);
        let states = [
            ("plain", MenuItemState::Plain),
            ("two-way check", MenuItemState::Check(check.clone())),
            ("reflect check", MenuItemState::ReflectCheck(check.clone())),
            ("tri-state", MenuItemState::TriCheck(tri)),
            (
                "two-way radio",
                MenuItemState::Radio {
                    value: 1,
                    selected: selected.clone(),
                },
            ),
            (
                "reflect radio",
                MenuItemState::ReflectRadio { value: 1, selected },
            ),
        ];
        for (what, state) in states {
            for closure in [false, true] {
                let mut entry = MenuEntry::new(lit!("Row")).intent(CHOSEN);
                entry.state = state.clone();
                if closure {
                    entry = entry.on_activate(|_| {});
                }
                let in_window = entry.to_menu_item(&RowOrigin::Window).gated_by().is_some();
                let native = entry.native_activation();
                let natively = native.intent.is_some() && native.action.is_none() && !native.quits;
                assert_eq!(
                    in_window, natively,
                    "a {what} row, closure {closure}: in the window {in_window}, natively {natively}"
                );
            }
        }
    }

    /// A model that declares a second App menu is reported (in a debug build,
    /// by `warn_second_app_menu`): the macOS bar drops it silently.
    #[test]
    fn a_second_app_menu_is_reported() {
        let one = MenuModel::new()
            .standard_menu(StandardMenu::app())
            .standard_menu(StandardMenu::for_role(StandardMenuRole::Window));
        assert_eq!(one.second_app_menu_warning(), None);
        let two = one.standard_menu(StandardMenu::app());
        let warning = two.second_app_menu_warning().expect("reported");
        assert!(warning.contains("2 App menus"), "{warning}");
    }
}
