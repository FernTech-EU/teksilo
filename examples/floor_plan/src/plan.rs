// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

//! What the plan holds: 35 streets of terraced houses, over 100 000 pieces of
//! wall. It knows nothing of the screen nor of the GPU.

use std::cell::{Ref, RefCell};
use std::collections::BTreeSet;
use std::ops::Range;
use std::rc::Rc;

use teksilo::prelude::*;

/// One unit of the plan is 2 cm: what a wall is moved by, and a point of the
/// screen at a zoom of 1.
const CM: f32 = 2.0;

pub const STREETS: usize = 35;
/// Houses in a street, in terraces of 8.
pub const NUMBERS: usize = 96;
const TERRACE: usize = 8;
const HOUSE_WIDTH: f32 = 800.0 / CM;
/// A house and its garden.
const HOUSE_DEPTH: f32 = 1300.0 / CM;
const TERRACE_PITCH: f32 = 7200.0 / CM;
const STREET_PITCH: f32 = 1800.0 / CM;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u32)]
pub enum Kind {
    Bearing = 0,
    Partition = 1,
    Window = 2,
    Door = 3,
    Fence = 4,
}

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Kind::Bearing => "Bearing wall",
            Kind::Partition => "Partition",
            Kind::Window => "Window",
            Kind::Door => "Door",
            Kind::Fence => "Fence",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Wall {
    pub rect: Rect,
    pub kind: Kind,
}

impl Wall {
    /// Its longer side, in centimetres.
    pub fn length(&self) -> u32 {
        (self.rect.width.max(self.rect.height) * CM).round() as u32
    }

    /// "3.20 m by 0.20 m".
    pub fn size(&self) -> String {
        let thin = (self.rect.width.min(self.rect.height) * CM).round() as u32;
        format!("{} m by {} m", metres(self.length()), metres(thin))
    }

    pub fn says(&self) -> String {
        format!("{}, {}", self.kind.name(), self.size())
    }
}

pub fn metres(cm: u32) -> String {
    format!("{}.{:02}", cm / 100, cm % 100)
}

pub struct House {
    pub origin: Point,
    /// Every other house is the other way round, so that the kitchens touch.
    pub mirrored: bool,
    pub walls: Range<usize>,
}

#[derive(Clone, Copy)]
pub enum Pattern {
    Boards = 0,
    Tiles = 1,
    SmallTiles = 2,
    Grass = 3,
}

pub struct Room {
    pub name: &'static str,
    pub pattern: Pattern,
    /// In centimetres from the corner of the house.
    pub corners: &'static [(f32, f32)],
    /// Where its name is.
    pub name_at: (f32, f32),
}

/// The living room comes after the kitchen and the bathroom, which are in the
/// rectangle around it: see the hatches of `drawing`.
#[rustfmt::skip]
pub const ROOMS: [Room; 7] = {
    use Pattern::*;
    [
        Room { name: "Bedroom 1", pattern: Boards, name_at: (155.0, 200.0),
            corners: &[(10.0, 30.0), (300.0, 30.0), (300.0, 350.0), (10.0, 350.0)] },
        Room { name: "Hall", pattern: Tiles, name_at: (405.0, 240.0),
            corners: &[(310.0, 30.0), (500.0, 30.0), (500.0, 350.0), (310.0, 350.0)] },
        Room { name: "Bedroom 2", pattern: Boards, name_at: (650.0, 200.0),
            corners: &[(510.0, 30.0), (790.0, 30.0), (790.0, 350.0), (510.0, 350.0)] },
        Room { name: "Bathroom", pattern: SmallTiles, name_at: (110.0, 680.0),
            corners: &[(10.0, 510.0), (210.0, 510.0), (210.0, 770.0), (10.0, 770.0)] },
        Room { name: "Kitchen", pattern: Tiles, name_at: (360.0, 680.0),
            corners: &[(220.0, 510.0), (500.0, 510.0), (500.0, 770.0), (220.0, 770.0)] },
        Room { name: "Living room", pattern: Boards, name_at: (650.0, 560.0),
            corners: &[(10.0, 360.0), (790.0, 360.0), (790.0, 770.0), (510.0, 770.0),
                (510.0, 500.0), (10.0, 500.0)] },
        Room { name: "Garden", pattern: Grass, name_at: (400.0, 1060.0),
            corners: &[(2.0, 800.0), (798.0, 800.0), (798.0, 1294.0), (2.0, 1294.0)] },
    ]
};

/// The pieces of one house: left, top, right and bottom in centimetres.
#[rustfmt::skip]
const PIECES: [([f32; 4], Kind); 30] = {
    use Kind::*;
    [
        // On the street.
        ([10.0, 0.0, 80.0, 30.0], Bearing),
        ([80.0, 0.0, 230.0, 30.0], Window),
        ([230.0, 0.0, 360.0, 30.0], Bearing),
        ([360.0, 0.0, 450.0, 30.0], Door),
        ([450.0, 0.0, 580.0, 30.0], Bearing),
        ([580.0, 0.0, 730.0, 30.0], Window),
        ([730.0, 0.0, 790.0, 30.0], Bearing),
        // On the garden.
        ([10.0, 770.0, 80.0, 800.0], Bearing),
        ([80.0, 770.0, 140.0, 800.0], Window),
        ([140.0, 770.0, 270.0, 800.0], Bearing),
        ([270.0, 770.0, 430.0, 800.0], Window),
        ([430.0, 770.0, 580.0, 800.0], Bearing),
        ([580.0, 770.0, 670.0, 800.0], Door),
        ([670.0, 770.0, 790.0, 800.0], Bearing),
        // Between the bedrooms and the living room.
        ([10.0, 350.0, 210.0, 360.0], Partition),
        ([210.0, 350.0, 290.0, 360.0], Door),
        ([290.0, 350.0, 330.0, 360.0], Partition),
        ([330.0, 350.0, 410.0, 360.0], Door),
        ([410.0, 350.0, 520.0, 360.0], Partition),
        ([520.0, 350.0, 600.0, 360.0], Door),
        ([600.0, 350.0, 790.0, 360.0], Partition),
        ([300.0, 30.0, 310.0, 350.0], Partition),
        ([500.0, 30.0, 510.0, 350.0], Partition),
        // Around the bathroom and the kitchen.
        ([10.0, 500.0, 60.0, 510.0], Partition),
        ([60.0, 500.0, 140.0, 510.0], Door),
        ([140.0, 500.0, 300.0, 510.0], Partition),
        ([300.0, 500.0, 380.0, 510.0], Door),
        ([380.0, 500.0, 500.0, 510.0], Partition),
        ([210.0, 510.0, 220.0, 770.0], Partition),
        ([500.0, 500.0, 510.0, 770.0], Partition),
    ]
};

fn rect([left, top, right, bottom]: [f32; 4]) -> Rect {
    Rect::new(left, top, right - left, bottom - top)
}

fn placed(piece: Rect, at: Point) -> Rect {
    Rect::new(
        piece.x / CM + at.x,
        piece.y / CM + at.y,
        piece.width / CM,
        piece.height / CM,
    )
}

fn build() -> (Vec<Wall>, Vec<House>) {
    let (mut walls, mut houses) = (Vec::new(), Vec::new());
    for street in 0..STREETS {
        for number in 0..NUMBERS {
            let (terrace, place) = (number / TERRACE, number % TERRACE);
            let origin = Point::new(
                terrace as f32 * TERRACE_PITCH + place as f32 * HOUSE_WIDTH,
                street as f32 * STREET_PITCH,
            );
            let mirrored = place % 2 == 1;
            let first = walls.len();
            let mut add = |piece: Rect, kind| {
                walls.push(Wall {
                    rect: placed(piece, origin),
                    kind,
                });
            };
            for (piece, kind) in PIECES {
                let mut piece = rect(piece);
                if mirrored {
                    piece.x = 800.0 - piece.x - piece.width;
                }
                add(piece, kind);
            }
            // The neighbours share the walls between them, which the last house
            // of a terrace closes.
            let sides: &[f32] = if place + 1 == TERRACE {
                &[0.0, 800.0]
            } else {
                &[0.0]
            };
            for x in sides {
                add(rect([x - 10.0, 0.0, x + 10.0, 800.0]), Kind::Bearing);
                add(rect([x - 2.0, 800.0, x + 2.0, 1300.0]), Kind::Fence);
            }
            add(rect([2.0, 1294.0, 798.0, 1300.0]), Kind::Fence);
            houses.push(House {
                origin,
                mirrored,
                walls: first..walls.len(),
            });
        }
    }
    (walls, houses)
}

/// The cells of the sheet the labels are drawn on, less the names of the rooms.
pub const LENGTHS: usize = crate::labels::CELLS - ROOMS.len();

/// The plan, shared by everything that shows or changes it: `Clone` is the same
/// plan.
#[derive(Clone)]
pub struct Plan(Rc<Inner>);

struct Inner {
    walls: RefCell<Vec<Wall>>,
    houses: Vec<House>,
    /// The walls being edited, which are in the scene and not in the drawing.
    lifted: RefCell<BTreeSet<usize>>,
    /// What the GPU does not have yet.
    changed: RefCell<Vec<usize>>,
    /// The lengths that have a label, in centimetres.
    lengths: RefCell<Vec<u32>>,
    version: Signal<u64>,
    /// Changes when `lengths` does.
    labels: Signal<u64>,
}

impl Plan {
    pub fn new() -> Self {
        let (walls, houses) = build();
        let plan = Self(Rc::new(Inner {
            walls: RefCell::new(walls),
            houses,
            lifted: RefCell::default(),
            changed: RefCell::default(),
            lengths: RefCell::default(),
            version: Signal::new(0),
            labels: Signal::new(0),
        }));
        plan.label_all();
        plan
    }

    /// The walls are not where they were, or one was lifted or put back.
    pub fn version(&self) -> &Signal<u64> {
        &self.0.version
    }

    pub fn labels(&self) -> &Signal<u64> {
        &self.0.labels
    }

    pub fn walls(&self) -> Ref<'_, Vec<Wall>> {
        self.0.walls.borrow()
    }

    pub fn wall(&self, wall: usize) -> Wall {
        self.0.walls.borrow()[wall]
    }

    pub fn houses(&self) -> &[House] {
        &self.0.houses
    }

    pub fn is_lifted(&self, wall: usize) -> bool {
        self.0.lifted.borrow().contains(&wall)
    }

    /// Take a wall out of the drawing, to edit it.
    pub fn lift(&self, wall: usize) {
        self.0.lifted.borrow_mut().insert(wall);
        self.touch(wall);
    }

    /// Put it back, where it is now.
    pub fn put_back(&self, wall: usize, rect: Rect) {
        self.0.lifted.borrow_mut().remove(&wall);
        self.0.walls.borrow_mut()[wall].rect = rect;
        let length = self.wall(wall).length();
        let known = self.0.lengths.borrow().contains(&length);
        if !known {
            if self.0.lengths.borrow().len() < LENGTHS {
                self.0.lengths.borrow_mut().push(length);
            } else {
                // The sheet is full: keep what is still on the plan.
                self.label_all();
                *self.0.changed.borrow_mut() = (0..self.walls().len()).collect();
            }
            self.0.labels.set(self.0.labels.get() + 1);
        }
        self.touch(wall);
    }

    /// A plan with more different lengths than the sheet has cells shows the
    /// shortest ones.
    fn label_all(&self) {
        let used: BTreeSet<u32> = self.walls().iter().map(Wall::length).collect();
        *self.0.lengths.borrow_mut() = used.into_iter().take(LENGTHS).collect();
    }

    fn touch(&self, wall: usize) {
        self.0.changed.borrow_mut().push(wall);
        self.0.version.set(self.0.version.get() + 1);
    }

    /// What changed since the last call.
    pub fn take_changed(&self) -> Vec<usize> {
        self.0.changed.take()
    }

    /// The lengths that have a label, in the order of their cells.
    pub fn lengths(&self) -> Ref<'_, Vec<u32>> {
        self.0.lengths.borrow()
    }

    /// Everything.
    pub fn extent(&self) -> Rect {
        let last = self.0.houses.last().expect("there are houses").origin;
        Rect::new(0.0, 0.0, last.x + HOUSE_WIDTH, last.y + HOUSE_DEPTH)
    }

    pub fn house_rect(&self, house: usize) -> Rect {
        let Point { x, y } = self.0.houses[house].origin;
        Rect::new(x, y, HOUSE_WIDTH, HOUSE_DEPTH)
    }

    pub fn street_rect(&self, street: usize) -> Rect {
        let y = street as f32 * STREET_PITCH;
        Rect::new(0.0, y, self.extent().width, HOUSE_DEPTH)
    }

    /// The houses that touch a part of the plan, from the first street on.
    pub fn houses_in(&self, area: Rect) -> impl Iterator<Item = usize> + use<'_> {
        let streets = between(area.y, area.y + area.height, STREET_PITCH, STREETS);
        let terraces = NUMBERS / TERRACE;
        let terraces = between(area.x, area.x + area.width, TERRACE_PITCH, terraces);
        streets
            .flat_map(move |street| {
                let first = street * NUMBERS;
                first + terraces.start * TERRACE..first + terraces.end * TERRACE
            })
            .filter(move |&house| touches(self.house_rect(house), area))
    }
}

pub fn touches(a: Rect, b: Rect) -> bool {
    a.x < b.right() && b.x < a.right() && a.y < b.bottom() && b.y < a.bottom()
}

/// Which ones of `count` places, `pitch` apart, are between two others.
fn between(from: f32, to: f32, pitch: f32, count: usize) -> Range<usize> {
    let first = ((from / pitch).floor().max(0.0) as usize).min(count);
    let end = ((to / pitch).floor() + 1.0).max(0.0) as usize;
    first..end.clamp(first, count)
}

/// "Street 3, number 12".
pub fn address(house: usize) -> String {
    format!(
        "Street {}, number {}",
        house / NUMBERS + 1,
        house % NUMBERS + 1
    )
}
