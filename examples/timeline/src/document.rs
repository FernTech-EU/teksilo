// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

//! What the window shows and edits: the session, the view on it, and what is
//! selected. The picture, the keyboard, the menu and the screen reader all go
//! through it.

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::rc::Rc;

use teksilo::core::accesskit::{Action, Role};
use teksilo::prelude::*;

use crate::axes::{self, Axes, clock};
use crate::model::{self, Clip, Edit, LENGTH, RATE, TRACKS};

/// Past this many clips in the view, a screen reader is given the tracks.
const SPOKEN: usize = 500;
/// The key of a track, for a screen reader. A clip has its own.
const TRACK_KEYS: u64 = 1 << 32;
/// How near an edge sticks, in logical points.
const STICKS: f64 = 8.0;

/// `Clone` shares it.
#[derive(Clone)]
pub struct Document {
    clips: Rc<RefCell<Vec<Clip>>>,
    /// Goes up at each change of the clips.
    pub version: Signal<u64>,
    pub axes: Signal<Axes>,
    /// Of the view, in logical points.
    pub size: Signal<Size>,
    pub selected: Signal<BTreeSet<u64>>,
    /// The clips being dragged, as they would be if they were let go now.
    pub dragged: Signal<Option<Rc<Vec<Clip>>>>,
    /// The rectangle being drawn to select, in the view.
    pub marquee: Signal<Option<Rect>>,
    /// The clip being renamed, if one is.
    pub renaming: Signal<Vec<u64>>,
    /// In samples.
    pub playhead: Signal<f64>,
    pub playing: Signal<bool>,
    pub follow: Signal<bool>,
    pub snap: Signal<bool>,
    pub heard: Rc<[Signal<bool>]>,
    /// The view, for what it costs.
    #[cfg(test)]
    pub view: Signal<Option<teksilo::gpu::GpuViewHandle>>,
}

/// Which part of a clip the pointer is on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    Start,
    Body,
    End,
}

impl Document {
    pub fn new() -> Self {
        Self {
            clips: Rc::new(RefCell::new(model::session())),
            version: Signal::new(0),
            axes: Signal::new(axes::start(64.0)),
            size: Signal::new(Size::new(0.0, 0.0)),
            selected: Signal::new(BTreeSet::new()),
            dragged: Signal::new(None),
            marquee: Signal::new(None),
            renaming: Signal::new(Vec::new()),
            playhead: Signal::new(0.0),
            playing: Signal::new(false),
            follow: Signal::new(true),
            snap: Signal::new(true),
            heard: TRACKS.iter().map(|_| Signal::new(true)).collect(),
            #[cfg(test)]
            view: Signal::new(None),
        }
    }

    // ── The view ──

    /// Look at `axes`, kept on the hour and on the tracks.
    pub fn look(&self, [time, tracks]: Axes) {
        let Size { width, height } = self.size.get();
        let axes = [time.within(width), tracks.within(height)];
        if self.axes.get() != axes {
            self.axes.set(axes);
        }
    }

    pub fn zoom(&self, factor: f64, x: f32) {
        let [mut time, tracks] = self.axes.get();
        time.zoom(factor, x, self.size.get().width);
        self.look([time, tracks]);
    }

    /// Zoom on the playhead where it shows, else on the middle.
    pub fn zoom_here(&self, factor: f64) {
        let width = self.size.get().width;
        let x = self.axes.get()[0].at(self.playhead.get());
        let x = if (0.0..=width).contains(&x) {
            x
        } else {
            width / 2.0
        };
        self.zoom(factor, x);
    }

    pub fn show_all(&self) {
        let [time, tracks] = self.axes.get();
        self.look([time.whole(self.size.get().width), tracks]);
    }

    pub fn reveal(&self, clip: &Clip) {
        let Size { width, height } = self.size.get();
        let ([mut time, mut tracks], track) = (self.axes.get(), clip.track as f64);
        time.reveal(clip.start as f64, clip.end() as f64, 24.0, width);
        tracks.reveal(track, track + 1.0, 0.0, height);
        self.look([time, tracks]);
    }

    /// Go to `sample`, and look where it is if it is out of the view.
    pub fn seek(&self, sample: f64) {
        let sample = sample.clamp(0.0, LENGTH as f64);
        self.playhead.set(sample);
        let ([mut time, tracks], width) = (self.axes.get(), self.size.get().width);
        if sample < time.start || sample > time.value(width) {
            time.bring(sample, width * 0.05, width);
            self.look([time, tracks]);
        }
    }

    /// The height of a track, in logical points.
    pub fn lane(&self) -> f32 {
        (1.0 / self.axes.get()[1].per_point) as f32
    }

    // ── The clips ──

    /// Each clip as it shows, those being dragged included.
    pub fn each_shown(&self, mut f: impl FnMut(&Clip)) {
        let dragged = self.dragged.get();
        let mut dragged = dragged.iter().flat_map(|d| d.iter()).peekable();
        for clip in &*self.clips.borrow() {
            f(dragged.next_if(|d| d.key == clip.key).unwrap_or(clip));
        }
    }

    /// Where a clip is in the view, wherever that is.
    pub fn rect(&self, clip: &Clip) -> Rect {
        let [time, tracks] = self.axes.get();
        let (left, right) = (time.at(clip.start as f64), time.at(clip.end() as f64));
        // A line between the tracks stays.
        let (top, height) = (tracks.at(clip.track as f64), self.lane() - 3.0);
        Rect::new(left, top + 1.0, right - left, height)
    }

    pub fn clip(&self, key: u64) -> Option<Clip> {
        self.clips.borrow().get(key as usize).cloned()
    }

    /// The clip at `at`, and which part of it. `reach` is how thick its ends
    /// are.
    pub fn hit(&self, at: Point, reach: f32) -> Option<(Clip, Part)> {
        let mut hit = None;
        self.each_shown(|clip| {
            let rect = self.rect(clip);
            if rect.contains(at) {
                // Its middle half moves it, however short it is.
                let reach = reach.min(rect.width / 4.0);
                let part = if at.x < rect.x + reach {
                    Part::Start
                } else if at.x > rect.x + rect.width - reach {
                    Part::End
                } else {
                    Part::Body
                };
                hit = Some((clip.clone(), part));
            }
        });
        hit
    }

    /// The clips an area of the view touches, be it a line.
    pub fn touching(&self, area: Rect) -> BTreeSet<u64> {
        let mut keys = BTreeSet::new();
        self.each_shown(|clip| {
            let rect = self.rect(clip);
            if rect.x <= area.right()
                && area.x <= rect.right()
                && rect.y <= area.bottom()
                && area.y <= rect.bottom()
            {
                keys.insert(clip.key);
            }
        });
        keys
    }

    pub fn select(&self, keys: BTreeSet<u64>) {
        if self.selected.get() != keys {
            self.selected.set(keys);
        }
    }

    pub fn edited(&self, keys: &BTreeSet<u64>, edit: Edit) -> Option<Vec<Clip>> {
        model::edited(&self.clips.borrow(), keys, edit)
    }

    pub fn change(&self, changed: &[Clip]) {
        for clip in changed {
            self.clips.borrow_mut()[clip.key as usize] = clip.clone();
        }
        self.version.set(self.version.get() + 1);
    }

    /// `sample`, or what is near it: the end of a clip that is not in `moved`,
    /// the playhead, the grid.
    pub fn stuck(&self, sample: f64, moved: &BTreeSet<u64>) -> f64 {
        if !self.snap.get() {
            return sample;
        }
        let [time, _] = self.axes.get();
        let grid = axes::grid(&time) as f64;
        let mut near = vec![(sample / grid).round() * grid, self.playhead.get().round()];
        for clip in self.clips.borrow().iter() {
            if !moved.contains(&clip.key) {
                near.extend([clip.start as f64, clip.end() as f64]);
            }
        }
        near.into_iter()
            .min_by(|a, b| (a - sample).abs().total_cmp(&(b - sample).abs()))
            .filter(|to| (to - sample).abs() < STICKS * time.per_point)
            .unwrap_or(sample)
    }

    /// The clip next to `from` on its track, or the nearest one on the next
    /// track that has any, wherever it is in the hour.
    pub fn beside(&self, from: u64, key: Key) -> Option<Clip> {
        let clips = self.clips.borrow();
        let from = clips.get(from as usize)?;
        let on = |track| clips.iter().filter(move |c| c.track == track);
        let next = match key {
            Key::ArrowLeft => on(from.track)
                .filter(|c| c.start < from.start)
                .max_by_key(|c| c.start),
            Key::ArrowRight => on(from.track)
                .filter(|c| c.start > from.start)
                .min_by_key(|c| c.start),
            Key::ArrowUp | Key::ArrowDown => {
                let up = key == Key::ArrowUp;
                let mut tracks = if up {
                    (0..from.track).collect::<Vec<_>>()
                } else {
                    (from.track + 1..TRACKS.len()).rev().collect()
                };
                std::iter::from_fn(|| tracks.pop())
                    .find_map(|t| on(t).min_by_key(|c| c.start.abs_diff(from.start)))
            }
            _ => None,
        };
        next.cloned()
    }

    // ── For a screen reader and the keyboard ──

    /// The clips in the view within their tracks, or the tracks alone when there
    /// are too many clips to go through.
    pub fn objects(&self) -> AccessObjects {
        let doc = self.clone();
        AccessObjects::new(move |view| doc.list(view))
            .follow(&self.axes)
            .follow(&self.dragged)
            .update_on(&self.version)
            .update_on(&self.selected)
    }

    /// The track an object stands for, where the tracks are listed alone.
    pub fn track_of(key: u64) -> Option<usize> {
        key.checked_sub(TRACK_KEYS).map(|track| track as usize)
    }

    /// The clips in a view of this size, by track, each with where it is.
    fn in_view(&self, view: Size) -> Vec<Vec<(Clip, Rect)>> {
        let all = Rect::new(0.0, 0.0, view.width, view.height);
        let mut on = vec![Vec::new(); TRACKS.len()];
        self.each_shown(|clip| {
            if let Some(seen) = overlap(self.rect(clip), all) {
                on[clip.track].push((clip.clone(), seen));
            }
        });
        on
    }

    /// Whether the view shows too many clips to go through them.
    pub fn crowded(&self) -> bool {
        let on = self.in_view(self.size.get());
        on.iter().map(Vec::len).sum::<usize>() > SPOKEN
    }

    fn list(&self, view: Size) -> Vec<AccessObject> {
        let on = self.in_view(view);
        let grouped = on.iter().map(Vec::len).sum::<usize>() > SPOKEN;
        let mut count = [0; TRACKS.len()];
        self.each_shown(|clip| count[clip.track] += 1);
        let mut objects = Vec::new();
        for (track, mut clips) in on.into_iter().enumerate() {
            let Some(first) = clips.first() else { continue };
            let (key, y) = (TRACK_KEYS + track as u64, first.1.y);
            if grouped {
                let name = format!("{}, {} clips", TRACKS[track], count[track]);
                let height = first.1.height;
                objects.push(
                    AccessObject::new(key, Role::ListItem, name)
                        .description("Enter shows its clips")
                        .bounds(Rect::new(0.0, y, view.width, height))
                        .action(Action::Click),
                );
                continue;
            }
            objects.push(AccessObject::new(key, Role::ListBox, TRACKS[track]));
            clips.sort_by_key(|(clip, _)| clip.start);
            let selected = self.selected.get();
            objects.extend(clips.into_iter().map(|(clip, seen)| {
                AccessObject::new(clip.key, Role::ListBoxOption, clip.name.as_str())
                    .value(self.said(&clip))
                    .within(key)
                    .bounds(seen)
                    .selected(selected.contains(&clip.key))
                    .action(Action::Click)
            }));
        }
        objects
    }

    /// Where a clip is and how long, as heard.
    fn said(&self, clip: &Clip) -> String {
        let step = axes::grid(&self.axes.get()[0]);
        let length = clip.length as f64 / RATE;
        format!("at {}, {length:.1} seconds", clock(clip.start as f64, step))
    }
}

/// What two rectangles have in common.
fn overlap(a: Rect, b: Rect) -> Option<Rect> {
    let (x, y) = (a.x.max(b.x), a.y.max(b.y));
    let (width, height) = (a.right().min(b.right()) - x, a.bottom().min(b.bottom()) - y);
    (width > 0.0 && height > 0.0).then(|| Rect::new(x, y, width, height))
}
