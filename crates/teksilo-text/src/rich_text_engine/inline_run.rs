// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! A run of text drawn after the caret that is not part of the document.
//!
//! An inline suggestion (the rest of a name the writer is typing, shown dim
//! after the caret) must never reach the document: not its text, not its
//! layout, not its accessibility snapshot. So it is laid out on its own, in a
//! one-line [`DocumentFlow`] of its own, in the format of the text at the caret
//! (family, weight, size, heading ratio, the editor's font scale and zoom), and
//! its glyphs are moved onto the caret's line, with its baseline on the line's
//! baseline and its pen where the caret is.
//!
//! **It does not take part in the line layout.** text-typeset lays out the
//! characters a block holds, and every character it lays out has a document
//! position: a run inserted into a block's layout would move every position
//! after it, for the caret, hit testing, selection and accessibility alike. So
//! the run is only placed where nothing has to move for it:
//!
//! - nothing but whitespace follows the caret on its visual line (the end of
//!   the paragraph, the end of a line broken with Shift+Enter, or trailing
//!   spaces before a wrap);
//! - the run fits between the caret and the right edge of the text column;
//! - the paragraph, the caret's line and the run itself are all left to right;
//! - the paragraph sits in the document's own column, not in a table cell or a
//!   frame such as a block quotation, whose right edge is not known here.
//!
//! Anywhere else the placement is refused with an [`InlineRunRefusal`] saying
//! why, and nothing is drawn.

use text_document::TextDocument;
use text_typeset::layout::block::BlockLayoutParams;
use text_typeset::layout::paragraph::Alignment;
use text_typeset::{CursorAffinity, DocumentFlow, GlyphQuad, TextDirection};

use super::RichTextEngine;
use crate::typography_defaults;

/// Where an inline run was placed, in the coordinates of the engine's render
/// frame: those of [`RichTextEngine::caret_rect`], relative to the widget,
/// with the vertical scroll and the zoom already applied.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct InlineRunPlacement {
    /// The left edge of the run: the caret's x.
    pub x: f32,
    /// The top of the caret's line.
    pub y: f32,
    /// The run's advance width.
    pub width: f32,
    /// The caret line's height.
    pub height: f32,
    /// The caret line's baseline, which the run sits on.
    pub baseline: f32,
}

/// Why an inline run was not placed. See
/// [`RichTextEngine::place_inline_run`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum InlineRunRefusal {
    /// The engine has no layout for the caret's paragraph yet.
    NotLaidOut,
    /// The run is empty, or holds a line break or another control character.
    NotOneLine,
    /// Text other than whitespace follows the caret on its line.
    TextFollows,
    /// The run would cross the right edge of the text column.
    NoRoom,
    /// The paragraph, the caret's line or the run reads right to left.
    RightToLeft,
    /// The paragraph is in a table cell or a frame.
    NotInColumn,
}

/// The laid-out run, kept between its placement and its rendering.
pub(super) struct InlineRun {
    flow: DocumentFlow,
    /// What moves the run's own glyphs onto the caret's line.
    offset: (f32, f32),
}

impl RichTextEngine {
    /// Lay out `text` as a run drawn after the caret at `position`, in the
    /// format of the text before the caret (italic as well when `italic` is
    /// set), coloured `color`, and place it on the caret's line.
    ///
    /// Nothing in the document or in this engine's layout changes: the run is
    /// laid out in a flow of its own, at this engine's font scale and zoom,
    /// and drawn over the line rather than laid out into it. Every character
    /// text-typeset lays out has a document position, so a run laid out into
    /// the line would move the caret, hit testing, selection and accessibility
    /// after it. The run is therefore placed only where nothing has to move:
    /// nothing but whitespace follows the caret on its visual line
    /// ([`InlineRunRefusal::TextFollows`]), the run ends before the right edge
    /// of the text column ([`NoRoom`](InlineRunRefusal::NoRoom)), the
    /// paragraph, the caret's line and the run are all left to right
    /// ([`RightToLeft`](InlineRunRefusal::RightToLeft)), and the paragraph is
    /// in the document's own column, not in a table cell or a frame
    /// ([`NotInColumn`](InlineRunRefusal::NotInColumn)). On success the placement is kept for
    /// [`inline_run_glyphs`](Self::inline_run_glyphs); a refusal forgets any
    /// earlier one. Reads the layout as it is, so call it after the layout
    /// has caught up with the document.
    pub fn place_inline_run(
        &mut self,
        doc: &TextDocument,
        position: usize,
        affinity: CursorAffinity,
        text: &str,
        italic: bool,
        color: [f32; 4],
    ) -> Result<InlineRunPlacement, InlineRunRefusal> {
        let placed = self.place_inline_run_inner(doc, position, affinity, text, italic, color);
        if placed.is_err() {
            self.inline_run = None;
        }
        placed
    }

    fn place_inline_run_inner(
        &mut self,
        doc: &TextDocument,
        position: usize,
        affinity: CursorAffinity,
        text: &str,
        italic: bool,
        color: [f32; 4],
    ) -> Result<InlineRunPlacement, InlineRunRefusal> {
        if text.is_empty() || text.chars().any(is_line_breaking) {
            return Err(InlineRunRefusal::NotOneLine);
        }
        if !self.has_full_layout() {
            return Err(InlineRunRefusal::NotLaidOut);
        }
        let mask = text_document::HighlightMask::none();
        let mut snap = self
            .block_snapshot(doc, position, &mask)
            .ok_or(InlineRunRefusal::NotLaidOut)?;
        let block_id = snap.block_id;
        if !self.flow.is_top_level_block(block_id) {
            return Err(InlineRunRefusal::NotInColumn);
        }
        let info = self
            .flow
            .block_visual_info(block_id)
            .ok_or(InlineRunRefusal::NotLaidOut)?;
        if self.flow.paragraph_direction_at(position) != TextDirection::LeftToRight {
            return Err(InlineRunRefusal::RightToLeft);
        }

        // The caret's visual line, and what follows the caret on it.
        let (line_start, line_end) = self
            .flow
            .visual_line_range_at(position, affinity)
            .ok_or(InlineRunRefusal::NotLaidOut)?;
        let block_chars: Vec<char> = snap.text.chars().collect();
        let local = |at: usize| at.saturating_sub(snap.position).min(block_chars.len());
        let caret = local(position);
        if block_chars[caret..local(line_end).max(caret)]
            .iter()
            .any(|c| !c.is_whitespace())
        {
            return Err(InlineRunRefusal::TextFollows);
        }
        let lines = self.flow.block_line_geometry(block_id, &snap.text);
        let line = lines
            .iter()
            .find(|line| line.char_range.start == local(line_start))
            .ok_or(InlineRunRefusal::NotLaidOut)?;
        if line
            .segments
            .iter()
            .any(|segment| segment.direction != text_typeset::GeometryDirection::LeftToRight)
        {
            return Err(InlineRunRefusal::RightToLeft);
        }

        // The format of the text before the caret, filled the way the layout
        // fills it, so the run is shaped at the very size the line was.
        if typography_defaults::needs_snapshot_fill(&self.typography_defaults) {
            typography_defaults::apply_to_block(&mut snap, &self.typography_defaults);
        }
        if let Some(base) = self.base_font() {
            typography_defaults::apply_base_to_block(&mut snap, base);
        }
        let mut params = text_typeset::bridge::convert_block_with(&snap, &self.bridge_options());
        let caret_byte = snap
            .text
            .char_indices()
            .nth(caret)
            .map_or(snap.text.len(), |(byte, _)| byte);
        let fragment_index = params
            .fragments
            .iter()
            .rposition(|f| f.offset < caret_byte && f.image_name.is_none())
            .or_else(|| params.fragments.iter().position(|f| f.image_name.is_none()))
            .ok_or(InlineRunRefusal::NotLaidOut)?;
        let mut fragment = params.fragments.swap_remove(fragment_index);
        fragment.text = text.to_string();
        fragment.offset = 0;
        fragment.length = text.chars().count();
        if italic {
            fragment.font_italic = Some(true);
        }
        fragment.foreground_color = Some(color);
        fragment.underline_style = text_typeset::UnderlineStyle::None;
        fragment.underline_color = None;
        fragment.overline = false;
        fragment.strikeout = false;
        fragment.is_link = false;
        fragment.anchor_href = None;
        fragment.tooltip = None;
        fragment.background_color = None;
        fragment.footnote_marker = None;

        let language = params
            .language
            .take()
            .or_else(|| self.flow.default_language().map(str::to_string));
        let run_params = BlockLayoutParams {
            block_id: 0,
            position: 0,
            text: text.to_string(),
            fragments: vec![fragment],
            alignment: Alignment::Left,
            top_margin: 0.0,
            bottom_margin: 0.0,
            left_margin: 0.0,
            right_margin: 0.0,
            text_indent: 0.0,
            list_marker: String::new(),
            list_indent: 0.0,
            tab_positions: Vec::new(),
            base_direction: TextDirection::LeftToRight,
            neutral_direction: TextDirection::LeftToRight,
            language,
            line_height_multiplier: params.line_height_multiplier,
            non_breakable_lines: true,
            hyphenation: None,
            checkbox: None,
            background_color: None,
        };

        let zoom = self.flow.zoom();
        let mut flow = DocumentFlow::new();
        flow.set_content_width(f32::INFINITY);
        flow.set_viewport(1.0e7, 1.0e7);
        flow.set_font_scale(self.flow.font_scale());
        flow.set_zoom(zoom);
        flow.set_text_color(color);
        {
            let bridge = self.shared.borrow();
            flow.layout_blocks(bridge.service(), vec![run_params]);
        }
        let run_lines = flow.block_line_geometry(0, text);
        let [run_line] = run_lines.as_slice() else {
            return Err(InlineRunRefusal::NotOneLine);
        };
        if run_line
            .segments
            .iter()
            .any(|segment| segment.direction != text_typeset::GeometryDirection::LeftToRight)
        {
            return Err(InlineRunRefusal::RightToLeft);
        }
        let width = run_line.rect[2] * zoom;

        // Where the run goes: its pen at the caret, its baseline on the line's.
        let caret_rect = self.flow.caret_rect(position, affinity);
        let scroll = self.flow.scroll_offset();
        let baseline = (info.y + line.baseline - scroll) * zoom;
        let top = (info.y + line.rect[1] - scroll) * zoom;
        let x = caret_rect[0];
        let right_edge = (self.flow.layout_width() - params.right_margin) * zoom;
        if x + width > right_edge + 0.5 {
            return Err(InlineRunRefusal::NoRoom);
        }
        let offset = (
            x - run_line.rect[0] * zoom,
            baseline - run_line.baseline * zoom,
        );
        self.inline_run = Some(InlineRun { flow, offset });
        Ok(InlineRunPlacement {
            x,
            y: top,
            width,
            height: line.rect[3] * zoom,
            baseline,
        })
    }

    /// The glyphs of the run [`place_inline_run`](Self::place_inline_run)
    /// placed last, in the coordinates of the engine's own render frame, or
    /// `None` when the last placement was refused or none was made.
    ///
    /// Rasterized into the shared atlas like the document's own glyphs.
    pub fn inline_run_glyphs(&mut self) -> Option<Vec<GlyphQuad>> {
        let run = self.inline_run.as_mut()?;
        let mut bridge = self.shared.borrow_mut();
        run.flow.set_raster_scale(bridge.ambient_raster_scale());
        let (dx, dy) = run.offset;
        let frame = run.flow.render(bridge.service_mut());
        Some(
            frame
                .glyphs
                .iter()
                .map(|glyph| {
                    let mut glyph = glyph.clone();
                    glyph.screen[0] += dx;
                    glyph.screen[1] += dy;
                    glyph
                })
                .collect(),
        )
    }

    /// Forget the run [`place_inline_run`](Self::place_inline_run) placed.
    pub fn clear_inline_run(&mut self) {
        self.inline_run = None;
    }
}

/// A character that would end a line or that has no business in one run.
fn is_line_breaking(c: char) -> bool {
    c.is_control() || matches!(c, '\u{2028}' | '\u{2029}')
}
