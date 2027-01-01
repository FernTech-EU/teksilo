// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

//! A scan of a village square: points on the ground, the houses, a tower and
//! the trees, in tiles. A thread makes them here, where an application reads
//! them from files.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use teksilo::core::event_source::{EventSource, SubscriptionHandle};
use teksilo::gpu::kit::Orbit;
use teksilo::gpu::kit::pick::Ray;
use teksilo::prelude::{Point, Size};

/// The corner of the site, in a national grid in meters: there, an `f32` counts
/// by half a meter.
pub const SITE: [f64; 3] = [652_000.0, 6_862_000.0, 35.0];
/// How large it is, and how high the tower is, in meters.
pub const SIDE: f32 = 160.0;
pub const HIGHEST: f32 = 42.0;
/// Tiles in a row.
const TILES: usize = 8;

/// One point, from the origin of its tile.
#[derive(Debug, Clone, Copy)]
pub struct Dot {
    pub at: [f32; 3],
    /// How much light it sends back, to 1.
    pub light: f32,
}

/// The points of a part of the site.
#[derive(Debug)]
pub struct Tile {
    pub origin: [f64; 3],
    pub dots: Vec<Dot>,
    min: [f32; 3],
    max: [f32; 3],
}

impl Tile {
    fn new(origin: [f64; 3], dots: Vec<Dot>) -> Self {
        let bound = |by: fn(f32, f32) -> f32, from: f32| {
            let least = |axis: usize| dots.iter().map(|dot| dot.at[axis]).fold(from, by);
            [least(0), least(1), least(2)]
        };
        Self {
            min: bound(f32::min, f32::INFINITY),
            max: bound(f32::max, f32::NEG_INFINITY),
            origin,
            dots,
        }
    }

    /// The point `ray` comes to first, with how far along it is. `reach` is how
    /// far beside it still counts, a meter before the eye.
    fn nearest(&self, ray: &Ray, reach: f32) -> Option<(f32, [f64; 3])> {
        let ray = ray.from_origin(self.origin);
        let (from, to) = (ray.from.map(|v| v as f32), ray.direction.map(|v| v as f32));
        if !self.meets(from, to, reach) {
            return None;
        }
        let mut nearest = (f32::INFINITY, None);
        for dot in &self.dots {
            let to_it = [0, 1, 2].map(|n| dot.at[n] - from[n]);
            let along = dot3(to_it, to);
            let beside = dot3(to_it, to_it) - along * along;
            let most = reach * along;
            if along <= 0.0 || beside > most * most {
                continue;
            }
            // Of those of one surface, the one in the middle.
            let score = along * (1.0 + 0.01 * (beside.max(0.0).sqrt() / most));
            if score < nearest.0 {
                nearest = (score, Some(dot.at));
            }
        }
        let (along, at) = nearest;
        at.map(|at| (along, [0, 1, 2].map(|n| self.origin[n] + f64::from(at[n]))))
    }

    /// Whether some of it may show in a view of this size.
    pub fn shows(&self, camera: &Orbit, size: Size) -> bool {
        let ray = camera.ray(Point::new(size.width / 2.0, size.height / 2.0), size);
        let Some(per_meter) = camera.points_per_unit(ray.at(1.0), size) else {
            return true;
        };
        // All that is in the view is in the cone around it.
        let corner = size.width.hypot(size.height) / 2.0;
        let ray = ray.from_origin(self.origin);
        let (from, to) = (ray.from.map(|v| v as f32), ray.direction.map(|v| v as f32));
        self.meets(from, to, corner / per_meter as f32)
    }

    /// Whether a ray comes near its box, which spares most of the tiles.
    fn meets(&self, from: [f32; 3], to: [f32; 3], reach: f32) -> bool {
        let size = [0, 1, 2].map(|n| self.max[n] - self.min[n]);
        let middle = [0, 1, 2].map(|n| (self.min[n] + self.max[n]) * 0.5 - from[n]);
        let radius = dot3(size, size).sqrt() * 0.5;
        let along = dot3(middle, to);
        let beside = (dot3(middle, middle) - along * along).max(0.0).sqrt();
        along > -radius && beside <= radius + reach * (along + radius)
    }
}

fn dot3(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// The point of these tiles that `ray` comes to first.
pub fn nearest(tiles: &[Arc<Tile>], ray: &Ray, reach: f32) -> Option<[f64; 3]> {
    let found = tiles.iter().filter_map(|tile| tile.nearest(ray, reach));
    found.min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, at)| at)
}

// ── The thread ──

/// Makes the tiles on a thread of its own, as soon as something listens.
#[derive(Debug, Clone, Copy)]
pub struct Scanner {
    /// How many points there are in all.
    pub points: usize,
}

/// Asks the thread to stop.
struct Stop(Arc<AtomicBool>);

impl Drop for Stop {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Relaxed);
    }
}

impl EventSource for Scanner {
    type Origin = ();
    type Event = Arc<Tile>;

    fn subscribe(
        &self,
        (): (),
        callback: Arc<dyn Fn(Arc<Tile>) + Send + Sync>,
    ) -> SubscriptionHandle {
        let (stop, points) = (Arc::new(AtomicBool::new(false)), self.points);
        let stopped = stop.clone();
        std::thread::spawn(move || {
            scan(points)
                .take_while(|_| !stopped.load(Ordering::Relaxed))
                .for_each(|tile| callback(Arc::new(tile)));
        });
        SubscriptionHandle::new(Stop(stop))
    }
}

// ── The square ──

/// A piece of a surface: a parallelogram, or half of one.
struct Piece {
    at: [f32; 3],
    sides: [[f32; 3]; 2],
    triangle: bool,
    ground: bool,
}

impl Piece {
    fn area(&self) -> f32 {
        let area = dot3(self.normal(), self.normal()).sqrt();
        if self.triangle { area * 0.5 } else { area }
    }

    fn normal(&self) -> [f32; 3] {
        let [a, b] = self.sides;
        [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ]
    }

    /// Between 0 and 1, turned to the sun or away from it.
    fn light(&self) -> f32 {
        let normal = self.normal();
        let length = dot3(normal, normal).sqrt().max(1e-6);
        0.7 + 0.3 * (dot3(normal, [0.45, -0.35, 0.82]) / length)
    }
}

/// Numbers that look random and are the same at each run.
struct Dice(u64);

impl Dice {
    /// From 0 to 1.
    fn roll(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 40) as f32 / (1u64 << 24) as f32
    }
}

fn ground(x: f32, y: f32) -> f32 {
    (x * 0.03).sin() * 1.2 + (y * 0.045).cos() * 0.8 + x * 0.01
}

/// x, y, width, depth, height of the walls and of the roof over them.
const HOUSES: [[f32; 6]; 9] = [
    [12.0, 14.0, 26.0, 10.0, 6.5, 4.0],
    [46.0, 12.0, 18.0, 11.0, 7.5, 4.5],
    [72.0, 15.0, 30.0, 10.0, 6.0, 3.5],
    [112.0, 20.0, 12.0, 28.0, 8.0, 4.5],
    [14.0, 44.0, 11.0, 34.0, 7.0, 4.0],
    [16.0, 92.0, 12.0, 24.0, 6.0, 4.0],
    [48.0, 120.0, 34.0, 12.0, 7.0, 4.5],
    [114.0, 62.0, 13.0, 30.0, 6.5, 4.0],
    // The nave, beside the tower.
    [66.0, 62.0, 28.0, 13.0, 11.0, 7.0],
];
const TOWER: [f32; 6] = [58.0, 64.0, 8.0, 9.0, 27.0, 15.0];

/// Cut a parallelogram in pieces of two meters at most.
fn cut(pieces: &mut Vec<Piece>, at: [f32; 3], sides: [[f32; 3]; 2], is_ground: bool) {
    let counts = sides.map(|side| (dot3(side, side).sqrt() / 2.0).ceil().max(1.0));
    let steps = [0, 1].map(|n: usize| sides[n].map(|v| v / counts[n]));
    for i in 0..counts[0] as usize {
        for j in 0..counts[1] as usize {
            let (i, j) = (i as f32, j as f32);
            pieces.push(Piece {
                at: [0, 1, 2].map(|n: usize| at[n] + steps[0][n] * i + steps[1][n] * j),
                sides: steps,
                triangle: false,
                ground: is_ground,
            });
        }
    }
}

/// Walls, and a roof along the longer side.
fn house(pieces: &mut Vec<Piece>, [x, y, width, depth, walls, roof]: [f32; 6]) {
    let low = ground(x + width * 0.5, y + depth * 0.5) - 1.0;
    let walls = walls + 1.0;
    let (w, d, up) = ([width, 0.0, 0.0], [0.0, depth, 0.0], [0.0, 0.0, walls]);
    cut(pieces, [x, y, low], [w, up], false);
    cut(pieces, [x + width, y, low], [d, up], false);
    cut(pieces, [x, y + depth, low], [up, w], false);
    cut(pieces, [x, y, low], [up, d], false);
    let eaves = low + walls;
    let corner = [x, y, eaves];
    if width >= depth {
        let half = depth * 0.5;
        cut(pieces, corner, [w, [0.0, half, roof]], false);
        let back = [x, y + depth, eaves];
        cut(pieces, back, [[0.0, -half, roof], w], false);
        for (x, flip) in [(x, true), (x + width, false)] {
            gable(pieces, [x, y, eaves], [0.0, depth, 0.0], roof, flip);
        }
    } else {
        let half = width * 0.5;
        cut(pieces, corner, [[half, 0.0, roof], d], false);
        let back = [x + width, y, eaves];
        cut(pieces, back, [d, [-half, 0.0, roof]], false);
        for (y, flip) in [(y, false), (y + depth, true)] {
            gable(pieces, [x, y, eaves], [width, 0.0, 0.0], roof, flip);
        }
    }
}

/// The triangle of a wall under a roof.
fn gable(pieces: &mut Vec<Piece>, at: [f32; 3], along: [f32; 3], roof: f32, flip: bool) {
    let top = [along[0] * 0.5, along[1] * 0.5, roof];
    pieces.push(Piece {
        at,
        sides: if flip { [top, along] } else { [along, top] },
        triangle: true,
        ground: false,
    });
}

fn spire(pieces: &mut Vec<Piece>, [x, y, width, depth, walls, roof]: [f32; 6]) {
    let low = ground(x + width * 0.5, y + depth * 0.5) + walls;
    let corners = [
        [x, y],
        [x + width, y],
        [x + width, y + depth],
        [x, y + depth],
    ];
    for n in 0..4 {
        let (from, to) = (corners[n], corners[(n + 1) % 4]);
        let middle = [x + width * 0.5, y + depth * 0.5];
        pieces.push(Piece {
            at: [from[0], from[1], low],
            sides: [
                [to[0] - from[0], to[1] - from[1], 0.0],
                [middle[0] - from[0], middle[1] - from[1], roof],
            ],
            triangle: true,
            ground: false,
        });
    }
}

/// Leaves around a middle, and a trunk.
fn tree(pieces: &mut Vec<Piece>, dice: &mut Dice, x: f32, y: f32) {
    let (low, radius) = (ground(x, y), 2.2 + dice.roll() * 1.4);
    cut(
        pieces,
        [x, y, low],
        [[0.3, 0.0, 0.0], [0.0, 0.0, 3.0]],
        false,
    );
    for _ in 0..220 {
        let (z, turn) = (dice.roll() * 2.0 - 1.0, dice.roll() * std::f32::consts::TAU);
        let (flat, far) = ((1.0 - z * z).sqrt(), radius * (0.6 + 0.4 * dice.roll()));
        let out = [flat * turn.cos(), flat * turn.sin(), z];
        let [a, b, c] = [dice.roll(), dice.roll(), dice.roll()].map(|v| v - 0.5);
        pieces.push(Piece {
            at: [
                x + out[0] * far,
                y + out[1] * far,
                low + 3.0 + radius + out[2] * far,
            ],
            sides: [[a, b, c], [-b, c, a]],
            triangle: false,
            ground: false,
        });
    }
}

fn square() -> Vec<Piece> {
    let (mut pieces, mut dice) = (Vec::new(), Dice(7));
    let all = [[SIDE, 0.0, 0.0], [0.0, SIDE, 0.0]];
    cut(&mut pieces, [0.0; 3], all, true);
    let built = |piece: &Piece| {
        let (x, y) = (piece.at[0] + 1.0, piece.at[1] + 1.0);
        let in_it = |[left, top, width, depth, ..]: &[f32; 6]| {
            (*left..left + width).contains(&x) && (*top..top + depth).contains(&y)
        };
        HOUSES.iter().chain([&TOWER]).any(in_it)
    };
    pieces.retain(|piece| !built(piece));
    for of in HOUSES {
        house(&mut pieces, of);
    }
    house(
        &mut pieces,
        [TOWER[0], TOWER[1], TOWER[2], TOWER[3], TOWER[4], 0.0],
    );
    spire(&mut pieces, TOWER);
    for n in 0..7 {
        tree(&mut pieces, &mut dice, 44.0 + n as f32 * 9.0, 46.0);
        tree(&mut pieces, &mut dice, 44.0 + n as f32 * 9.0, 100.0);
    }
    pieces
}

/// The tiles of a scan of this many points, one after the other.
pub fn scan(points: usize) -> impl Iterator<Item = Tile> {
    let pieces = square();
    let per_area = points as f32 / pieces.iter().map(Piece::area).sum::<f32>();
    let size = SIDE / TILES as f32;
    let mut tiles: Vec<Vec<Piece>> = Vec::new();
    tiles.resize_with(TILES * TILES, Vec::new);
    for piece in pieces {
        let of = |v: f32| ((v / size) as usize).min(TILES - 1);
        tiles[of(piece.at[1]) * TILES + of(piece.at[0])].push(piece);
    }
    tiles.into_iter().enumerate().map(move |(n, pieces)| {
        let (x, y) = ((n % TILES) as f32 * size, (n / TILES) as f32 * size);
        let (mut dice, mut dots, mut due) = (Dice(n as u64), Vec::new(), 0.0);
        for piece in pieces {
            due += piece.area() * per_area;
            let light = piece.light();
            while due >= 1.0 {
                due -= 1.0;
                let (mut u, mut v) = (dice.roll(), dice.roll());
                if piece.triangle && u + v > 1.0 {
                    (u, v) = (1.0 - u, 1.0 - v);
                }
                let [a, b] = piece.sides;
                // What a scanner has of noise: a centimeter.
                let mut at = [0, 1, 2]
                    .map(|n: usize| piece.at[n] + a[n] * u + b[n] * v + (dice.roll() - 0.5) * 0.02);
                if piece.ground {
                    at[2] += ground(at[0], at[1]);
                }
                dots.push(Dot {
                    at: [at[0] - x, at[1] - y, at[2]],
                    light: light * (0.85 + 0.15 * dice.roll()),
                });
            }
        }
        let origin = [SITE[0] + f64::from(x), SITE[1] + f64::from(y), SITE[2]];
        Tile::new(origin, dots)
    })
}
