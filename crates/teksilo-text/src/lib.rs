// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

pub mod embedded_fonts;
pub mod shared_typesetter;
pub mod typesetter_bridge;

#[cfg(feature = "system-emoji")]
mod system_emoji;

pub mod font_registrar;
pub mod rich_text_engine;
pub mod typography_defaults;

#[cfg(feature = "fonts-arabic")]
pub use embedded_fonts::noto_sans_arabic_bytes;
#[cfg(feature = "fonts-hebrew")]
pub use embedded_fonts::noto_sans_hebrew_bytes;
pub use shared_typesetter::SharedTypesetter;
pub use typesetter_bridge::TypesetterBridge;

pub use font_registrar::{EmbeddedInterRegistrar, FontFaceSpec, FontRegistrar, VecFontRegistrar};
// `FontFaceSpec::data` is a public field of this type, so its type has to be
// nameable by anyone constructing one.
pub use rich_text_engine::{InlineRunPlacement, InlineRunRefusal, RichTextEngine, WrapMode};
pub use text_typeset::GlyphRendering;
pub use text_typeset::SharedFontData;
pub use typography_defaults::EditorTypographyDefaults;

pub use text_typeset::{
    BlockVisualInfo, CharacterGeometry, CursorAffinity, CursorDisplay,
    DecorationKind as TypesetterDecorationKind, DecorationRect, DimOutside, FontFaceId,
    FontFamilyInfo, GlyphQuad as TypesetterGlyphQuad, HitRegion, HitTestResult, ImageQuad,
    RelayoutError, RenderFrame, TableVisualInfo, TextDirection, TextFontService, WritingSystem,
    WritingSystemIndexBuilder, WritingSystemSet, resolve_paragraph_direction,
};

pub use text_document;
