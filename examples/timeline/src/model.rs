// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

//! The tracks, the clips and what can be done with them, without a window.

use std::collections::BTreeSet;

/// Samples in one second.
pub const RATE: f64 = 48_000.0;
/// One hour.
pub const LENGTH: i64 = 3600 * RATE as i64;
/// How many clips there are to begin with.
pub const CLIPS: usize = 2000;
/// A clip is never shorter than fifty milliseconds.
pub const SHORTEST: i64 = LENGTH / 3600 / 20;

pub const TRACKS: [&str; 24] = [
    "Kick",
    "Snare",
    "Hi-hat",
    "Toms",
    "Overheads",
    "Room",
    "Bass DI",
    "Bass amp",
    "Guitar left",
    "Guitar right",
    "Guitar solo",
    "Acoustic",
    "Piano",
    "Organ",
    "Synth pad",
    "Synth lead",
    "Strings",
    "Brass",
    "Lead vocal",
    "Vocal double",
    "Choir high",
    "Choir low",
    "Percussion",
    "Effects",
];

/// A piece of sound on a track. Two clips of one track never overlap.
#[derive(Debug, Clone, PartialEq)]
pub struct Clip {
    /// Its place in the list, which never changes.
    pub key: u64,
    pub name: String,
    pub track: usize,
    /// In samples from the beginning of the hour.
    pub start: i64,
    pub length: i64,
    /// Which computed sound it plays, over and over.
    pub sound: usize,
    /// The sample of that sound its start plays.
    pub offset: i64,
}

impl Clip {
    pub fn end(&self) -> i64 {
        self.start + self.length
    }
}

/// A change of some clips, by a number of samples.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Edit {
    Move {
        by: i64,
        tracks: i32,
    },
    /// Move the start alone: the sound stays where it is.
    Start {
        by: i64,
    },
    End {
        by: i64,
    },
}

/// The 2000 clips, spread over the tracks.
pub fn session() -> Vec<Clip> {
    let mut clips = Vec::with_capacity(CLIPS);
    for (track, name) in TRACKS.iter().enumerate() {
        let count = CLIPS / TRACKS.len() + usize::from(track < CLIPS % TRACKS.len());
        let slot = LENGTH / count as i64;
        for n in 0..count {
            let key = clips.len() as u64;
            // Any even spread will do, as long as it is the same every time.
            let random = key.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 32;
            let part = |bits: u64| (bits & 0xFF) as i64;
            clips.push(Clip {
                key,
                name: format!("{name} {}", n + 1),
                track,
                start: slot * n as i64 + slot / 4 * part(random) / 256,
                length: slot * 2 / 5 + slot / 3 * part(random >> 8) / 256,
                sound: track % crate::sound::SOUNDS,
                offset: 0,
            });
        }
    }
    clips
}

/// The clips in `keys` after `edit`, in the order of their keys. An edit goes as
/// far as there is room: a move stays in the hour and on the tracks, a trim
/// stops at a neighbor. `None` when nothing would change, or when a moved clip
/// would be over another.
pub fn edited(clips: &[Clip], keys: &BTreeSet<u64>, edit: Edit) -> Option<Vec<Clip>> {
    let mut changed: Vec<Clip> = keys
        .iter()
        .map(|&key| clips[key as usize].clone())
        .collect();
    match edit {
        Edit::Move { by, tracks } => {
            let first = changed.iter().map(|c| c.start).min()?;
            let last = changed.iter().map(Clip::end).max()?;
            let by = by.clamp(-first, LENGTH - last);
            let above = changed.iter().map(|c| c.track).min()? as i32;
            let below = TRACKS.len() as i32 - 1 - changed.iter().map(|c| c.track).max()? as i32;
            let tracks = tracks.clamp(-above, below);
            for clip in &mut changed {
                clip.start += by;
                clip.track = (clip.track as i32 + tracks) as usize;
            }
            let still = clips.iter().filter(|c| !keys.contains(&c.key));
            let order = in_order(still.chain(&changed));
            if order
                .windows(2)
                .any(|two| two[0].track == two[1].track && two[0].end() > two[1].start)
            {
                return None;
            }
        }
        Edit::Start { by } | Edit::End { by } => {
            let order = in_order(clips);
            for clip in &mut changed {
                let here = order
                    .binary_search_by_key(&(clip.track, clip.start), |c| (c.track, c.start))
                    .ok()?;
                let beside = |at: usize| order.get(at).filter(|c| c.track == clip.track);
                if matches!(edit, Edit::Start { .. }) {
                    let room = here.checked_sub(1).and_then(beside).map_or(0, |c| c.end());
                    let by = by.clamp(room - clip.start, clip.length - SHORTEST);
                    clip.start += by;
                    clip.length -= by;
                    clip.offset += by;
                } else {
                    let room = beside(here + 1).map_or(LENGTH, |c| c.start);
                    clip.length += by.clamp(SHORTEST - clip.length, room - clip.end());
                }
            }
        }
    }
    let same = changed.iter().all(|c| *c == clips[c.key as usize]);
    (!same).then_some(changed)
}

/// Track after track, each from its beginning.
fn in_order<'a>(clips: impl IntoIterator<Item = &'a Clip>) -> Vec<&'a Clip> {
    let mut order: Vec<&Clip> = clips.into_iter().collect();
    order.sort_unstable_by_key(|c| (c.track, c.start));
    order
}

#[cfg(test)]
mod tests {
    use super::*;

    fn apart(clips: &[Clip]) {
        for track in 0..TRACKS.len() {
            let mut on: Vec<&Clip> = clips.iter().filter(|c| c.track == track).collect();
            on.sort_by_key(|c| c.start);
            for pair in on.windows(2) {
                assert!(pair[0].end() <= pair[1].start, "{pair:?}");
            }
            for clip in on {
                assert!(clip.start >= 0 && clip.end() <= LENGTH && clip.length >= SHORTEST);
            }
        }
    }

    fn edit_of(clips: &[Clip], keys: &[u64], edit: Edit) -> Option<Vec<Clip>> {
        edited(clips, &keys.iter().copied().collect(), edit)
    }

    fn after(clips: &[Clip], keys: &[u64], edit: Edit) -> Vec<Clip> {
        let mut clips = clips.to_vec();
        for clip in edit_of(&clips, keys, edit).into_iter().flatten() {
            let at = clip.key as usize;
            clips[at] = clip;
        }
        clips
    }

    #[test]
    fn two_clips_of_a_track_never_overlap_whatever_is_done_to_them() {
        let mut clips = session();
        assert_eq!(clips.len(), CLIPS);
        apart(&clips);
        let far = [1, 48_000, 700_000, LENGTH];
        for (n, by) in far.into_iter().flat_map(|by| [by, -by]).enumerate() {
            for key in (0..CLIPS as u64).step_by(37) {
                let keys = [key, (key + 5) % CLIPS as u64];
                let tracks = n as i32 % 5 - 2;
                clips = after(&clips, &keys, Edit::Move { by, tracks });
                clips = after(&clips, &keys, Edit::Start { by });
                clips = after(&clips, &keys, Edit::End { by });
            }
            apart(&clips);
        }
    }

    #[test]
    fn trimming_the_start_leaves_the_sound_where_it_is() {
        let clips = session();
        let before = &clips[3];
        let trimmed = &edit_of(&clips, &[3], Edit::Start { by: 4800 }).unwrap()[0];
        assert_eq!(trimmed.end(), before.end());
        assert_eq!(
            trimmed.offset - trimmed.start,
            before.offset - before.start,
            "what plays at a time is the same"
        );
    }

    #[test]
    fn an_edit_with_no_room_is_none() {
        let clips = session();
        let up = Edit::Move { by: 0, tracks: -1 };
        assert_eq!(edit_of(&clips, &[0], up), None, "it is on the first track");
        let over = clips[1].start - clips[0].start;
        let onto = Edit::Move {
            by: over,
            tracks: 0,
        };
        assert_eq!(edit_of(&clips, &[0], onto), None);
    }
}
