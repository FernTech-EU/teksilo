// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! Shared app state and the previewer's root widget.
//!
//! `AppState` is a `Clone` bundle of signals consumed by every pane.
//! `PreviewerRoot` is the actual composite widget that builds the
//! 4-way layout (toolbar over a 3-pane Splitter) inside its
//! `build()`.
//!
//! The bare minimum is the navigator widget list; the full 4-pane
//! layout is built incrementally on top.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use teksilo_i18n::lit;

use teksilo_canvas::{Rect, SizeProposal};
use teksilo_core::accessibility::AccessNodeBuilder;
use teksilo_core::build_context::BuildContext;
use teksilo_core::signal::Signal;
use teksilo_core::widget::{LayoutContext, Widget, WidgetPlacement};
use teksilo_core::widget_id::WidgetId;
use teksilo_preview::{KnobOverrides, KnobValues, PreviewVariant};
use teksilo_widgets::{
    Center, Expand, Orientation, PaneDescriptor, Splitter, SplitterModel, TextWidget, VStack,
};

use crate::canvas::PreviewCanvas;
use crate::inspector::build_inspector;
use crate::navigator::build_navigator;
use crate::toolbar::build_toolbar;

/// Background-mode selector for the canvas pane.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackgroundMode {
    /// Use `SurfaceRole::Sunken` from the canvas's own theme — deliberately
    /// not `Main`, so controls that themselves sit on `Main` stay visible
    /// against the backdrop.
    Themed,
    /// Use `SurfaceRole::Content` (sunken / inset look).
    ContentSurface,
    /// Use `SurfaceRole::Sunken` — flat sunken look.
    Sunken,
    /// A checkered transparency pattern (light + dark squares). Currently
    /// approximated with `SurfaceRole::Sunken` — the real pattern needs a
    /// custom paint and is deferred (see `PreviewCanvas::build_background`).
    Checkered,
}

impl BackgroundMode {
    pub const ALL: &'static [BackgroundMode] = &[
        BackgroundMode::Themed,
        BackgroundMode::ContentSurface,
        BackgroundMode::Sunken,
        BackgroundMode::Checkered,
    ];

    pub fn label(self) -> &'static str {
        match self {
            BackgroundMode::Themed => "Themed",
            BackgroundMode::ContentSurface => "Content",
            BackgroundMode::Sunken => "Sunken",
            BackgroundMode::Checkered => "Checkered",
        }
    }
}

/// Theme choice for the canvas sub-tree (separate from the previewer
/// chrome's theme so a buggy theme can't break the tool itself).
///
/// - `Native` — adopt the OS desktop's actual colour palette (KDE
///   Breeze, GNOME Adwaita, Cinnamon Mint-Y, etc.) by querying
///   `teksilo_platform::os_theme::query_os_theme_colors`. Same semantics
///   as the framework's `ThemeMode::Native`. Resolves at click-time;
///   clicking again re-queries.
/// - `Light` / `Dark` — the framework's built-in JetBrains Int UI
///   light/dark themes. Independent of the OS.
///
/// We deliberately do *not* expose a "follow OS light/dark
/// preference but stay on Int UI" option — that would coincide with
/// `Light`/`Dark` whenever the OS preference matched, producing two
/// buttons that look identical. The current three options each give
/// a distinct, predictable result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CanvasTheme {
    Native,
    Light,
    Dark,
}

impl CanvasTheme {
    pub const ALL: &'static [CanvasTheme] =
        &[CanvasTheme::Native, CanvasTheme::Light, CanvasTheme::Dark];

    pub fn label(self) -> &'static str {
        match self {
            CanvasTheme::Native => "Native",
            CanvasTheme::Light => "Light",
            CanvasTheme::Dark => "Dark",
        }
    }

    /// Resolve to a concrete theme at `density`.
    ///
    /// Every path that hands a theme to the tree goes through here, because a
    /// theme carries the density: resolving one without it — as the theme
    /// pickers used to — silently drops the previewer back to `Compact` on the
    /// next theme click.
    pub fn theme_at(self, density: teksilo_tokens::TargetDensity) -> teksilo_core::Theme {
        self.resolve(density).with_density(density)
    }

    /// Resolve to a concrete theme, before `density` is applied. For
    /// `Native`, builds a theme that *adopts* the OS palette rather than
    /// picking between Teksilo's built-in Int UI light/dark, which is what
    /// gives a visibly distinct result from clicking Light/Dark on most
    /// desktops. It goes through the framework's one Native-mode resolution,
    /// with no app factory, asking at `density`.
    fn resolve(self, density: teksilo_tokens::TargetDensity) -> teksilo_core::Theme {
        match self {
            CanvasTheme::Native => {
                native_canvas_theme(&teksilo_platform::os_theme::query_native_desktop(), density)
            }
            CanvasTheme::Light => teksilo_core::presets::intui::light(),
            CanvasTheme::Dark => teksilo_core::presets::intui::dark(),
        }
    }
}

/// The `Native` canvas theme over `desktop`: dark exactly when the desktop
/// states a dark preference, with no id or density applied.
fn native_canvas_theme(
    desktop: &teksilo_platform::os_theme::NativeDesktop,
    density: teksilo_tokens::TargetDensity,
) -> teksilo_core::Theme {
    teksilo_app::resolve_native_theme(
        None,
        &teksilo_app::NativeThemeRequest::new(desktop, desktop.os.color_scheme.is_dark(), density),
    )
}

/// Cache key — `(widget_id, variant_name)`.
pub type CacheKey = (&'static str, &'static str);

/// Shared state passed to each pane. Cheap `Clone` — every field is a
/// signal or `Rc`-backed.
#[derive(Clone)]
pub struct AppState {
    pub selected_widget: Signal<Option<&'static str>>,
    pub selected_variant: Signal<Option<&'static str>>,

    /// Per-(widget, variant) cache of `KnobValues`. Lazily populated;
    /// reused across navigations so user knob edits persist.
    pub knobs_cache: Rc<RefCell<HashMap<CacheKey, KnobValues>>>,

    /// Bumped to force the canvas to rebuild — used by "Reset" and by
    /// any operation that swaps the cached `KnobValues` out from under
    /// the canvas.
    pub canvas_rebuild_tick: Signal<u64>,

    pub canvas_theme: Signal<CanvasTheme>,
    pub canvas_locale: Signal<Option<String>>,
    /// The input density the whole previewer is projected onto.
    ///
    /// Bound by [`PreviewerRoot`] at
    /// [`BindingLevel::Rebuild`](teksilo_core::binding::BindingLevel::Rebuild): a density
    /// decides dimensions inside `build()` (a `MinSize` wrapper, a recipe's
    /// metrics), so a relayout cannot re-bake them. The toolbar's switcher sets
    /// this **and** hands the tree the re-projected theme; the two together are
    /// what `WidgetTree::set_input_density` does in one call for a host that
    /// can reach the tree.
    pub density: Signal<teksilo_tokens::TargetDensity>,
    /// Canvas zoom, in percent. Drives a content transform on the stage, so it
    /// magnifies what is painted without changing what is laid out — a preview
    /// zoomed to 200 % still reports the size the widget really is.
    pub zoom_percent: Signal<f32>,
    pub background_mode: Signal<BackgroundMode>,

    /// Navigator filter text.
    pub navigator_filter: Signal<String>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            selected_widget: Signal::new(None),
            selected_variant: Signal::new(None),
            knobs_cache: Rc::new(RefCell::new(HashMap::new())),
            canvas_rebuild_tick: Signal::new(0),
            // Default to "Native" so the previewer adopts the OS
            // desktop palette at startup (KDE Breeze, GNOME Adwaita,
            // etc.). `run_previewer` calls
            // `CanvasTheme::Native.theme_at(density)` to resolve the initial
            // concrete `Theme` so chrome, canvas, and the highlighted
            // toolbar button all agree on frame 1.
            canvas_theme: Signal::new(CanvasTheme::Native),
            canvas_locale: Signal::new(None),
            density: Signal::new(teksilo_tokens::TargetDensity::Compact),
            zoom_percent: Signal::new(100.0),
            background_mode: Signal::new(BackgroundMode::Themed),
            navigator_filter: Signal::new(String::new()),
        }
    }

    /// Look up or create the `KnobValues` for `(widget_id, variant_name)`.
    pub fn knobs_for(&self, widget_id: &'static str, variant_name: &'static str) -> KnobValues {
        let key = (widget_id, variant_name);
        if let Some(values) = self.knobs_cache.borrow().get(&key) {
            return values.clone();
        }
        let entry = match teksilo_preview::find_by_id(widget_id) {
            Some(e) => e,
            None => panic!(
                "AppState::knobs_for: no entry registered with id '{}'",
                widget_id
            ),
        };
        let spec = entry.knobs();
        let overrides = entry
            .variants()
            .into_iter()
            .find_map(|v| match v {
                PreviewVariant::Knobs { name, overrides } if name == variant_name => {
                    Some(overrides)
                }
                _ => None,
            })
            .unwrap_or_else(KnobOverrides::new);
        let values = KnobValues::from_spec(&spec, Some(&overrides));
        self.knobs_cache.borrow_mut().insert(key, values.clone());
        values
    }

    /// Drop the cache entry for `(widget_id, variant_name)` and force
    /// the canvas to rebuild — used by the inspector's "Reset" button.
    pub fn reset_knobs(&self, widget_id: &'static str, variant_name: &'static str) {
        self.knobs_cache
            .borrow_mut()
            .remove(&(widget_id, variant_name));
        let v = self.canvas_rebuild_tick.get();
        self.canvas_rebuild_tick.set(v.wrapping_add(1));
    }

    /// Select the first entry the navigator lists (the first group by name,
    /// then the first display name in it: [`teksilo_preview::entries_by_group`])
    /// and its first variant. Used at startup when no `--widget` was
    /// supplied on the CLI. Not the registry's iteration order, which
    /// follows link order and so moves whenever the catalog's crates do.
    pub fn select_first_registered(&self) {
        let first = teksilo_preview::entries_by_group()
            .into_iter()
            .find_map(|(_, entries)| entries.into_iter().next());
        if let Some(entry) = first {
            self.selected_widget.set(Some(entry.id()));
            if let Some(first_variant) = entry.variants().first() {
                self.selected_variant.set(Some(first_variant.name()));
            }
        }
    }

    /// Select a specific widget (and its first variant if no
    /// variant is currently active for that widget).
    pub fn select_widget(&self, widget_id: &'static str) {
        if self.selected_widget.get() == Some(widget_id) {
            return;
        }
        self.selected_widget.set(Some(widget_id));
        let entry = teksilo_preview::find_by_id(widget_id).expect("entry exists");
        if let Some(first) = entry.variants().first() {
            self.selected_variant.set(Some(first.name()));
        } else {
            self.selected_variant.set(None);
        }
    }

    pub fn select_variant(&self, variant_name: &'static str) {
        self.selected_variant.set(Some(variant_name));
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}

/// Top-level previewer composite. Holds the [`AppState`] and builds
/// the toolbar + 3-pane Splitter layout.
pub struct PreviewerRoot {
    state: Option<AppState>,
    initial_widget: Option<String>,
    initial_variant: Option<String>,
    initial_density: teksilo_tokens::TargetDensity,
    root_id: Option<WidgetId>,
}

impl PreviewerRoot {
    pub fn new(initial_widget: Option<String>, initial_variant: Option<String>) -> Self {
        Self {
            state: None,
            initial_widget,
            initial_variant,
            initial_density: teksilo_tokens::TargetDensity::Compact,
            root_id: None,
        }
    }

    /// Seed the density the first build runs at (the `--density` flag).
    pub fn with_density(mut self, density: teksilo_tokens::TargetDensity) -> Self {
        self.initial_density = density;
        self
    }

    /// The shared state, once `build` has created it. `None` before the first
    /// build.
    ///
    /// Test-only: the root is reached through `Widget::as_any` by the headless
    /// tests, and nothing in the running previewer asks (each pane is handed the
    /// state directly at build time).
    #[cfg(test)]
    pub fn state(&self) -> Option<&AppState> {
        self.state.as_ref()
    }

    fn resolve_initial_widget(&self) -> Option<&'static str> {
        let id = self.initial_widget.as_deref()?;
        teksilo_preview::find_by_id(id).map(|e| e.id())
    }

    fn resolve_initial_variant(&self, widget_id: &'static str) -> Option<&'static str> {
        let want = self.initial_variant.as_deref()?;
        let entry = teksilo_preview::find_by_id(widget_id)?;
        entry
            .variants()
            .into_iter()
            .find(|v| v.name() == want)
            .map(|v| v.name())
    }
}

impl std::fmt::Debug for PreviewerRoot {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PreviewerRoot")
            .field("initial_widget", &self.initial_widget)
            .field("initial_variant", &self.initial_variant)
            .finish()
    }
}

impl Widget for PreviewerRoot {
    fn build(&mut self, ctx: &mut BuildContext) -> Vec<WidgetId> {
        let first_build = self.state.is_none();
        let state = self.state.get_or_insert_with(AppState::new).clone();
        if first_build {
            state.density.set(self.initial_density);
        }

        // A density switch has to REBUILD: every dimension it moves is decided
        // in a `build()` — a `MinSize` wrapper, a recipe's metrics, how many
        // items a toolbar fits — and marking layout cannot re-bake those. This
        // is `WidgetTree::set_input_density`'s own rule, applied from the one
        // place an app can apply it: its own root.
        state.density.bind_to(
            ctx.self_id(),
            ctx.binding_registry(),
            teksilo_core::binding::BindingLevel::Rebuild,
        );

        // Initial selection — only on first build, never overwrite an
        // existing selection on rebuild.
        if state.selected_widget.get().is_none() {
            if let Some(widget_id) = self.resolve_initial_widget() {
                state.selected_widget.set(Some(widget_id));
                let variant = self.resolve_initial_variant(widget_id).or_else(|| {
                    teksilo_preview::find_by_id(widget_id)
                        .and_then(|e| e.variants().first().map(|v| v.name()))
                });
                state.selected_variant.set(variant);
            } else {
                state.select_first_registered();
            }
        }

        // If no widget at all is registered, render an empty-state
        // message so the previewer is still launchable in the
        // pre-vertical-slice scaffold.
        if teksilo_preview::iter_entries().next().is_none() {
            let empty = ctx.add(
                Center::new().child(
                    TextWidget::new(lit!(
                        "No widget catalog entries registered.\n\
                         Add `WidgetCatalog` impls and link with the `preview` feature."
                    ))
                    .style(teksilo_tokens::TextStyleRole::Body)
                    .color(teksilo_tokens::TextRole::Secondary),
                ),
            );
            self.root_id = Some(empty);
            return vec![empty];
        }

        let toolbar = build_toolbar(ctx, &state);
        let navigator = build_navigator(ctx, &state);
        let canvas = ctx.add(PreviewCanvas::new(state.clone()));
        let inspector = build_inspector(ctx, &state);

        // Three-pane split: navigator | canvas | inspector. The canvas
        // (stretch 1) absorbs window-resize slack; the side panes keep
        // their pixel widths.
        let layout = SplitterModel::from_panes(
            vec![
                PaneDescriptor::new()
                    .size(260.0)
                    .min_size(180.0)
                    .stretch(0.0),
                PaneDescriptor::new().min_size(360.0).stretch(1.0),
                PaneDescriptor::new()
                    .size(320.0)
                    .min_size(260.0)
                    .stretch(0.0),
            ],
            Orientation::Horizontal,
        );
        let outer_split_id = ctx.add(
            Splitter::new(layout)
                .pane(navigator)
                .pane(canvas)
                .pane(inspector),
        );

        // Wrap the split in `Expand::vertical()` so the
        // VStack gives it all remaining vertical space below the
        // toolbar — without this the split collapses to its minimum
        // and the whole previewer renders in <360 px height.
        let outer_split_expanded = ctx.add(Expand::vertical().child(outer_split_id));

        let root = VStack::new().child(toolbar).child(outer_split_expanded);
        let root_id = ctx.add(root);
        self.root_id = Some(root_id);
        vec![root_id]
    }

    fn layout_response(
        &self,
        proposal: SizeProposal,
        ctx: &LayoutContext,
    ) -> teksilo_core::widget::LayoutResponse {
        match self.root_id {
            Some(id) => ctx
                .child_size(id, proposal)
                .unwrap_or_else(|| proposal.resolve(0.0, 0.0)),
            None => proposal.resolve(0.0, 0.0),
        }
        .into()
    }

    fn place_children(
        &self,
        bounds: Rect,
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
        match self.root_id {
            Some(id) => vec![id],
            None => Vec::new(),
        }
    }

    fn as_any(&self) -> Option<&dyn std::any::Any> {
        Some(self)
    }

    fn accessibility(&self, builder: &mut AccessNodeBuilder) {
        builder.set_role(teksilo_core::accesskit::Role::Window);
        builder.set_name("Teksilo Widget Previewer");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use teksilo_platform::os_theme::NativeDesktop;
    use teksilo_preview::{KnobValues, PreviewVariant, WidgetCatalog, register_widget_catalog};

    /// Two entries in a group whose name sorts before every real group (a
    /// leading space), registered with the navigator's first entry last.
    #[derive(Debug)]
    struct SecondEntry;
    #[derive(Debug)]
    struct FirstEntry;

    impl WidgetCatalog for SecondEntry {
        fn id() -> &'static str {
            "app_state_test_second"
        }
        fn group() -> &'static str {
            " app state test"
        }
        fn display_name() -> &'static str {
            "Same name"
        }
        fn variants() -> Vec<PreviewVariant> {
            vec![PreviewVariant::defaults("second-variant")]
        }
        fn build(_variant: &str, _knobs: &KnobValues) -> Box<dyn teksilo_core::widget::Widget> {
            Box::new(teksilo_widgets::Spacer::new())
        }
    }
    register_widget_catalog!(SecondEntry);

    impl WidgetCatalog for FirstEntry {
        fn id() -> &'static str {
            "app_state_test_first"
        }
        fn group() -> &'static str {
            " app state test"
        }
        fn display_name() -> &'static str {
            "Same name"
        }
        fn variants() -> Vec<PreviewVariant> {
            vec![
                PreviewVariant::defaults("first-variant"),
                PreviewVariant::defaults("other-variant"),
            ]
        }
        fn build(_variant: &str, _knobs: &KnobValues) -> Box<dyn teksilo_core::widget::Widget> {
            Box::new(teksilo_widgets::Spacer::new())
        }
    }
    register_widget_catalog!(FirstEntry);

    /// The startup selection is the navigator's first row, whatever order
    /// the registry iterates in: the smallest group, then the smallest
    /// display name, then the smallest id.
    #[test]
    fn the_first_registered_selection_is_the_navigators_first_row() {
        let navigator_first = teksilo_preview::entries_by_group()
            .into_iter()
            .flat_map(|(_, entries)| entries)
            .next()
            .expect("the test entries are registered");
        let smallest = teksilo_preview::iter_entries()
            .min_by_key(|e| (e.group(), e.display_name(), e.id()))
            .unwrap();
        assert_eq!(navigator_first.id(), smallest.id());
        assert_eq!(navigator_first.id(), "app_state_test_first");

        let state = AppState::new();
        state.select_first_registered();
        assert_eq!(state.selected_widget.get(), Some("app_state_test_first"));
        assert_eq!(state.selected_variant.get(), Some("first-variant"));
    }
    use teksilo_tokens::{Color, ColorSchemePreference, ColorTokens, OsThemeColors, TargetDensity};

    /// `CanvasTheme::Native` as it was resolved before the framework's
    /// Native-mode resolution existed.
    fn old_native(os: &OsThemeColors) -> teksilo_core::Theme {
        let base = if os.color_scheme.is_dark() {
            teksilo_core::presets::intui::dark()
        } else {
            teksilo_core::presets::intui::light()
        };
        teksilo_core::Theme {
            colors: ColorTokens::from_os_colors(os),
            ..base
        }
    }

    #[test]
    fn the_native_canvas_theme_resolves_as_before() {
        for scheme in [
            ColorSchemePreference::Light,
            ColorSchemePreference::Dark,
            ColorSchemePreference::NoPreference,
        ] {
            let bare = OsThemeColors::new(scheme);
            let mut legacy = OsThemeColors::new(scheme);
            legacy.accent = Some(Color::from_rgb(0.24, 0.68, 0.91));
            legacy.window_bg = Some(Color::from_rgb(0.94, 0.94, 0.95));
            legacy.window_fg = Some(Color::from_rgb(0.14, 0.15, 0.16));
            legacy.selection_bg = Some(Color::from_rgb(0.24, 0.68, 0.91));
            let mut full = legacy.clone();
            full.view_bg = Some(Color::WHITE);
            full.view_fg = Some(Color::from_rgb(0.12, 0.12, 0.12));
            full.link = Some(Color::from_rgb(0.16, 0.5, 0.73));
            full.error = Some(Color::from_rgb(0.85, 0.27, 0.33));
            full.focus = Some(Color::from_rgb(0.24, 0.68, 0.91));

            for os in [bare, legacy, full] {
                let desktop = NativeDesktop::new(os.clone());
                for density in [
                    TargetDensity::Compact,
                    TargetDensity::Comfortable,
                    TargetDensity::Touch,
                ] {
                    let new = native_canvas_theme(&desktop, density).with_density(density);
                    let old = old_native(&os).with_density(density);
                    assert_eq!(new.id, old.id, "{os:?} at {density:?}: id");
                    assert_eq!(new.colors, old.colors, "{os:?} at {density:?}: colours");
                    assert_eq!(new, old, "{os:?} at {density:?}");
                }
                assert_eq!(
                    native_canvas_theme(&desktop, TargetDensity::default()),
                    old_native(&os),
                    "{os:?}"
                );
            }
        }
    }
}
