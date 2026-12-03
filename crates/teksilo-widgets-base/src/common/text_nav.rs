// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! Which caret motion a modified arrow key means, per platform convention.
//!
//! Desktop platforms do not merely disagree about *which modifier* carries a
//! text-navigation chord — they lay the motions out differently. Windows and
//! Linux put word-jump on `Ctrl+←/→`, the paragraph on `Ctrl+↑/↓` and line
//! edges on bare `Home`/`End`.
//! macOS uses three distinct modifiers on the arrows themselves: `⌥←/→` for
//! word, `⌘←/→` for the line edge, `⌘↑/↓` for the document, `⌥↑/↓` for the
//! paragraph. So a single "is the accelerator held?" boolean cannot express
//! it: on macOS ⌘← is a *line* motion, not a word one, and word-jump lives on
//! a modifier that means nothing at all on the other two platforms.
//!
//! Hence this module, rather than a per-editor `if ctrl` at each call site.
//! [`caret_step`] and [`line_step`] answer for the current platform;
//! the `_for` variants take the convention explicitly so both branches stay
//! reachable from one host's test run — the same split as
//! [`Modifiers::with_command_convention`](teksilo_core::event::Modifiers::with_command_convention).
//!
//! What this module does **not** decide is `Home`/`End`: those already read
//! correctly from the primary accelerator alone (bare = line edge, accelerator
//! = document) on every platform, so their call sites keep testing
//! [`Modifiers::command`](teksilo_core::event::Modifiers::command) directly.
//!
//! Claiming `⌥`-modified **arrows** is safe even though `⌥`+letter produces
//! diacritics on macOS (Option+E → ´, which the editors' character-insert
//! path deliberately lets through): an arrow key carries no `text` payload,
//! so there is nothing to shadow.

use teksilo_core::event::Modifiers;

/// The desktop text-editing convention a caret chord is read against.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
// Used by teksilo-widgets.
#[doc(hidden)]
pub enum TextNavConvention {
    /// macOS: `⌥` for word / paragraph, `⌘` for line / document.
    Mac,
    /// Windows and Linux: `Ctrl` for word and paragraph, `Home`/`End` for the
    /// line edge.
    PcStyle,
}

impl TextNavConvention {
    /// The convention this build targets.
    // Used by teksilo-widgets.
    #[doc(hidden)]
    pub const CURRENT: Self = if cfg!(target_os = "macos") {
        Self::Mac
    } else {
        Self::PcStyle
    };
}

/// How far a `←` / `→` press moves the caret.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
// Used by teksilo-widgets.
#[doc(hidden)]
pub enum CaretStep {
    /// One character (or grapheme) — the unmodified arrow.
    Character,
    /// One word.
    Word,
    /// The near or far edge of the line, in the direction pressed.
    ///
    /// Never produced under [`TextNavConvention::PcStyle`], where the line
    /// edges belong to `Home` / `End`.
    LineEdge,
}

/// How far a `↑` / `↓` press moves the caret.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
// Used by teksilo-widgets.
#[doc(hidden)]
pub enum LineStep {
    /// One visual line — the unmodified arrow.
    Line,
    /// The edge of the paragraph (block) in the direction pressed: its start
    /// going up, its end going down. macOS `⌥↑/↓`.
    ///
    /// Never produced under [`TextNavConvention::PcStyle`].
    ParagraphEdge,
    /// A paragraph start: going up, the start of the caret's paragraph, or of
    /// the one before it when the caret is already there; going down, the
    /// start of the next paragraph, or the end of the caret's paragraph when
    /// it is the last (of the document, or of the table cell the step stays
    /// in). `Ctrl+↑/↓` in Word, WordPad, and the GTK and Qt text views, and
    /// what NVDA reads a paragraph after.
    ///
    /// A line break inside a paragraph (Shift+Enter) counts as a paragraph
    /// boundary here: the position just after it is a start. A screen reader
    /// hears the break as a line feed and ends its paragraph there, so a step
    /// over it would leave the text after the break unread.
    ///
    /// Never produced under [`TextNavConvention::Mac`].
    ParagraphStart,
    /// The start or end of the document.
    ///
    /// Never produced under [`TextNavConvention::PcStyle`], where the document
    /// edges belong to `Ctrl+Home` / `Ctrl+End`.
    Document,
}

/// What `←` / `→` means with `modifiers` held, on this platform.
// Used by teksilo-widgets.
#[doc(hidden)]
pub fn caret_step(modifiers: Modifiers) -> CaretStep {
    caret_step_for(TextNavConvention::CURRENT, modifiers)
}

/// [`caret_step`] against an explicit convention.
pub(crate) fn caret_step_for(convention: TextNavConvention, modifiers: Modifiers) -> CaretStep {
    match convention {
        // ⌘ wins over ⌥ so ⌥⌘← resolves to the coarser motion rather than
        // falling in a hole — AppKit binds only the single-modifier forms, and
        // a two-modifier arrow should still go somewhere sensible.
        TextNavConvention::Mac => {
            if modifiers.super_key() {
                CaretStep::LineEdge
            } else if modifiers.alt() {
                CaretStep::Word
            } else {
                CaretStep::Character
            }
        }
        TextNavConvention::PcStyle => {
            if modifiers.ctrl() {
                CaretStep::Word
            } else {
                CaretStep::Character
            }
        }
    }
}

/// What `↑` / `↓` means with `modifiers` held, on this platform.
// Used by teksilo-widgets.
#[doc(hidden)]
pub fn line_step(modifiers: Modifiers) -> LineStep {
    line_step_for(TextNavConvention::CURRENT, modifiers)
}

/// [`line_step`] against an explicit convention.
pub(crate) fn line_step_for(convention: TextNavConvention, modifiers: Modifiers) -> LineStep {
    match convention {
        TextNavConvention::Mac => {
            if modifiers.super_key() {
                LineStep::Document
            } else if modifiers.alt() {
                LineStep::ParagraphEdge
            } else {
                LineStep::Line
            }
        }
        // The same modifier as the word step, as Word and the GTK and Qt text
        // views read it. A screen reader leans on it: NVDA reads the paragraph
        // the caret lands in after Ctrl+↑/↓, so a caret that moved only a line
        // had it read the same paragraph again on every press.
        TextNavConvention::PcStyle => {
            if modifiers.ctrl() {
                LineStep::ParagraphStart
            } else {
                LineStep::Line
            }
        }
    }
}

/// Where a word step forward stops: `Ctrl+→`, `Ctrl+Shift+→` and `Ctrl+Delete`
/// elsewhere, `⌥→`, `⌥⇧→` and `⌥⌦` on macOS.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
// Used by teksilo-widgets.
#[doc(hidden)]
pub enum ForwardWordStop {
    /// The end of the word: macOS, where `⌥→` stops after the word's last
    /// letter.
    WordEnd,
    /// The start of the next word, past the rest of this one and the spaces
    /// after it: Windows and Linux editors (Word, Notepad, Qt's `NextWord`,
    /// GTK). A screen reader then reads the word the caret lands in, so a
    /// stop at a word's end read the word just left again.
    NextWordStart,
}

/// Where a forward word step stops under `convention`. The editors ask
/// through [`word_step::move_cursor`](super::word_step::move_cursor), which
/// moves the caret there.
// Used by teksilo-widgets.
#[doc(hidden)]
pub fn forward_word_stop_for(convention: TextNavConvention) -> ForwardWordStop {
    match convention {
        TextNavConvention::Mac => ForwardWordStop::WordEnd,
        TextNavConvention::PcStyle => ForwardWordStop::NextWordStart,
    }
}

/// Whether `Backspace` / `Delete` with `modifiers` held removes a whole word.
///
/// `⌥⌫` on macOS, `Ctrl+⌫` elsewhere. macOS additionally binds `⌘⌫` to
/// delete-to-line-start, which the editors do not implement — there it falls
/// through to a plain single-character delete rather than doing something
/// larger than the user asked for.
// Used by teksilo-widgets.
#[doc(hidden)]
pub fn deletes_word(modifiers: Modifiers) -> bool {
    deletes_word_for(TextNavConvention::CURRENT, modifiers)
}

/// [`deletes_word`] against an explicit convention.
pub(crate) fn deletes_word_for(convention: TextNavConvention, modifiers: Modifiers) -> bool {
    match convention {
        TextNavConvention::Mac => modifiers.alt() && !modifiers.super_key(),
        TextNavConvention::PcStyle => modifiers.ctrl(),
    }
}

/// The modifier a word step and a word delete are pressed with under
/// `convention`: `⌥` on macOS, `Ctrl` elsewhere. A widget test presses
/// [`WORD_MODIFIER`], so it runs the word step on every host, and checks the
/// landing against [`by_convention`]. These three are test helpers, compiled
/// in every build because the tests of the widget crates above this one use
/// them, and a `cfg(test)` item exists only in this crate's own tests.
// Used by teksilo-widgets (tests).
#[doc(hidden)]
pub const fn word_modifier_for(convention: TextNavConvention) -> Modifiers {
    match convention {
        TextNavConvention::Mac => Modifiers::ALT,
        TextNavConvention::PcStyle => Modifiers::CTRL,
    }
}

/// [`word_modifier_for`] the convention this build targets.
// Used by teksilo-widgets (tests).
#[doc(hidden)]
pub const WORD_MODIFIER: Modifiers = word_modifier_for(TextNavConvention::CURRENT);

/// `pc_style` on Windows and Linux, `mac` on macOS: what a widget test expects
/// where the two conventions part, such as a forward word step's landing
/// ([`forward_word_stop_for`]).
// Used by teksilo-widgets (tests).
#[doc(hidden)]
pub fn by_convention<T>(pc_style: T, mac: T) -> T {
    match TextNavConvention::CURRENT {
        TextNavConvention::PcStyle => pc_style,
        TextNavConvention::Mac => mac,
    }
}

#[cfg(test)]
mod tests {
    use super::TextNavConvention::{Mac, PcStyle};
    use super::*;

    /// What the widget tests press for a word step is one on both
    /// conventions, so the same test steps by word on a Mac and elsewhere.
    #[test]
    fn the_word_modifier_is_a_word_step_and_a_word_delete_on_both_conventions() {
        for convention in [Mac, PcStyle] {
            let word = word_modifier_for(convention);
            assert_eq!(caret_step_for(convention, word), CaretStep::Word);
            assert_eq!(caret_step_for(convention, word | SHIFT), CaretStep::Word);
            assert!(deletes_word_for(convention, word), "{convention:?}");
        }
        assert_eq!(WORD_MODIFIER, word_modifier_for(TextNavConvention::CURRENT));
    }

    const ALT: Modifiers = Modifiers::ALT;
    const SUPER: Modifiers = Modifiers::SUPER;
    const CTRL: Modifiers = Modifiers::CTRL;
    const SHIFT: Modifiers = Modifiers::SHIFT;

    #[test]
    fn mac_puts_word_on_option_and_the_line_edge_on_command() {
        assert_eq!(caret_step_for(Mac, Modifiers::NONE), CaretStep::Character);
        assert_eq!(caret_step_for(Mac, ALT), CaretStep::Word);
        assert_eq!(caret_step_for(Mac, SUPER), CaretStep::LineEdge);
    }

    #[test]
    fn pc_style_puts_word_on_ctrl_and_owns_no_arrow_line_edge() {
        assert_eq!(
            caret_step_for(PcStyle, Modifiers::NONE),
            CaretStep::Character
        );
        assert_eq!(caret_step_for(PcStyle, CTRL), CaretStep::Word);
        // The line edge is Home / End here, never an arrow.
        assert_eq!(caret_step_for(PcStyle, SUPER), CaretStep::Character);
    }

    #[test]
    fn physical_control_is_not_a_mac_text_chord() {
        // ⌃← belongs to Mission Control, and ⌃A/⌃E to the text system — none
        // of them are word motions, so the editor must not claim them.
        assert_eq!(caret_step_for(Mac, CTRL), CaretStep::Character);
        assert_eq!(line_step_for(Mac, CTRL), LineStep::Line);
        assert!(!deletes_word_for(Mac, CTRL));
    }

    #[test]
    fn shift_only_extends_and_never_changes_the_step() {
        for (convention, mods) in [
            (Mac, ALT),
            (Mac, SUPER),
            (Mac, Modifiers::NONE),
            (PcStyle, CTRL),
            (PcStyle, Modifiers::NONE),
        ] {
            assert_eq!(
                caret_step_for(convention, mods),
                caret_step_for(convention, mods | SHIFT),
                "Shift selects; it must not reinterpret the motion"
            );
            assert_eq!(
                line_step_for(convention, mods),
                line_step_for(convention, mods | SHIFT),
            );
        }
    }

    #[test]
    fn mac_vertical_arrows_reach_the_paragraph_and_the_document() {
        assert_eq!(line_step_for(Mac, Modifiers::NONE), LineStep::Line);
        assert_eq!(line_step_for(Mac, ALT), LineStep::ParagraphEdge);
        assert_eq!(line_step_for(Mac, SUPER), LineStep::Document);
    }

    #[test]
    fn pc_style_puts_the_paragraph_step_on_ctrl() {
        assert_eq!(line_step_for(PcStyle, CTRL), LineStep::ParagraphStart);
        assert_eq!(
            line_step_for(PcStyle, CTRL | SHIFT),
            LineStep::ParagraphStart
        );
    }

    #[test]
    fn pc_style_vertical_arrows_without_ctrl_are_one_line() {
        // The document edges are Ctrl+Home / Ctrl+End there, and Alt+↑/↓ is
        // an application's (Skribisto steps between documents with it).
        for m in [Modifiers::NONE, ALT, SUPER, SHIFT] {
            assert_eq!(line_step_for(PcStyle, m), LineStep::Line);
        }
    }

    #[test]
    fn each_convention_has_one_paragraph_step_of_its_own() {
        // macOS stops at the edges of the caret's paragraph, Windows and Linux
        // at paragraph starts; neither chord reaches the other's motion.
        for m in [Modifiers::NONE, CTRL, ALT, SUPER, ALT | SUPER, CTRL | ALT] {
            assert_ne!(line_step_for(Mac, m), LineStep::ParagraphStart);
            assert_ne!(line_step_for(PcStyle, m), LineStep::ParagraphEdge);
        }
    }

    #[test]
    fn a_two_modifier_arrow_takes_the_coarser_motion() {
        // ⌥⌘← is bound by nothing in AppKit; resolving it to the line edge
        // beats dropping the keystroke on the floor.
        assert_eq!(caret_step_for(Mac, ALT | SUPER), CaretStep::LineEdge);
        assert_eq!(line_step_for(Mac, ALT | SUPER), LineStep::Document);
    }

    #[test]
    fn delete_word_follows_the_same_modifier_as_word_motion() {
        assert!(deletes_word_for(Mac, ALT));
        assert!(!deletes_word_for(Mac, Modifiers::NONE));
        assert!(deletes_word_for(PcStyle, CTRL));
        assert!(!deletes_word_for(PcStyle, Modifiers::NONE));
        assert!(!deletes_word_for(PcStyle, ALT));
    }

    #[test]
    fn command_backspace_on_mac_is_not_a_word_delete() {
        // ⌘⌫ means delete-to-line-start, which is not implemented. Deleting a
        // word instead would remove text the user did not ask to lose, so the
        // chord falls through to a plain single-character delete.
        assert!(!deletes_word_for(Mac, SUPER));
        assert!(!deletes_word_for(Mac, ALT | SUPER));
    }

    #[test]
    fn a_word_step_forward_stops_at_the_word_end_only_on_mac() {
        assert_eq!(forward_word_stop_for(Mac), ForwardWordStop::WordEnd);
        assert_eq!(
            forward_word_stop_for(PcStyle),
            ForwardWordStop::NextWordStart
        );
    }

    #[test]
    fn the_current_convention_matches_the_build_target() {
        if cfg!(target_os = "macos") {
            assert_eq!(TextNavConvention::CURRENT, Mac);
            assert_eq!(caret_step(ALT), CaretStep::Word);
        } else {
            assert_eq!(TextNavConvention::CURRENT, PcStyle);
            assert_eq!(caret_step(CTRL), CaretStep::Word);
            assert_eq!(line_step(CTRL), LineStep::ParagraphStart);
        }
    }
}
