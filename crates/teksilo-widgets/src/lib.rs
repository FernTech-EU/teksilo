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
// The base's internal modules the widgets of this crate use, re-imported under
// their old names (migration scaffolding, see `common`).
pub(crate) use teksilo_widgets_base::{menu_context, modal, popover_caret, severity_badge};

#[cfg(test)]
pub(crate) mod a11y_container_naming;
#[cfg(test)]
mod a11y_field_errors;
#[cfg(test)]
mod a11y_form_naming;
pub(crate) mod a11y_label_invariant;
pub(crate) mod a11y_reachability;
pub mod avatar;
pub mod badge;
pub mod banner;
pub mod breadcrumb;
pub mod button;
pub mod calendar;
pub mod checkbox;
pub mod code_editor;
pub use code_editor::{
    BracketPair, COMMON_BRACKETS, CodeConfig, CodeEditor, CodeEditorHandle, CompletionContext,
    CompletionItem, CompletionKind, IndentStyle, LogView, LogViewHandle, PlainTextEditor, TabKey,
};
pub mod color_edit;
pub mod color_picker;
pub mod combo_box;
pub mod command_link_button;
pub mod command_palette;
pub mod common;
pub(crate) mod data_views;
pub mod date_edit;
pub mod date_range_edit;
pub mod date_time_edit;
pub mod dialog;
pub mod docking;
pub mod editor_shortcuts;
pub use data_views::{ActivateOn, DragTransferMode, RowDragData, RowKeyboard, ViewId};
// The Option rule for single-key commands, for the sibling widget crates.
/// When an exporting drag is handed to the platform; see `export_os_handoff` on the data views.
pub use teksilo_core::OsHandoff;
#[doc(hidden)]
pub use teksilo_widgets_base::common::range_nav::option_blocks_key;
pub(crate) mod drag_preview;
pub mod drop_target;
pub mod drop_zone;
mod edit_source;
pub mod file_picker_field;
pub mod font_picker;
pub mod grid_view;
pub mod group_box;
pub mod group_header;
pub mod hex_color_input;
pub mod icon_button;
pub mod input_dialog;
pub mod language_switcher;
pub mod link;
pub(crate) mod list_item_a11y;
pub(crate) mod list_source;
pub mod list_view;
pub mod menu_bar;
pub mod message_box;
pub mod notification;
pub mod password_field;
pub mod popover_widget;
pub mod primitives;
#[cfg(feature = "telemetry")]
pub mod privacy_settings;
pub mod progress_bar;
pub mod radio_button;
pub mod radio_group;
pub mod radio_tile;
pub mod radio_tile_group;
pub mod repeater;
pub mod rich_text;
pub mod search_field;
pub mod segmented_control;
pub mod shortcut_settings;
pub mod slider;
pub mod snackbar;
pub mod spin_box;
pub mod spinner;
pub mod split_button;
pub mod splitter;
pub mod standard_item;
pub mod status_bar;
pub mod stepper;
pub mod styles;
pub mod tab_widget;
pub mod table_view;
pub mod text_input;
pub mod text_scale_control;
pub mod theme_switcher;
pub mod time_edit;
pub mod title_bar;
pub mod toast;
pub mod toggle;
pub mod tool_box;
pub mod toolbar;
pub(crate) mod tree_source;
pub mod tree_table_view;
pub mod tree_view;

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
        preview_catalog::__preview_anchor();
        doc_snippets::__preview_anchor();
    }
}

// `doc(no_inline)` on the flat names of items defined in teksilo-widgets-base:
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
pub use avatar::{Avatar, AvatarCorner, AvatarPresence, AvatarShape, AvatarSize};
pub use badge::Badge;
pub use banner::{Banner, BannerSeverity};
pub use breadcrumb::{Breadcrumb, BreadcrumbItem};
pub use button::{Button, ButtonVariant, IconLocation};
pub use calendar::{Calendar, DateRange, WeekNumberDisplay};
#[doc(no_inline)]
pub use card::Card;
pub use checkbox::Checkbox;
pub use color_edit::ColorEdit;
pub use color_picker::{ColorPicker, ColorPickerLayout, ColorSwatch, DEFAULT_SWATCHES};
pub use combo_box::ComboBox;
pub use command_link_button::CommandLinkButton;
pub use command_palette::{CommandPalette, PaletteCommand};
pub use common::scroll::OverscrollBehavior;
#[doc(no_inline)]
pub use common::standard_edit::localize_standard_shortcuts;
pub use editor_shortcuts::{CodeShortcut, FormatShortcut};
// `WidthPolicy` rides along because it is a configuration knob the caller
// names at the call site (`.width_policy(WidthPolicy::Fill)`), shared by
// `DateEdit` / `TimeEdit` / `DateRangeEdit` / `DateTimeEdit`. `spin_box`
// declares a same-named enum that is deliberately NOT re-exported here:
// its own docs call it storage rather than a public configuration API
// (a `SpinBox` is sized with `.width()` / `.width_chars()` / `.fill_width()`,
// never by naming the enum), so the flat name can belong to this one
// without ambiguity.
pub use date_edit::{DateEdit, WidthPolicy};
pub use date_range_edit::DateRangeEdit;
pub use date_time_edit::DateTimeEdit;
pub use dialog::{Dialog, DialogContent};
#[doc(no_inline)]
pub use dialog::{ModalContainer, ModalScrim};
pub use docking::{
    CornerOwners, DockAction, DockActionId, DockActionPlacement, DockCorner, DockLayoutState,
    DockOpenLocation, DockOpenMode, DockPolicy, DockRail, DockRailItemSize, DockRailSlot, DockSide,
    DockTabDisplay, DockTabId, DockWidget, DockWidgetId, DockingLayout, DockingModel,
    TabPresentation,
};
pub use drop_target::{DropRegionSpec, DropTarget};
pub use drop_zone::DropZone;
pub use edit_source::EditSource;
pub use file_picker_field::{FilePickerField, FilePickerKind};
#[doc(no_inline)]
pub use focus_scope::FocusScope;
pub use font_picker::{FontMeta, FontPicker, FontPreviewMode, FontSpacingFilter};
pub use teksilo_core::styles::{
    DropRegion, DropRegionSet, DropTargetDragState, DropTargetStyle, DropTargetStyleConfig,
    DropTargetVariant, RadioTileStyle, RadioTileStyleConfig, RadioTileVariant,
    SharedDropTargetStyle, SharedRadioTileStyle, TabIndicatorPosition,
};
// Density helpers live in teksilo-core (so teksilo-terminal / teksilo-webview /
// teksilo-scene reach them without a widgets dep); re-exported here because
// widget authors are their main caller. See `docs/density-and-targets.md`.
pub use teksilo_core::styles::density::{self, density_min_size, dp, spacing};
pub use teksilo_data::CheckState;
// Re-export the policy enum alongside the widget so consumers need a single
// `use teksilo::widgets::{FocusScope, TraversalScopePolicy}`.
pub use grid_view::{
    GridSectionProvider, GridSizing, GridTabTraversal, GridView, GridViewHandle, GroupingSections,
    ScrollAnchor, SectionProvider, TileContext, grouping_sections,
};
pub use group_box::GroupBox;
pub use group_header::GroupHeader;
pub use hex_color_input::HexColorInput;
pub use icon_button::{BuiltInIcons, IconButton, IconButtonSize};
pub use input_dialog::InputDialog;
pub use language_switcher::LanguageSwitcher;
pub use link::Link;
pub use list_view::{ListView, ListViewHandle};
pub use menu::StandardMenuRole;
#[doc(no_inline)]
pub use menu::{
    ApplicationMenuExt, MenuEntry, MenuItemState, MenuItems, MenuModel, MenuNode, NativeMenuMode,
    StandardMenu,
};
pub use menu_bar::{CollapsePolicy, MenuBar};
#[doc(no_inline)]
pub use menu_item::MenuItem;
#[doc(no_inline)]
pub use menu_list::{MenuList, MenuSeparator};
pub use message_box::{
    ButtonRole, EventContextMessageBoxExt, MessageBox, MessageBoxButton, MessageBoxButtons,
    MessageBoxDismissal, MessageBoxResult, MessageBoxSeverity, StandardButton,
};
pub use notification::{
    ARCHIVE_FILE_NAME, ArchivedAction, ArchivedActionStyle, DEFAULT_ARCHIVE_LIMIT,
    NotificationArchive, NotificationArchiveModel, NotificationCenterButton, NotificationEntry,
    NotificationLog, NotificationLogDialog, NotificationUpdate, UPDATE_HISTORY_LIMIT,
};
#[doc(no_inline)]
pub use overlay_trigger::OverlayTrigger;
#[doc(no_inline)]
pub use panel::Panel;
pub use password_field::{AtRevealPolicy, EchoMode, PasswordField, RevealMode};
#[doc(no_inline)]
pub use popover_surface::PopoverSurface;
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
pub use primitives::text_input_field::{InputPurpose, ValidationFeedback, ValidationOutcome};
#[doc(no_inline)]
pub use primitives::{
    AspectRatio, Center, ColumnFlow, DeadZone, Divider, Expand, FixedSize, FormLayout, Grid,
    HStack, IconThemeService, IconWidget, ImageWidget, MasonryLayout, MaxSize, MinSize, Padding,
    RectWidget, Shrinkable, Spacer, Switcher, TextWidget, TrackSize, VStack, Wrap, ZStack,
};
pub use primitives::{TextFieldHandle, TextInputField};
#[cfg(feature = "telemetry")]
pub use privacy_settings::PrivacySettings;
pub use progress_bar::ProgressBar;
pub use radio_button::RadioButton;
pub use radio_group::RadioGroup;
pub use radio_tile::{RadioTile, RadioTileIndicatorSide};
pub use radio_tile_group::{RadioTileGroup, TileLayout};
pub use repeater::Repeater;
#[doc(no_inline)]
pub use scroll_area::{ScrollArea, ScrollBarMode, ScrollBarPolicy};
#[doc(no_inline)]
pub use scroll_bar::ScrollBar;
pub use scroll_bar::ScrollBarOrientation;
pub use search_field::SearchField;
pub use segmented_control::{
    Segment, SegmentDisplay, SegmentId, SegmentOverflow, SegmentSizing, SegmentedControl,
};
pub use shortcut_settings::ShortcutSettings;
pub use slider::{Slider, SliderValueTooltipPlacement};
pub use snackbar::Snackbar;
pub use spin_box::{
    ButtonLayout as SpinButtonLayout, SpinBox, SpinValue, StepType, WheelMode, WrapMode,
};
pub use spinner::Spinner;
pub use split_button::SplitButton;
pub use splitter::{
    PaneDescriptor, PaneSnapshot, PaneState, Splitter, SplitterModel, SplitterState,
};
pub use teksilo_core::focus::TraversalScopePolicy;
// `Splitter`'s public API takes an `Orientation`; re-export it so callers
// don't need a separate `teksilo_tokens` import.
pub use standard_item::{StandardListItem, StandardTreeItem};
pub use status_bar::StatusBar;
pub use stepper::{
    ChromePosition, Step, StepStatus, Stepper, StepperController, StepperOrientation, Wizard,
};
pub use tab_widget::{
    ContextMenuFactory, IconFactory as TabIconFactory, STATIC_KIND, StaticContentFactory, TabBar,
    TabBarOrientation, TabBarVisibility, TabDelegate, TabDisplayMode, TabHandle, TabId, TabInfo,
    TabOverflowButton, TabSizing, TabWidget,
};
pub use table_view::{
    Alignment as TableAlignment, CellContext, CellSelectionModel, Column, ColumnContext,
    ColumnResizePolicy, ColumnSpec, ColumnWidth, EditTriggers, GridLines, PinnedSide,
    SortDirection, TabTraversal, TableHeader, TableSelectionMode, TableView, TableViewHandle,
    TruncationPolicy,
};
pub use teksilo_tokens::Orientation;
#[doc(no_inline)]
pub use text_base_direction::TextBaseDirection;
pub use text_input::{TextInput, ValidationState};
pub use text_scale_control::TextScaleControl;
pub use theme_switcher::ThemeSwitcher;
pub use time_edit::{SecondsMode, TimeEdit, TimeFormat};
pub use title_bar::{DragRegion, ResizeStrip, TitleBar, WindowControls, WindowFrame};
pub use toast::{
    EventContextToastExt, Toast, ToastAction, ToastActionStyle, ToastAudience, ToastDismissCause,
    ToastHandle, ToastHost, ToastInstallOptions, ToastPriority, ToastRegistry, ToastRoute,
    ToastSeverity, ToastSurface,
};
pub use toggle::Toggle;
pub use tool_box::{ToolBox, ToolBoxItem, ToolBoxOrientation};
pub use toolbar::{Toolbar, ToolbarAction, ToolbarItem, ToolbarOrientation, ToolbarOverflow};
pub use tree_source::{TreeRow, TreeRowMeta};
pub use tree_table_view::{TreeTableView, TreeTableViewHandle};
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

/// Every locale's sources: those of each `teksilo-widgets-*` crate, then this
/// crate's own. A crate that lacks one of these locales fails the build.
const FRAMEWORK_LOCALES: &[(&str, &[&str])] = &[
    (
        "en-US",
        &[
            member_source(teksilo_widgets_base::LOCALES, "en-US"),
            include_str!("../locales/en-US.ftl"),
        ],
    ), // source language
    (
        "ar-SA",
        &[
            member_source(teksilo_widgets_base::LOCALES, "ar-SA"),
            include_str!("../locales/ar-SA.ftl"),
        ],
    ), // Arabic (RTL)
    (
        "cs-CZ",
        &[
            member_source(teksilo_widgets_base::LOCALES, "cs-CZ"),
            include_str!("../locales/cs-CZ.ftl"),
        ],
    ), // Czech
    (
        "da-DK",
        &[
            member_source(teksilo_widgets_base::LOCALES, "da-DK"),
            include_str!("../locales/da-DK.ftl"),
        ],
    ), // Danish
    (
        "de-DE",
        &[
            member_source(teksilo_widgets_base::LOCALES, "de-DE"),
            include_str!("../locales/de-DE.ftl"),
        ],
    ), // German
    (
        "el-GR",
        &[
            member_source(teksilo_widgets_base::LOCALES, "el-GR"),
            include_str!("../locales/el-GR.ftl"),
        ],
    ), // Greek
    (
        "eo",
        &[
            member_source(teksilo_widgets_base::LOCALES, "eo"),
            include_str!("../locales/eo.ftl"),
        ],
    ), // Esperanto
    (
        "es-ES",
        &[
            member_source(teksilo_widgets_base::LOCALES, "es-ES"),
            include_str!("../locales/es-ES.ftl"),
        ],
    ), // Spanish
    (
        "fi-FI",
        &[
            member_source(teksilo_widgets_base::LOCALES, "fi-FI"),
            include_str!("../locales/fi-FI.ftl"),
        ],
    ), // Finnish
    (
        "fr-FR",
        &[
            member_source(teksilo_widgets_base::LOCALES, "fr-FR"),
            include_str!("../locales/fr-FR.ftl"),
        ],
    ), // French
    (
        "he-IL",
        &[
            member_source(teksilo_widgets_base::LOCALES, "he-IL"),
            include_str!("../locales/he-IL.ftl"),
        ],
    ), // Hebrew (RTL)
    (
        "hu-HU",
        &[
            member_source(teksilo_widgets_base::LOCALES, "hu-HU"),
            include_str!("../locales/hu-HU.ftl"),
        ],
    ), // Hungarian
    (
        "it-IT",
        &[
            member_source(teksilo_widgets_base::LOCALES, "it-IT"),
            include_str!("../locales/it-IT.ftl"),
        ],
    ), // Italian
    (
        "ja-JP",
        &[
            member_source(teksilo_widgets_base::LOCALES, "ja-JP"),
            include_str!("../locales/ja-JP.ftl"),
        ],
    ), // Japanese
    (
        "ko-KR",
        &[
            member_source(teksilo_widgets_base::LOCALES, "ko-KR"),
            include_str!("../locales/ko-KR.ftl"),
        ],
    ), // Korean
    (
        "nb-NO",
        &[
            member_source(teksilo_widgets_base::LOCALES, "nb-NO"),
            include_str!("../locales/nb-NO.ftl"),
        ],
    ), // Norwegian Bokmål
    (
        "nl-NL",
        &[
            member_source(teksilo_widgets_base::LOCALES, "nl-NL"),
            include_str!("../locales/nl-NL.ftl"),
        ],
    ), // Dutch
    (
        "pl-PL",
        &[
            member_source(teksilo_widgets_base::LOCALES, "pl-PL"),
            include_str!("../locales/pl-PL.ftl"),
        ],
    ), // Polish
    (
        "pt-PT",
        &[
            member_source(teksilo_widgets_base::LOCALES, "pt-PT"),
            include_str!("../locales/pt-PT.ftl"),
        ],
    ), // Portuguese (European)
    (
        "ro-RO",
        &[
            member_source(teksilo_widgets_base::LOCALES, "ro-RO"),
            include_str!("../locales/ro-RO.ftl"),
        ],
    ), // Romanian
    (
        "ru-RU",
        &[
            member_source(teksilo_widgets_base::LOCALES, "ru-RU"),
            include_str!("../locales/ru-RU.ftl"),
        ],
    ), // Russian
    (
        "sv-SE",
        &[
            member_source(teksilo_widgets_base::LOCALES, "sv-SE"),
            include_str!("../locales/sv-SE.ftl"),
        ],
    ), // Swedish
    (
        "tr-TR",
        &[
            member_source(teksilo_widgets_base::LOCALES, "tr-TR"),
            include_str!("../locales/tr-TR.ftl"),
        ],
    ), // Turkish
    (
        "uk-UA",
        &[
            member_source(teksilo_widgets_base::LOCALES, "uk-UA"),
            include_str!("../locales/uk-UA.ftl"),
        ],
    ), // Ukrainian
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
