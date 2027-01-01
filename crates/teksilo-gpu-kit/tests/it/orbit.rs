// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

//! The camera, held against glam's.

use glam::camera::rh::{proj::directx, view::look_at_mat4};
use glam::{DVec3, Mat4, Vec3};
use teksilo_canvas::{Point, Size, Vec2};
use teksilo_gpu_kit::Orbit;
use teksilo_gpu_kit::pick::{Ray, nearest_triangle};

const SIZE: Size = Size {
    width: 900.0,
    height: 600.0,
};

fn camera() -> Orbit {
    Orbit::new([10.0, -5.0, 20.0], 500.0).range(40.0..=4000.0)
}

fn apart(a: Point, b: Point) -> f32 {
    (a.x - b.x).hypot(a.y - b.y)
}

#[test]
fn a_point_is_where_glam_has_it() {
    let mut camera = camera();
    for (yaw, pitch) in [(-0.9, 0.6), (2.0, -0.3), (5.0, 1.5)] {
        (camera.yaw, camera.pitch) = (yaw, pitch);
        let eye = DVec3::from(camera.eye()).as_vec3();
        let target = DVec3::from(camera.target).as_vec3();
        let clip: Mat4 = directx::perspective_infinite_reverse(0.6, 1.5, 1.0)
            * look_at_mat4(eye, target, Vec3::Z);
        for point in [Vec3::new(40.0, -20.0, 12.0), Vec3::new(-70.0, 55.0, 0.0)] {
            let ndc = clip.project_point3(point);
            let wanted = Point::new((ndc.x + 1.0) * 450.0, (1.0 - ndc.y) * 300.0);
            let at = camera.project(point.as_dvec3(), SIZE).unwrap();
            assert!(apart(at, wanted) < 0.1, "{at:?} for {wanted:?}");
        }
    }
}

#[test]
fn a_ray_goes_through_the_point_it_was_cast_at() {
    let camera = camera();
    for point in [[40.0, -20.0, 12.0], [-70.0, 55.0, 0.0]] {
        let ray = camera.ray(camera.project(point, SIZE).unwrap(), SIZE);
        let towards = DVec3::from(point) - DVec3::from(ray.from);
        let miss = towards.cross(ray.direction.into()).length();
        assert!(miss < 0.001, "{miss} off");
    }
}

#[test]
fn panning_moves_the_picture_with_the_pointer() {
    let mut camera = camera();
    let point = camera.target;
    let before = camera.project(point, SIZE).unwrap();
    camera.pan(Vec2::new(30.0, -12.0), SIZE);
    let after = camera.project(point, SIZE).unwrap();
    assert!(apart(after, Point::new(before.x + 30.0, before.y - 12.0)) < 0.1);
}

#[test]
fn zooming_keeps_what_is_under_the_pointer_and_stops_before_it() {
    let mut camera = camera();
    let at = Point::new(700.0, 150.0);
    let point = camera.facing_target(at, SIZE);
    for _ in 0..40 {
        camera.zoom(1.6, point);
        assert!(apart(camera.project(point, SIZE).unwrap(), at) < 0.1);
        let eye = DVec3::from(camera.eye());
        assert!(eye.distance(point.into()) > 9.9);
    }
    assert_eq!(camera.distance, 40.0, "no nearer than its range");
    for _ in 0..40 {
        camera.zoom(0.6, point);
    }
    assert_eq!(camera.distance, 4000.0, "nor farther");
}

#[test]
fn looking_straight_down_still_has_an_up() {
    let mut camera = camera();
    camera.orbit(Vec2::new(0.0, 10_000.0));
    assert_eq!(camera.pitch, std::f64::consts::FRAC_PI_2);
    let middle = camera.project(camera.target, SIZE).unwrap();
    assert!(apart(middle, Point::new(450.0, 300.0)) < 0.01);
}

#[test]
fn fitting_shows_the_whole_sphere_and_little_more() {
    for size in [SIZE, Size::new(300.0, 900.0)] {
        let camera = camera().fit([50.0, 60.0, 70.0], 80.0, size);
        let per_unit = camera.points_per_unit(camera.target, size).unwrap();
        let (across, room) = (per_unit * 160.0, size.width.min(size.height));
        assert!(across < f64::from(room) && across > f64::from(room) * 0.9);
    }
}

#[test]
fn what_is_behind_the_camera_is_nowhere() {
    let camera = camera();
    let behind = DVec3::from(camera.eye()) * 2.0 - DVec3::from(camera.target);
    assert_eq!(camera.project(behind, SIZE), None);
    assert_eq!(camera.points_per_unit(behind, SIZE), None);
    assert_eq!(camera.on_screen([behind], SIZE), None);
    // Two corners of the view, one of them from far outside.
    let corners = [
        camera.facing_target(Point::new(-5000.0, 100.0), SIZE),
        camera.facing_target(Point::new(200.0, 250.0), SIZE),
        behind.into(),
    ];
    let shown = camera.on_screen(corners, SIZE).unwrap();
    assert!((shown.x, shown.width) == (0.0, 200.0) || (shown.width - 200.0).abs() < 0.1);
    assert!((shown.height - 150.0).abs() < 0.1);
}

#[test]
fn between_two_views_it_turns_the_short_way() {
    let (mut from, mut to) = (camera(), camera());
    (from.yaw, to.yaw) = (3.0, -3.0);
    let half = from.lerp(&to, 0.5);
    assert!((half.yaw.rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI).abs() < 1e-9);
    assert_eq!(from.lerp(&to, 0.0), from);
}

/// The `f64` of the world, with an eye close to what it looks at.
#[test]
fn a_point_of_a_map_does_not_tremble() {
    let far = [6_378_137.25, 4_500_000.5, 120.0];
    let (here, there) = (Orbit::new([0.0; 3], 10.0), Orbit::new(far, 10.0));
    let near = here.project([0.001, 0.002, 0.0], SIZE).unwrap();
    let on_map = there.project([far[0] + 0.001, far[1] + 0.002, far[2]], SIZE);
    assert!(apart(near, on_map.unwrap()) < 0.001);
}

#[test]
fn the_nearest_triangle_is_found_from_its_front_only() {
    let floor = |z: f32| [[-1.0, -1.0, z], [1.0, -1.0, z], [0.0, 1.0, z]];
    let turned = |[a, b, c]: [[f32; 3]; 3]| [c, b, a];
    let down = Ray {
        from: [1000.0, 0.0, 10.0],
        direction: [0.0, 0.0, -1.0],
    };
    let down = down.from_origin([1000.0, 0.0, 0.0]);
    let hit = nearest_triangle(&down, [floor(1.0), floor(3.0), turned(floor(5.0))]).unwrap();
    assert_eq!((hit.index, hit.distance), (1, 7.0));
    assert_eq!(hit.point, [0.0, 0.0, 3.0]);
    assert_eq!(nearest_triangle(&down, [floor(11.0)]), None, "behind");
    // Tiny ones too, as glam's vectors.
    let tiny = floor(0.0).map(|p| Vec3::from(p) * 1e-4);
    assert!(nearest_triangle(&down, [tiny]).is_some());
}
