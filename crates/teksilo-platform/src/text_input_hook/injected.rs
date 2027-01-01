// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

//! Characters a program types as keystrokes, on Windows: the half that needs
//! no platform.
//!
//! `SendInput` with `KEYEVENTF_UNICODE` (a text expander, an on-screen
//! keyboard, a remote desktop) sends one press of `VK_PACKET` per UTF-16 unit,
//! each followed by a `WM_CHAR` with that unit. winit reports the character of
//! a press as its text, with two gaps. A character past U+FFFF (an emoji) is
//! two presses with half of it each, and half a character is no text: both
//! arrive without any. And a press while Ctrl is held has the text of its key,
//! which `VK_PACKET` has none of. [`InjectedUnits`] watches the same messages,
//! puts the halves back together and keeps the character.

#![cfg_attr(
    not(target_os = "windows"),
    allow(dead_code, reason = "only Windows types characters as keystrokes")
)]

/// `VK_PACKET`, the virtual key of a typed UTF-16 unit.
const VK_PACKET: u32 = 0xE7;

/// The halves seen so far.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(crate) struct InjectedUnits {
    /// The last press was of `VK_PACKET`.
    packet: bool,
    /// The first half of a character, waiting for the second.
    high: Option<u16>,
    /// The character the last press completed.
    completed: Option<char>,
}

impl InjectedUnits {
    /// The window got `WM_KEYDOWN` for the virtual key `vk`.
    pub(crate) fn key_down(&mut self, vk: u32) {
        self.packet = vk == VK_PACKET;
        self.completed = None;
        if !self.packet {
            self.high = None;
        }
    }

    /// The window got `WM_CHAR` with `unit`.
    pub(crate) fn char(&mut self, unit: u16) {
        if !self.packet {
            return;
        }
        let high = self.high.take();
        match unit {
            0xD800..=0xDBFF => self.high = Some(unit),
            0xDC00..=0xDFFF => {
                self.completed = high
                    .and_then(|high| char::decode_utf16([high, unit]).next())
                    .and_then(Result::ok);
            }
            _ => self.completed = char::from_u32(unit.into()),
        }
    }

    /// The character the press being handled completed, once.
    pub(crate) fn take(&mut self) -> Option<char> {
        self.completed.take()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const KEY_A: u32 = 0x41;

    fn press(units: &mut InjectedUnits, vk: u32, unit: u16) -> Option<char> {
        units.key_down(vk);
        units.char(unit);
        units.take()
    }

    #[test]
    fn two_halves_make_their_character_at_the_second_press() {
        let mut units = InjectedUnits::default();
        for _ in 0..2 {
            assert_eq!(press(&mut units, VK_PACKET, 0xD83D), None);
            assert_eq!(press(&mut units, VK_PACKET, 0xDE00), Some('\u{1F600}'));
            assert_eq!(units.take(), None, "given once");
        }
    }

    #[test]
    fn a_whole_character_is_given_too() {
        let mut units = InjectedUnits::default();
        assert_eq!(press(&mut units, VK_PACKET, 0xE9), Some('é'));
        assert_eq!(press(&mut units, KEY_A, 0x61), None, "a key's is winit's");
    }

    #[test]
    fn a_half_without_the_other_makes_nothing() {
        let mut units = InjectedUnits::default();
        assert_eq!(press(&mut units, VK_PACKET, 0xDE00), None);
        assert_eq!(press(&mut units, VK_PACKET, 0xD83D), None);
        assert_eq!(press(&mut units, VK_PACKET, 0xE9), Some('é'));
        assert_eq!(press(&mut units, VK_PACKET, 0xDE00), None);
        // A key of the keyboard in between ends the character.
        assert_eq!(press(&mut units, VK_PACKET, 0xD83D), None);
        assert_eq!(press(&mut units, KEY_A, 0x61), None);
        assert_eq!(press(&mut units, VK_PACKET, 0xDE00), None);
    }
}
