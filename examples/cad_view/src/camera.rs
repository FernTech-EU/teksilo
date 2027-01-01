// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! An orbit camera. The renderer, the picking and the anchored fields all go
//! through it, which is what keeps them agreeing.
//!
//! `cad-view` and `mind-map-3d` are built from this one file: copy it.

// wgpu's clip space is Direct3D's: y up, depth from 0 to 1.
use glam::camera::rh::{proj::directx, view::look_at_mat4};
use glam::{Mat4, Vec2, Vec3, Vec4Swizzles};

const FOV: f32 = 0.6;
const NEAR: f32 = 1.0;
/// How near a zoom brings the eye to what it goes towards.
const CLOSEST: f32 = 10.0;

/// In the units of the model, z up.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Camera {
    pub target: Vec3,
    /// Around z, from the x axis.
    pub yaw: f32,
    /// Above the horizon.
    pub pitch: f32,
    pub distance: f32,
}

impl Camera {
    pub fn isometric() -> Self {
        Self {
            target: Vec3::ZERO,
            yaw: -0.9,
            pitch: 0.6,
            distance: 500.0,
        }
    }

    pub fn eye(&self) -> Vec3 {
        let (sy, cy) = self.yaw.sin_cos();
        let (sp, cp) = self.pitch.sin_cos();
        self.target + self.distance * Vec3::new(cp * cy, cp * sy, sp)
    }

    /// Clip space with a reversed, infinite depth: 1 at the near plane, 0 at
    /// infinity, which keeps its precision over the whole scene.
    pub fn view_projection(&self, aspect: f32) -> Mat4 {
        directx::perspective_infinite_reverse(FOV, aspect, NEAR)
            * look_at_mat4(self.eye(), self.target, self.up())
    }

    /// Never parallel to the view, straight down included.
    fn up(&self) -> Vec3 {
        let (sy, cy) = self.yaw.sin_cos();
        let (sp, cp) = self.pitch.sin_cos();
        Vec3::new(-sp * cy, -sp * sy, cp)
    }

    /// Where `point` is in a view of `size` logical points, `None` behind the
    /// camera.
    pub fn project(&self, point: Vec3, size: Vec2) -> Option<Vec2> {
        let clip = self.view_projection(size.x / size.y) * point.extend(1.0);
        (clip.w > NEAR).then(|| {
            let ndc = clip.xy() / clip.w;
            Vec2::new(ndc.x + 1.0, 1.0 - ndc.y) * 0.5 * size
        })
    }

    /// How many logical points a unit of the model takes at `point`, in a view
    /// `height` of them high. `None` behind the camera.
    pub fn points_per_unit(&self, point: Vec3, height: f32) -> Option<f32> {
        let ahead = (self.target - self.eye()) / self.distance;
        let depth = (point - self.eye()).dot(ahead);
        (depth > NEAR).then(|| height / (2.0 * depth * (FOV * 0.5).tan()))
    }

    /// The ray through `at`: its origin and its direction.
    pub fn ray(&self, at: Vec2, size: Vec2) -> (Vec3, Vec3) {
        let ndc = Vec2::new(at.x / size.x, 1.0 - at.y / size.y) * 2.0 - 1.0;
        let on_near = self
            .view_projection(size.x / size.y)
            .inverse()
            .project_point3(ndc.extend(1.0));
        let eye = self.eye();
        (eye, (on_near - eye).normalize())
    }

    pub fn orbit(&mut self, dx: f32, dy: f32) {
        const LIMIT: f32 = std::f32::consts::FRAC_PI_2;
        self.yaw = (self.yaw - dx * 0.01) % std::f32::consts::TAU;
        self.pitch = (self.pitch + dy * 0.01).clamp(-LIMIT, LIMIT);
    }

    /// Move with the picture under a pointer that moved by `delta`, in a view
    /// `height` logical points high.
    pub fn pan(&mut self, delta: Vec2, height: f32) {
        let up = self.up();
        let right = (self.target - self.eye()).normalize().cross(up);
        // The target is always ahead.
        let scale = self.points_per_unit(self.target, height).unwrap_or(1.0);
        self.target += (up * delta.y - right * delta.x) / scale;
    }

    /// Come `factor` times nearer to `point`, which stays where it is in the
    /// picture. The eye goes straight at it and never past it.
    pub fn zoom(&mut self, factor: f32, point: Vec3) {
        let nearest = (point.distance(self.eye()) / CLOSEST).max(1.0);
        let distance = (self.distance / factor.min(nearest)).clamp(40.0, 4000.0);
        self.target = point + (self.target - point) * (distance / self.distance);
        self.distance = distance;
    }

    /// Where the ray through `at` meets the plane of the target that faces the
    /// camera.
    pub fn facing_target(&self, at: Vec2, size: Vec2) -> Vec3 {
        let (from, dir) = self.ray(at, size);
        let axis = (self.target - from) / self.distance;
        from + dir * (self.distance / dir.dot(axis))
    }

    /// The same view of a sphere, filling a view of `size`.
    pub fn fit(mut self, centre: Vec3, radius: f32, size: Vec2) -> Self {
        let narrow = (size.x / size.y).min(1.0);
        self.target = centre;
        self.distance = radius / (FOV * 0.5 * narrow).sin();
        self
    }

    /// Between `self` and `to`, turning the short way round.
    pub fn lerp(&self, to: &Self, t: f32) -> Self {
        use std::f32::consts::{PI, TAU};
        let turn = (to.yaw - self.yaw + PI).rem_euclid(TAU) - PI;
        Self {
            target: self.target.lerp(to.target, t),
            yaw: self.yaw + turn * t,
            pitch: self.pitch + (to.pitch - self.pitch) * t,
            distance: self.distance + (to.distance - self.distance) * t,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIZE: Vec2 = Vec2::new(900.0, 600.0);

    #[test]
    fn a_ray_goes_through_the_point_it_was_cast_at() {
        let camera = Camera::isometric();
        for point in [Vec3::new(40.0, -20.0, 12.0), Vec3::new(-70.0, 55.0, 0.0)] {
            let at = camera.project(point, SIZE).unwrap();
            let (from, dir) = camera.ray(at, SIZE);
            let miss = (point - from).cross(dir).length();
            assert!(miss < 0.05, "{miss} off");
        }
    }

    #[test]
    fn panning_moves_the_picture_with_the_pointer() {
        let mut camera = Camera::isometric();
        let before = camera.project(camera.target, SIZE).unwrap();
        let point = camera.target;
        camera.pan(Vec2::new(30.0, -12.0), SIZE.y);
        let after = camera.project(point, SIZE).unwrap();
        assert!((after - before - Vec2::new(30.0, -12.0)).length() < 0.1);
    }

    #[test]
    fn zooming_keeps_what_is_under_the_pointer() {
        let mut camera = Camera::isometric();
        let at = Vec2::new(700.0, 150.0);
        let point = camera.facing_target(at, SIZE);
        camera.zoom(1.6, point);
        assert!((camera.project(point, SIZE).unwrap() - at).length() < 0.1);
    }

    #[test]
    fn looking_straight_down_still_has_an_up() {
        let mut camera = Camera::isometric();
        camera.pitch = std::f32::consts::FRAC_PI_2;
        assert!(camera.view_projection(1.5).is_finite());
        let centre = camera.project(camera.target, SIZE).unwrap();
        assert!((centre - SIZE * 0.5).length() < 0.01);
    }
}
