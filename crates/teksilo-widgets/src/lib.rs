#![allow(
// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

    clippy::type_complexity,
    clippy::too_many_arguments,
    clippy::collapsible_if,
    clippy::manual_find,
    clippy::redundant_guards,
    clippy::needless_range_loop,
    clippy::explicit_counter_loop,
    clippy::if_same_then_else,
    dead_code
)]

// The modules of `teksilo-widgets-base`, at their paths of before the split.
// `doc(inline)` renders them under `teksilo_widgets` rather than as links to
// the member crate.
#[doc(inline)]
pub use teksilo_widgets_base::{
    accordion, animations, card, focus_scope, keystroke_format, menu, menu_item, menu_list,
    overlay_trigger, panel, popover_surface, scroll_area, scroll_bar, shadow, text_base_direction,
    tooltip,
};
// The modules of `teksilo-widgets-editors`, at their paths of before the split.
#[doc(inline)]
pub use teksilo_widgets_editors::{code_editor, editor_shortcuts, rich_text};
// The modules of `teksilo-widgets-controls`, at their paths of before the split.
#[doc(inline)]
pub use teksilo_widgets_controls::{
    avatar, badge, banner, breadcrumb, button, checkbox, command_link_button, drop_target,
    drop_zone, icon_button, link, popover_widget, progress_bar, radio_button, radio_group,
    radio_tile, radio_tile_group, segmented_control, slider, spinner, split_button, toggle,
};
// The modules of `teksilo-widgets-fields`, at their paths of before the split.
#[doc(inline)]
pub use teksilo_widgets_fields::{
    file_picker_field, password_field, search_field, spin_box, text_input, text_scale_control,
};
// The modules of `teksilo-widgets-pickers`, at their paths of before the split.
#[doc(inline)]
pub use teksilo_widgets_pickers::{
    calendar, color_edit, color_picker, date_edit, date_range_edit, date_time_edit,
    hex_color_input, time_edit,
};
// The modules of `teksilo-widgets-collections`, at their paths of before the
// split.
#[doc(inline)]
pub use teksilo_widgets_collections::{
    combo_box, font_picker, grid_view, list_view, repeater, standard_item, table_view,
    tree_table_view, tree_view,
};
// The modules of `teksilo-widgets-containers`, at their paths of before the
// split.
#[doc(inline)]
pub use teksilo_widgets_containers::{
    docking, group_box, group_header, menu_bar, splitter, status_bar, tab_widget, title_bar,
    tool_box, toolbar,
};
// The modules of `teksilo-widgets-dialogs`, at their paths of before the split.
#[cfg(feature = "telemetry")]
#[doc(inline)]
pub use teksilo_widgets_dialogs::privacy_settings;
#[doc(inline)]
pub use teksilo_widgets_dialogs::{
    command_palette, dialog, input_dialog, language_switcher, message_box, notification,
    shortcut_settings, snackbar, stepper, theme_switcher, toast,
};

#[cfg(test)]
pub(crate) mod a11y_container_naming;
#[cfg(test)]
mod a11y_field_errors;
#[cfg(test)]
mod a11y_form_naming;
pub(crate) mod a11y_label_invariant;
pub(crate) mod a11y_reachability;
pub mod common;
pub use teksilo_widgets_collections::{
    ActivateOn, Activation, DragTransferMode, RowDragData, RowKeyboard, ViewId,
};
// The Option rule for single-key commands, for the sibling widget crates.
/// When an exporting drag is handed to the platform; see `export_os_handoff` on the data views.
pub use teksilo_core::OsHandoff;
#[doc(hidden)]
pub use teksilo_widgets_base::common::range_nav::option_blocks_key;
pub mod primitives;
pub mod styles;

#[cfg(feature = "preview")]
mod doc_snippets;
#[cfg(feature = "preview")]
mod preview_catalog;

/// Keeps every widget crate's catalog entries and documentation snippets in
/// the binary that calls it. They are registered through `inventory`, whose
/// submissions nothing else references, so without this a linker may leave
/// out a crate's catalog: the previewer and `export_doc_images` call it before
/// they read the registry. Does nothing without the `preview` feature.
///
/// Not part of the API: `teksilo-preview-ui` calls it.
#[doc(hidden)]
pub fn link_preview_catalog() {
    #[cfg(feature = "preview")]
    {
        teksilo_widgets_base::preview_catalog::__preview_anchor();
        teksilo_widgets_controls::preview_catalog::__preview_anchor();
        teksilo_widgets_fields::preview_catalog::__preview_anchor();
        teksilo_widgets_pickers::preview_catalog::__preview_anchor();
        teksilo_widgets_collections::preview_catalog::__preview_anchor();
        teksilo_widgets_containers::preview_catalog::__preview_anchor();
        teksilo_widgets_dialogs::preview_catalog::__preview_anchor();
        doc_snippets::__preview_anchor();
    }
}

// `doc(no_inline)` on the flat names of items defined in teksilo-widgets-base,
// teksilo-widgets-text, teksilo-widgets-editors, teksilo-widgets-controls,
// teksilo-widgets-fields, teksilo-widgets-pickers, teksilo-widgets-collections,
// teksilo-widgets-containers and teksilo-widgets-dialogs:
// rustdoc would otherwise give each a page of its own here, since it inlines
// an item of another crate, where before the split they were listed as
// re-exports of their module's page, which `doc(inline)` above keeps here.
#[doc(no_inline)]
pub use tooltip::TooltipWidget;

#[doc(no_inline)]
pub use accordion::{Accordion, AccordionOrientation};
#[doc(no_inline)]
pub use animations::{
    Blur, Collapse, Crossfade, Cycle, Fade, Pulse, Rotate, Scale, ScaleOrigin, Shake, Slide,
    SlideEdge, SmoothSize, SmoothSizeAxes, Unroll, UnrollFrom,
};
#[doc(no_inline)]
pub use avatar::Avatar;
pub use avatar::{AvatarCorner, AvatarPresence, AvatarShape, AvatarSize};
#[doc(no_inline)]
pub use badge::Badge;
#[doc(no_inline)]
pub use banner::Banner;
pub use banner::BannerSeverity;
#[doc(no_inline)]
pub use breadcrumb::{Breadcrumb, BreadcrumbItem};
pub use button::ButtonVariant;
#[doc(no_inline)]
pub use button::{Button, IconLocation};
#[doc(no_inline)]
pub use calendar::{Calendar, DateRange, WeekNumberDisplay};
#[doc(no_inline)]
pub use card::Card;
#[doc(no_inline)]
pub use checkbox::Checkbox;
#[doc(no_inline)]
pub use code_editor::{
    BracketPair, COMMON_BRACKETS, CodeConfig, CodeEditor, CodeEditorHandle, CompletionContext,
    CompletionItem, CompletionKind, IndentStyle, LogView, LogViewHandle, PlainTextEditor, TabKey,
};
#[doc(no_inline)]
pub use color_edit::ColorEdit;
pub use color_picker::ColorPickerLayout;
#[doc(no_inline)]
pub use color_picker::{ColorPicker, ColorSwatch, DEFAULT_SWATCHES};
#[doc(no_inline)]
pub use combo_box::ComboBox;
#[doc(no_inline)]
pub use command_link_button::CommandLinkButton;
#[doc(no_inline)]
pub use command_palette::{CommandPalette, PaletteCommand};
pub use common::scroll::OverscrollBehavior;
#[doc(no_inline)]
pub use common::standard_edit::localize_standard_shortcuts;
#[doc(no_inline)]
pub use editor_shortcuts::{CodeShortcut, FormatShortcut};
// `WidthPolicy` rides along because it is a configuration knob the caller
// names at the call site (`.width_policy(WidthPolicy::Fill)`), shared by
// `DateEdit` / `TimeEdit` / `DateRangeEdit` / `DateTimeEdit`. `spin_box`
// declares a same-named enum that is deliberately NOT re-exported here:
// its own docs call it storage rather than a public configuration API
// (a `SpinBox` is sized with `.width()` / `.width_chars()` / `.fill_width()`,
// never by naming the enum), so the flat name can belong to this one
// without ambiguity.
#[doc(no_inline)]
pub use date_edit::{DateEdit, WidthPolicy};
#[doc(no_inline)]
pub use date_range_edit::DateRangeEdit;
#[doc(no_inline)]
pub use date_time_edit::DateTimeEdit;
#[doc(no_inline)]
pub use dialog::{Dialog, DialogContent};
#[doc(no_inline)]
pub use dialog::{ModalContainer, ModalScrim};
#[doc(no_inline)]
pub use docking::{
    CornerOwners, DockAction, DockActionId, DockActionPlacement, DockCorner, DockLayoutState,
    DockOpenLocation, DockOpenMode, DockPolicy, DockRail, DockRailItemSize, DockRailSlot, DockSide,
    DockTabDisplay, DockTabId, DockWidget, DockWidgetId, DockingLayout, DockingModel,
    TabPresentation,
};
#[doc(no_inline)]
pub use drop_target::{DropRegionSpec, DropTarget};
#[doc(no_inline)]
pub use drop_zone::DropZone;
#[doc(no_inline)]
pub use file_picker_field::{FilePickerField, FilePickerKind};
#[doc(no_inline)]
pub use focus_scope::FocusScope;
#[doc(no_inline)]
pub use font_picker::{FontMeta, FontPicker, FontPreviewMode, FontSpacingFilter};
pub use teksilo_core::styles::{
    DropRegion, DropRegionSet, DropTargetDragState, DropTargetStyle, DropTargetStyleConfig,
    DropTargetVariant, RadioTileStyle, RadioTileStyleConfig, RadioTileVariant,
    SharedDropTargetStyle, SharedRadioTileStyle, TabIndicatorPosition,
};
pub use teksilo_widgets_text::EditSource;
// Density helpers live in teksilo-core (so teksilo-terminal / teksilo-webview /
// teksilo-scene reach them without a widgets dep); re-exported here because
// widget authors are their main caller. See `docs/density-and-targets.md`.
pub use teksilo_core::styles::density::{self, density_min_size, dp, spacing};
pub use teksilo_data::CheckState;
// Re-export the policy enum alongside the widget so consumers need a single
// `use teksilo::widgets::{FocusScope, TraversalScopePolicy}`.
#[doc(no_inline)]
pub use grid_view::{
    GridSectionProvider, GridSizing, GridTabTraversal, GridView, GridViewHandle, GroupingSections,
    ScrollAnchor, SectionProvider, TileContext, grouping_sections,
};
#[doc(no_inline)]
pub use group_box::GroupBox;
#[doc(no_inline)]
pub use group_header::GroupHeader;
#[doc(no_inline)]
pub use hex_color_input::HexColorInput;
pub use icon_button::IconButtonSize;
#[doc(no_inline)]
pub use icon_button::{BuiltInIcons, IconButton};
#[doc(no_inline)]
pub use input_dialog::InputDialog;
#[doc(no_inline)]
pub use language_switcher::LanguageSwitcher;
#[doc(no_inline)]
pub use link::Link;
#[doc(no_inline)]
pub use list_view::{ListView, ListViewHandle};
pub use menu::StandardMenuRole;
#[doc(no_inline)]
pub use menu::{
    ApplicationMenuExt, MenuEntry, MenuItemState, MenuItems, MenuModel, MenuNode, NativeMenuMode,
    StandardMenu,
};
#[doc(no_inline)]
pub use menu_bar::{CollapsePolicy, MenuBar};
#[doc(no_inline)]
pub use menu_item::MenuItem;
#[doc(no_inline)]
pub use menu_list::{MenuList, MenuSeparator};
#[doc(no_inline)]
pub use message_box::{
    ButtonRole, EventContextMessageBoxExt, MessageBox, MessageBoxButton, MessageBoxButtons,
    MessageBoxDismissal, MessageBoxResult, MessageBoxSeverity, StandardButton,
};
#[doc(no_inline)]
pub use notification::{
    ARCHIVE_FILE_NAME, ArchivedAction, ArchivedActionStyle, DEFAULT_ARCHIVE_LIMIT,
    NotificationArchive, NotificationArchiveModel, NotificationCenterButton, NotificationEntry,
    NotificationLog, NotificationLogDialog, NotificationUpdate, UPDATE_HISTORY_LIMIT,
};
#[doc(no_inline)]
pub use overlay_trigger::OverlayTrigger;
#[doc(no_inline)]
pub use panel::Panel;
#[doc(no_inline)]
pub use password_field::{AtRevealPolicy, EchoMode};
#[doc(no_inline)]
pub use password_field::{PasswordField, RevealMode};
#[doc(no_inline)]
pub use popover_surface::PopoverSurface;
#[doc(no_inline)]
pub use popover_widget::{
    PopoverButton, PopoverCustom, PopoverIconButton, PopoverTrigger, PopoverWidget,
};
pub use primitives::ImageFit;
pub use primitives::live_image::{
    ImageGeometry, ImageOrientation, LiveImageDiffWriter, LiveImageSource, LiveImageStats,
    LiveImageStatus, LiveImageWriter, LivePixelFormat, PixelRect, ScalingFilter,
};
#[doc(no_inline)]
pub use primitives::live_image::{LiveImage, LiveImageHandle, LiveImageSizing};
#[doc(no_inline)]
pub use primitives::text_input_field::{InputPurpose, ValidationFeedback, ValidationOutcome};
#[doc(no_inline)]
pub use primitives::{
    Anchor, AnchorItem, AnchorLayer, AnchorOutside, AnchorPlacement, AspectRatio, Center,
    ColumnFlow, DeadZone, Divider, Expand, FixedSize, FormLayout, Grid, HStack, IconThemeService,
    IconWidget, ImageWidget, MasonryLayout, MaxSize, MinSize, Padding, RectWidget, Shrinkable,
    Spacer, Switcher, TextWidget, TrackSize, VStack, Wrap, ZStack,
};
#[doc(no_inline)]
pub use primitives::{TextFieldHandle, TextInputField};
#[cfg(feature = "telemetry")]
#[doc(no_inline)]
pub use privacy_settings::PrivacySettings;
#[doc(no_inline)]
pub use progress_bar::ProgressBar;
#[doc(no_inline)]
pub use radio_button::RadioButton;
#[doc(no_inline)]
pub use radio_group::RadioGroup;
#[doc(no_inline)]
pub use radio_tile::{RadioTile, RadioTileIndicatorSide};
#[doc(no_inline)]
pub use radio_tile_group::{RadioTileGroup, TileLayout};
#[doc(no_inline)]
pub use repeater::Repeater;
#[doc(no_inline)]
pub use scroll_area::{ScrollArea, ScrollBarMode, ScrollBarPolicy};
#[doc(no_inline)]
pub use scroll_bar::ScrollBar;
pub use scroll_bar::ScrollBarOrientation;
#[doc(no_inline)]
pub use search_field::SearchField;
#[doc(no_inline)]
pub use segmented_control::{
    Segment, SegmentDisplay, SegmentId, SegmentOverflow, SegmentSizing, SegmentedControl,
};
#[doc(no_inline)]
pub use shortcut_settings::ShortcutSettings;
#[doc(no_inline)]
pub use slider::{Slider, SliderValueTooltipPlacement};
#[doc(no_inline)]
pub use snackbar::Snackbar;
pub use spin_box::ButtonLayout as SpinButtonLayout;
#[doc(no_inline)]
pub use spin_box::{SpinBox, SpinValue, StepType, WheelMode, WrapMode};
#[doc(no_inline)]
pub use spinner::Spinner;
#[doc(no_inline)]
pub use split_button::SplitButton;
#[doc(no_inline)]
pub use splitter::{
    PaneDescriptor, PaneSnapshot, PaneState, Splitter, SplitterModel, SplitterState,
};
pub use teksilo_core::focus::TraversalScopePolicy;
// `Splitter`'s public API takes an `Orientation`; re-export it so callers
// don't need a separate `teksilo_tokens` import.
#[doc(no_inline)]
pub use standard_item::{StandardListItem, StandardTreeItem};
#[doc(no_inline)]
pub use status_bar::StatusBar;
#[doc(no_inline)]
pub use stepper::{
    ChromePosition, Step, StepStatus, Stepper, StepperController, StepperOrientation, Wizard,
};
#[doc(no_inline)]
pub use tab_widget::{
    ContextMenuFactory, IconFactory as TabIconFactory, STATIC_KIND, StaticContentFactory, TabBar,
    TabBarOrientation, TabBarVisibility, TabDelegate, TabDisplayMode, TabHandle, TabId, TabInfo,
    TabOverflowButton, TabSizing, TabWidget,
};
pub use table_view::SortDirection;
#[doc(no_inline)]
pub use table_view::{
    Alignment as TableAlignment, CellContext, CellSelectionModel, Column, ColumnContext,
    ColumnResizePolicy, ColumnSpec, ColumnWidth, EditTriggers, GridLines, PinnedSide, TabTraversal,
    TableHeader, TableSelectionMode, TableView, TableViewHandle, TruncationPolicy,
};
pub use teksilo_tokens::Orientation;
pub use teksilo_widgets_collections::{TreeRow, TreeRowMeta};
#[doc(no_inline)]
pub use text_base_direction::TextBaseDirection;
#[doc(no_inline)]
pub use text_input::{TextInput, ValidationState};
#[doc(no_inline)]
pub use text_scale_control::TextScaleControl;
#[doc(no_inline)]
pub use theme_switcher::ThemeSwitcher;
#[doc(no_inline)]
pub use time_edit::{SecondsMode, TimeEdit, TimeFormat};
#[doc(no_inline)]
pub use title_bar::{DragRegion, ResizeStrip, TitleBar, WindowControls, WindowFrame};
#[doc(no_inline)]
pub use toast::{
    EventContextToastExt, Toast, ToastAction, ToastActionStyle, ToastAudience, ToastDismissCause,
    ToastHandle, ToastHost, ToastInstallOptions, ToastRegistry, ToastRoute, ToastSurface,
};
pub use toast::{ToastPriority, ToastSeverity};
#[doc(no_inline)]
pub use toggle::Toggle;
#[doc(no_inline)]
pub use tool_box::{ToolBox, ToolBoxItem, ToolBoxOrientation};
#[doc(no_inline)]
pub use toolbar::{Toolbar, ToolbarAction, ToolbarItem, ToolbarOrientation, ToolbarOverflow};
#[doc(no_inline)]
pub use tree_table_view::{TreeTableView, TreeTableViewHandle};
#[doc(no_inline)]
pub use tree_view::{TreeRowContext, TreeView, TreeViewHandle};

/// The framework bundle: teksilo-widgets' own translatable strings, grouped
/// by locale. Registered by applications via
/// `I18nConfig::framework_locales(teksilo_widgets::framework_locales())`
/// at startup.
///
/// teksilo-widgets ships `en-US` (the source language) plus 23
/// translations. Keys missing from a locale's bundle fall back to the en-US
/// source via `I18nManager::resolve_widget`'s fallback chain, so a partial
/// translation degrades key-by-key rather than wholesale. Applications that
/// need a locale teksilo-widgets doesn't ship — or that disagree with a
/// shipped rendering — can fill the gap with
/// `I18nConfig::override_widget_strings(...)`, which wins over this bundle.
///
/// `ar-SA` and `he-IL` are right-to-left; the layout flip is derived from the
/// language tag by `teksilo_i18n::rtl_from_locale`, not from anything in the
/// `.ftl` files themselves.
///
/// Every translation carries exactly the same message keys and the same
/// `{ $variable }` placeables as `en-US.ftl`; `locale_parity` in
/// `crates/teksilo-widgets/tests/it/locale_parity.rs` enforces that over the
/// bundle, and each `teksilo-widgets-*` crate's own `tests/it/locale_parity.rs`
/// over its `locales/`, whose sources the bundle holds beside this crate's.
pub fn framework_locales() -> &'static [(&'static str, &'static [&'static str])] {
    FRAMEWORK_LOCALES
}

/// The sources of one locale: those of each `teksilo-widgets-*` crate that has
/// translatable strings, then this crate's own. A member crate that lacks the
/// locale fails the build. teksilo-widgets-text names no message of its own
/// (its context menu takes its labels from the base), so it has none.
macro_rules! locale_sources {
    ($tag:literal) => {
        (
            $tag,
            &[
                member_source(teksilo_widgets_base::LOCALES, $tag),
                member_source(teksilo_widgets_editors::LOCALES, $tag),
                member_source(teksilo_widgets_controls::LOCALES, $tag),
                member_source(teksilo_widgets_fields::LOCALES, $tag),
                member_source(teksilo_widgets_pickers::LOCALES, $tag),
                member_source(teksilo_widgets_collections::LOCALES, $tag),
                member_source(teksilo_widgets_containers::LOCALES, $tag),
                member_source(teksilo_widgets_dialogs::LOCALES, $tag),
                include_str!(concat!("../locales/", $tag, ".ftl")),
            ],
        )
    };
}

/// Every locale's sources.
const FRAMEWORK_LOCALES: &[(&str, &[&str])] = &[
    locale_sources!("en-US"), // source language
    locale_sources!("ar-SA"), // Arabic (RTL)
    locale_sources!("cs-CZ"), // Czech
    locale_sources!("da-DK"), // Danish
    locale_sources!("de-DE"), // German
    locale_sources!("el-GR"), // Greek
    locale_sources!("eo"),    // Esperanto
    locale_sources!("es-ES"), // Spanish
    locale_sources!("fi-FI"), // Finnish
    locale_sources!("fr-FR"), // French
    locale_sources!("he-IL"), // Hebrew (RTL)
    locale_sources!("hu-HU"), // Hungarian
    locale_sources!("it-IT"), // Italian
    locale_sources!("ja-JP"), // Japanese
    locale_sources!("ko-KR"), // Korean
    locale_sources!("nb-NO"), // Norwegian Bokmål
    locale_sources!("nl-NL"), // Dutch
    locale_sources!("pl-PL"), // Polish
    locale_sources!("pt-PT"), // Portuguese (European)
    locale_sources!("ro-RO"), // Romanian
    locale_sources!("ru-RU"), // Russian
    locale_sources!("sv-SE"), // Swedish
    locale_sources!("tr-TR"), // Turkish
    locale_sources!("uk-UA"), // Ukrainian
];

/// The source a member crate's `LOCALES` holds for `tag`, at compile time.
const fn member_source(locales: &[(&'static str, &'static str)], tag: &str) -> &'static str {
    let mut i = 0;
    while i < locales.len() {
        if same_tag(locales[i].0, tag) {
            return locales[i].1;
        }
        i += 1;
    }
    panic!("a teksilo-widgets-* crate has no source for a locale of framework_locales()");
}

const fn same_tag(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    if a.len() != b.len() {
        return false;
    }
    let mut i = 0;
    while i < a.len() {
        if a[i] != b[i] {
            return false;
        }
        i += 1;
    }
    true
}
