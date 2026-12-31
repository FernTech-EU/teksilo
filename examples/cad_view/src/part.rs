// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! The part: a flange, its dimensions, and the mesh made from them.

use std::f32::consts::TAU;

use glam::{Vec2, Vec3};

/// From a hole's centre to the two edges it is nearest.
const INSET: f32 = 14.0;

/// What a face belongs to, and what can be selected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Feature {
    Plate,
    Boss,
    Bore,
    Holes,
}

impl Feature {
    pub const ALL: [Feature; 4] = [Self::Plate, Self::Boss, Self::Bore, Self::Holes];

    pub fn name(self) -> &'static str {
        match self {
            Self::Plate => "Plate",
            Self::Boss => "Boss",
            Self::Bore => "Bore",
            Self::Holes => "Holes",
        }
    }
}

/// A dimension the user edits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dimension {
    Length,
    Width,
    Thickness,
    BossDiameter,
    BossHeight,
    BoreDiameter,
    HoleDiameter,
}

impl Dimension {
    pub const ALL: [Dimension; 7] = [
        Self::Length,
        Self::Width,
        Self::Thickness,
        Self::BossDiameter,
        Self::BossHeight,
        Self::BoreDiameter,
        Self::HoleDiameter,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Length => "Length",
            Self::Width => "Width",
            Self::Thickness => "Thickness",
            Self::BossDiameter => "Boss diameter",
            Self::BossHeight => "Boss height",
            Self::BoreDiameter => "Bore diameter",
            Self::HoleDiameter => "Hole diameter",
        }
    }

    pub fn feature(self) -> Feature {
        match self {
            Self::Length | Self::Width | Self::Thickness => Feature::Plate,
            Self::BossDiameter | Self::BossHeight => Feature::Boss,
            Self::BoreDiameter => Feature::Bore,
            Self::HoleDiameter => Feature::Holes,
        }
    }

    /// Millimetres. Any combination of these is a valid part.
    pub fn range(self) -> (f64, f64) {
        match self {
            Self::Length => (100.0, 240.0),
            Self::Width => (100.0, 180.0),
            Self::Thickness => (4.0, 30.0),
            Self::BossDiameter => (34.0, 60.0),
            Self::BossHeight => (4.0, 80.0),
            Self::BoreDiameter => (6.0, 28.0),
            Self::HoleDiameter => (4.0, 20.0),
        }
    }

    pub fn initial(self) -> f64 {
        match self {
            Self::Length => 160.0,
            Self::Width => 120.0,
            Self::Thickness => 14.0,
            Self::BossDiameter => 54.0,
            Self::BossHeight => 30.0,
            Self::BoreDiameter => 26.0,
            Self::HoleDiameter => 12.0,
        }
    }
}

/// The dimensions, in millimetres. The plate lies on z = 0, centred.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Part(pub [f32; 7]);

impl Part {
    pub fn get(&self, dimension: Dimension) -> f32 {
        self.0[dimension as usize]
    }

    /// The sphere the part fits in: its centre and its radius.
    pub fn bounds(&self) -> (Vec3, f32) {
        let top = self.get(Dimension::Thickness) + self.get(Dimension::BossHeight);
        let half = Vec3::new(self.get(Dimension::Length), self.get(Dimension::Width), top) * 0.5;
        (Vec3::Z * half.z, half.length())
    }

    fn hole_centres(&self) -> [Vec2; 4] {
        let c = Vec2::new(self.get(Dimension::Length), self.get(Dimension::Width)) * 0.5 - INSET;
        [c, Vec2::new(-c.x, c.y), -c, Vec2::new(c.x, -c.y)]
    }

    /// The two points `dimension` is measured between, and the way its line
    /// is moved off the part.
    fn measured(&self, dimension: Dimension) -> (Vec3, Vec3, Vec3) {
        let (l, w) = (
            self.get(Dimension::Length) * 0.5,
            self.get(Dimension::Width) * 0.5,
        );
        let t = self.get(Dimension::Thickness);
        let top = t + self.get(Dimension::BossHeight);
        let r = self.get(dimension) * 0.5;
        match dimension {
            Dimension::Length => (
                Vec3::new(-l, -w, 0.0),
                Vec3::new(l, -w, 0.0),
                -Vec3::Y * 22.0,
            ),
            Dimension::Width => (Vec3::new(l, -w, 0.0), Vec3::new(l, w, 0.0), Vec3::X * 22.0),
            Dimension::Thickness => (
                Vec3::new(-l, -w, 0.0),
                Vec3::new(-l, -w, t),
                Vec3::new(-14.0, -14.0, 0.0),
            ),
            Dimension::BossDiameter => (
                Vec3::new(-r, 0.0, top),
                Vec3::new(r, 0.0, top),
                Vec3::Z * 22.0,
            ),
            Dimension::BossHeight => {
                let r = self.get(Dimension::BossDiameter) * 0.5;
                (Vec3::new(r, 0.0, t), Vec3::new(r, 0.0, top), Vec3::X * 18.0)
            }
            Dimension::BoreDiameter => (
                Vec3::new(0.0, -r, top),
                Vec3::new(0.0, r, top),
                Vec3::Z * 16.0,
            ),
            Dimension::HoleDiameter => {
                let c = self.hole_centres()[3].extend(t);
                (c - Vec3::X * r, c + Vec3::X * r, Vec3::Z * 20.0)
            }
        }
    }

    /// Where the field of `dimension` stands: the middle of its line.
    pub fn anchor(&self, dimension: Dimension) -> Vec3 {
        let (a, b, off) = self.measured(dimension);
        (a + b) * 0.5 + off
    }

    /// The dimension line and its two extension lines.
    pub fn dimension_lines(&self, dimension: Dimension) -> [[Vec3; 2]; 3] {
        let (a, b, off) = self.measured(dimension);
        [
            [a + off, b + off],
            [a + off * 0.1, a + off * 1.1],
            [b + off * 0.1, b + off * 1.1],
        ]
    }
}

#[repr(C)]
#[derive(Debug, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vertex {
    pub position: Vec3,
    pub normal: Vec3,
    pub feature: u32,
}

/// Triangles facing outwards, and the sharp edges between the faces.
#[derive(Debug, Default)]
pub struct Mesh {
    pub vertices: Vec<Vertex>,
    pub edges: Vec<[Vec3; 2]>,
}

/// Points of a circle, counter-clockwise.
fn circle(centre: Vec2, diameter: f32) -> Vec<Vec2> {
    const SIDES: usize = 72;
    (0..SIDES)
        .map(|i| centre + diameter * 0.5 * Vec2::from_angle(TAU * i as f32 / SIDES as f32))
        .collect()
}

impl Mesh {
    pub fn new(part: &Part) -> Self {
        use Dimension as D;
        let mut mesh = Self::default();
        let half = Vec2::new(part.get(D::Length), part.get(D::Width)) * 0.5;
        let (thick, top) = (
            part.get(D::Thickness),
            part.get(D::Thickness) + part.get(D::BossHeight),
        );
        let outline = [
            half * -1.0,
            Vec2::new(half.x, -half.y),
            half,
            Vec2::new(-half.x, half.y),
        ];
        let holes = part
            .hole_centres()
            .map(|c| circle(c, part.get(D::HoleDiameter)));
        let boss = circle(Vec2::ZERO, part.get(D::BossDiameter));
        let bore = circle(Vec2::ZERO, part.get(D::BoreDiameter));

        let mut above: Vec<&[Vec2]> = holes.iter().map(Vec::as_slice).collect();
        let mut below = above.clone();
        above.push(&boss);
        below.push(&bore);
        mesh.face(Feature::Plate, &outline, &above, thick, true);
        mesh.face(Feature::Plate, &outline, &below, 0.0, false);
        mesh.face(Feature::Boss, &boss, &[&bore], top, true);

        for i in 0..4 {
            // A wall each, so that the corners stay sharp.
            let side = [outline[i], outline[(i + 1) % 4]];
            let normal = (side[1] - side[0]).perp() * -1.0;
            mesh.wall(Feature::Plate, side, [normal.normalize(); 2], 0.0, thick);
            mesh.edges
                .push([side[0].extend(0.0), side[0].extend(thick)]);
        }
        mesh.outline(&outline, &[0.0, thick]);
        for (hole, centre) in holes.iter().zip(part.hole_centres()) {
            mesh.tube(Feature::Holes, hole, centre, 0.0, thick, false);
        }
        mesh.tube(Feature::Boss, &boss, Vec2::ZERO, thick, top, true);
        mesh.tube(Feature::Bore, &bore, Vec2::ZERO, 0.0, top, false);
        mesh
    }

    fn outline(&mut self, loop_: &[Vec2], heights: &[f32]) {
        for &z in heights {
            for i in 0..loop_.len() {
                let next = loop_[(i + 1) % loop_.len()];
                self.edges.push([loop_[i].extend(z), next.extend(z)]);
            }
        }
    }

    /// A horizontal face with holes, facing up or down.
    fn face(&mut self, feature: Feature, outer: &[Vec2], holes: &[&[Vec2]], z: f32, up: bool) {
        let mut points = outer.to_vec();
        let mut starts = Vec::new();
        for hole in holes {
            starts.push(points.len() as u32);
            points.extend_from_slice(hole);
        }
        let mut triangles: Vec<u32> = Vec::new();
        earcut::Earcut::new().earcut(points.iter().map(|p| p.to_array()), &starts, &mut triangles);
        let triangles = triangles.as_chunks().0.iter();
        let mut triangles: Vec<[Vec2; 3]> = triangles
            .map(|t: &[u32; 3]| t.map(|i| points[i as usize]))
            .collect();
        // Earcut turns them all the same way. The sum says which: one sliver
        // alone may be too thin for its own sign to be right.
        let area: f32 = triangles
            .iter()
            .map(|&[a, b, c]| (b - a).perp_dot(c - a))
            .sum();
        let normal = if up { Vec3::Z } else { -Vec3::Z };
        for t in &mut triangles {
            if (area > 0.0) != up {
                t.swap(1, 2);
            }
            for p in t {
                self.vertices.push(Vertex {
                    position: p.extend(z),
                    normal,
                    feature: feature as u32,
                });
            }
        }
    }

    /// A vertical strip between two points, seen from the right of `a` to `b`.
    fn wall(&mut self, feature: Feature, [a, b]: [Vec2; 2], normals: [Vec2; 2], z0: f32, z1: f32) {
        let vertex = |p: Vec2, z: f32, n: Vec2| Vertex {
            position: p.extend(z),
            normal: n.extend(0.0),
            feature: feature as u32,
        };
        let [na, nb] = normals;
        self.vertices.extend([
            vertex(a, z0, na),
            vertex(b, z0, nb),
            vertex(b, z1, nb),
            vertex(a, z0, na),
            vertex(b, z1, nb),
            vertex(a, z1, na),
        ]);
    }

    /// The side of a cylinder, seen from outside or, for a hole, from inside.
    fn tube(
        &mut self,
        feature: Feature,
        loop_: &[Vec2],
        centre: Vec2,
        z0: f32,
        z1: f32,
        out: bool,
    ) {
        for i in 0..loop_.len() {
            let mut side = [loop_[i], loop_[(i + 1) % loop_.len()]];
            if !out {
                side.reverse();
            }
            let sign = if out { 1.0 } else { -1.0 };
            let normals = side.map(|p| (p - centre).normalize() * sign);
            self.wall(feature, side, normals, z0, z1);
        }
        self.outline(loop_, &[z0, z1]);
    }

    /// The feature the ray meets first, and where.
    pub fn pick(&self, from: Vec3, dir: Vec3) -> Option<(Feature, Vec3)> {
        let mut nearest = (f32::INFINITY, None);
        for t in self.vertices.as_chunks::<3>().0 {
            let [a, b, c] = [t[0].position, t[1].position, t[2].position];
            let (ab, ac) = (b - a, c - a);
            let p = dir.cross(ac);
            let det = ab.dot(p);
            if det <= 1e-6 {
                continue; // Parallel, or seen from behind.
            }
            let s = from - a;
            let q = s.cross(ab);
            let (u, v, at) = (s.dot(p) / det, dir.dot(q) / det, ac.dot(q) / det);
            if u >= 0.0 && v >= 0.0 && u + v <= 1.0 && at > 0.0 && at < nearest.0 {
                nearest = (at, Some(Feature::ALL[t[0].feature as usize]));
            }
        }
        let (at, feature) = nearest;
        feature.map(|feature| (feature, from + dir * at))
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;

    fn part(pick: impl Fn(Dimension) -> f64) -> Part {
        Part(Dimension::ALL.map(|d| pick(d) as f32))
    }

    /// Every edge of every triangle is run through once each way, so the
    /// surface has no crack and no face turned inside out.
    fn assert_closed(part: &Part) {
        let key = |p: Vec3| (p * 1024.0).round().as_ivec3().to_array();
        let mut runs: HashMap<_, i32> = HashMap::new();
        for t in Mesh::new(part).vertices.as_chunks::<3>().0 {
            for i in 0..3 {
                let (a, b) = (key(t[i].position), key(t[(i + 1) % 3].position));
                *runs.entry((a, b)).or_default() += 1;
                *runs.entry((b, a)).or_default() -= 1;
            }
        }
        assert!(runs.values().all(|&n| n == 0), "{part:?} has an open edge");
    }

    #[test]
    fn the_mesh_is_closed_at_every_extreme() {
        assert_closed(&part(Dimension::initial));
        for bits in 0..1 << Dimension::ALL.len() {
            assert_closed(&part(|d| {
                let (min, max) = d.range();
                if bits & 1 << d as usize == 0 {
                    min
                } else {
                    max
                }
            }));
        }
    }

    #[test]
    fn a_ray_from_above_finds_each_feature() {
        let part = part(Dimension::initial);
        let mesh = Mesh::new(&part);
        let from = |x: f32, y: f32| {
            let (feature, at) = mesh.pick(Vec3::new(x, y, 500.0), -Vec3::Z)?;
            assert_eq!((at.x, at.y), (x, y), "on the ray");
            Some(feature)
        };
        assert_eq!(from(60.0, 0.0), Some(Feature::Plate));
        assert_eq!(from(20.0, 0.0), Some(Feature::Boss));
        assert_eq!(from(0.0, 0.0), None, "through the bore");
        assert_eq!(from(200.0, 0.0), None);
        // The far wall of the bore, seen at a slant from the axis.
        let slant = mesh.pick(
            Vec3::new(0.0, 0.0, 100.0),
            Vec3::new(0.2, 0.0, -1.0).normalize(),
        );
        assert_eq!(slant.map(|(feature, _)| feature), Some(Feature::Bore));
    }
}
