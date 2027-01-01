// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

//! What is under a point of the view.
//!
//! These go through everything they are given: some hundred thousand triangles
//! at a click, far fewer at each move of the pointer. Give a larger model an
//! index of its own, and these what the index finds.

use crate::math::{V3, add, cross, dot, scale, sub};

/// A half line, from a camera through a point of its picture: see
/// [`Orbit::ray`](crate::Orbit::ray).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ray {
    /// Where it begins.
    pub from: [f64; 3],
    /// Of length 1.
    pub direction: [f64; 3],
}

impl Ray {
    /// The point at `distance` along it.
    pub fn at(&self, distance: f64) -> [f64; 3] {
        add(self.from, scale(self.direction, distance))
    }

    /// The same ray, with positions counted from `origin`: for what has an
    /// origin of its own, as a [`MeshList`](crate::MeshList) can.
    pub fn from_origin(self, origin: impl Into<[f64; 3]>) -> Self {
        Self {
            from: sub(self.from, origin.into()),
            ..self
        }
    }
}

/// What a ray meets.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hit {
    /// Which of what was given.
    pub index: usize,
    /// From where the ray begins.
    pub distance: f64,
    /// Where it meets it.
    pub point: [f64; 3],
}

/// The first triangle `ray` meets, among those it meets on the side they are
/// seen from: where their corners turn counter-clockwise.
pub fn nearest_triangle<P: Into<[f32; 3]>>(
    ray: &Ray,
    triangles: impl IntoIterator<Item = [P; 3]>,
) -> Option<Hit> {
    let mut nearest: Option<(usize, f64)> = None;
    for (index, corners) in triangles.into_iter().enumerate() {
        let corners = corners.map(|corner| corner.into().map(f64::from));
        if let Some(distance) = meet(ray, corners)
            && nearest.is_none_or(|(_, before)| distance < before)
        {
            nearest = Some((index, distance));
        }
    }
    nearest.map(|(index, distance)| Hit {
        index,
        distance,
        point: ray.at(distance),
    })
}

/// Möller and Trumbore's test.
fn meet(ray: &Ray, [a, b, c]: [V3; 3]) -> Option<f64> {
    let (ab, ac) = (sub(b, a), sub(c, a));
    let p = cross(ray.direction, ac);
    let det = dot(ab, p);
    // Parallel, or seen from behind.
    if det <= f64::EPSILON * dot(ab, ab).max(dot(ac, ac)) {
        return None;
    }
    let s = sub(ray.from, a);
    let q = cross(s, ab);
    let (u, v, at) = (
        dot(s, p) / det,
        dot(ray.direction, q) / det,
        dot(ac, q) / det,
    );
    (u >= 0.0 && v >= 0.0 && u + v <= 1.0 && at > 0.0).then_some(at)
}
