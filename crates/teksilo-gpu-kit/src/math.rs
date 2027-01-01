// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

//! The little vector math the cameras and the picking need. Positions in the
//! world are `f64`; what goes to the GPU is `f32`, from an origin near it.

pub(crate) type V3 = [f64; 3];
/// Column-major, as a shader reads it.
pub(crate) type M4 = [[f64; 4]; 4];

pub(crate) fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

pub(crate) fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub(crate) fn scale(a: V3, by: f64) -> V3 {
    a.map(|v| v * by)
}

pub(crate) fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub(crate) fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

pub(crate) fn length(a: V3) -> f64 {
    dot(a, a).sqrt()
}

/// Zero stays zero.
pub(crate) fn normalize(a: V3) -> V3 {
    let length = length(a);
    if length > 0.0 {
        scale(a, 1.0 / length)
    } else {
        a
    }
}

pub(crate) fn lerp(a: V3, b: V3, t: f64) -> V3 {
    add(a, scale(sub(b, a), t))
}

pub(crate) fn mul(a: &M4, b: &M4) -> M4 {
    b.map(|column| std::array::from_fn(|row| (0..4).map(|k| a[k][row] * column[k]).sum()))
}

/// `m` applied to a point.
pub(crate) fn transform(m: &M4, p: V3) -> [f64; 4] {
    std::array::from_fn(|row| m[0][row] * p[0] + m[1][row] * p[1] + m[2][row] * p[2] + m[3][row])
}

/// A world that looks the same from everywhere but for its distance: the
/// rotation into the axes `right`, `up` and `back`, from the point `eye`.
pub(crate) fn looking(right: V3, up: V3, back: V3, eye: V3) -> M4 {
    [
        [right[0], up[0], back[0], 0.0],
        [right[1], up[1], back[1], 0.0],
        [right[2], up[2], back[2], 0.0],
        [-dot(right, eye), -dot(up, eye), -dot(back, eye), 1.0],
    ]
}

/// Direct3D's clip space, wgpu's: y up. The depth is reversed and has no end: 1
/// at `near`, 0 at infinity, which keeps its precision over the whole scene.
pub(crate) fn perspective(fov: f64, aspect: f64, near: f64) -> M4 {
    let focal = 1.0 / (fov * 0.5).tan();
    [
        [focal / aspect, 0.0, 0.0, 0.0],
        [0.0, focal, 0.0, 0.0],
        [0.0, 0.0, 0.0, -1.0],
        [0.0, 0.0, near, 0.0],
    ]
}

pub(crate) fn narrow(m: &M4) -> [[f32; 4]; 4] {
    m.map(|column| column.map(|v| v as f32))
}
