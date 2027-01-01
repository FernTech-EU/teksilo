// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

struct KitStyle {
    // Linear, not premultiplied.
    color: vec4f,
    // Of the plate of a label. Without alpha, there is none.
    behind: vec4f,
    // Of a line, across a point, or the size of a text, in logical points or in
    // units of the model.
    width: f32,
    // What a depth is multiplied by, or 0 for what is in front of all the rest.
    lift: f32,
    in_model_units: u32,
    // Of the corners of a rectangle, in logical points.
    radius: f32,
}

struct KitView {
    // From a position less `origin`.
    clip_from_origin: mat4x4f,
    accent: vec4f,
    on_accent: vec4f,
    ink: vec4f,
    styles: array<KitStyle, 16>,
    to_light: vec3f,
    // The smallest w that is before the camera.
    near: f32,
    origin: vec3f,
    // Device pixels per logical point.
    scale: f32,
    // The picture, in device pixels.
    size: vec2f,
    // What the user asked text to be multiplied by.
    text_scale: f32,
    // And lines and points.
    wider: f32,
}

@group(0) @binding(0) var<uniform> view: KitView;

// Where a position of the world is in the picture. In single precision: of a
// world whose positions are large, give what is near the camera an origin.
fn kit_clip(position: vec3f) -> vec4f {
    return view.clip_from_origin * vec4f(position - view.origin, 1.0);
}

// Device pixels in a unit of the model up the picture, where w is `w`.
fn kit_pixels_per_unit(w: f32) -> f32 {
    let m = view.clip_from_origin;
    return length(vec3f(m[0].y, m[1].y, m[2].y)) * view.size.y * 0.5 / w;
}

// The color of a face that looks along `normal`.
fn kit_lit(color: vec3f, normal: vec3f) -> vec3f {
    let light = 0.45 + 0.55 * (0.5 + 0.5 * dot(normalize(normal), view.to_light));
    return color * light * light;
}
