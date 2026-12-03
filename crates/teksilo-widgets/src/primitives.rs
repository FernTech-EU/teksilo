// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

// The primitives of `teksilo-widgets-base`, at their paths of before the split:
// the modules rendered here (`doc(inline)`), the flat names listed as
// re-exports of those modules' pages (`doc(no_inline)`), as they were when the
// modules were this crate's. `ImageFit` is teksilo-canvas's and was always
// rendered here, so it keeps the default.
pub use teksilo_widgets_base::primitives::ImageFit;
#[doc(no_inline)]
pub use teksilo_widgets_base::primitives::{
    AspectRatio, Center, ColumnFlow, DeadZone, Divider, Expand, FixedSize, FormLayout, Grid,
    HStack, IconThemeService, IconWidget, ImageMaskShape, ImageWidget, LiveImage, LiveImageHandle,
    LiveImageSizing, MasonryLayout, MaxSize, MinSize, Padding, RectWidget, Shrinkable, Spacer,
    Switcher, TextWidget, TouchTarget, TrackSize, TwistArrow, VStack, Wrap, ZStack,
};
#[doc(inline)]
pub use teksilo_widgets_base::primitives::{
    aspect_ratio, center, column_flow, dead_zone, divider, expand, fixed_size, form_layout, grid,
    hstack, icon_widget, image_mask, image_widget, live_image, masonry, max_size, min_size,
    padding, rect_widget, shrinkable, spacer, switcher, text_widget, touch_target, twist_arrow,
    vstack, wrap, zstack,
};
// The base's internal primitive the widgets of this crate use (migration
// scaffolding, see `common`).
pub(crate) use teksilo_widgets_base::primitives::rotated_label;

/// `TextInputField` — raw editable text surface primitive built on the
/// `text-typeset` / `text-document` stack. Consumed by `TextInput` (the
/// styled composite) and `SpinBox` (numeric input) and available to
/// third-party composites that need inline editable text.
pub mod text_input_field;
pub mod validation_strip;

pub use text_input_field::{
    AtRevealPolicy, EchoMode, InputPurpose, TextFieldHandle, TextInputField,
};
pub use validation_strip::ValidationStrip;
