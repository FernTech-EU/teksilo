// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

// What every unit of the probe shares: group 0 is the view.
struct View {
    clip_from_world: mat4x4f,
    // Towards the light, in the world.
    to_light: vec4f,
    // The picture, in device pixels.
    size: vec2f,
    // Device pixels per logical point.
    scale: f32,
    _pad: f32,
}

@group(0) @binding(0) var<uniform> view: View;

// ── Meshes ──

struct Face {
    @builtin(position) clip: vec4f,
    @location(0) normal: vec3f,
    @location(1) color: vec4f,
}

@vertex
fn mesh_vertex(
    @location(0) position: vec3f,
    @location(1) normal: vec3f,
    @location(2) color: vec4f,
) -> Face {
    return Face(view.clip_from_world * vec4f(position, 1.0), normal, color);
}

@fragment
fn mesh_fragment(in: Face) -> @location(0) vec4f {
    let light = 0.45 + 0.55 * (0.5 + 0.5 * dot(normalize(in.normal), view.to_light.xyz));
    return vec4f(in.color.rgb * light * light, in.color.a);
}

// ── Lines, each a quad of a width given in logical points ──

struct Line {
    @builtin(position) clip: vec4f,
    @location(0) color: vec4f,
}

@vertex
fn line_vertex(
    @builtin(vertex_index) index: u32,
    // xyz and the width.
    @location(0) from_: vec4f,
    // xyz and how far in front of what it bounds, 0 for not at all.
    @location(1) to_: vec4f,
    @location(2) color: vec4f,
) -> Line {
    var a = view.clip_from_world * vec4f(from_.xyz, 1.0);
    var b = view.clip_from_world * vec4f(to_.xyz, 1.0);
    // Cut at the near plane what would otherwise divide by a negative w.
    let near = 1e-3;
    if (a.w < near && b.w < near) {
        return Line(vec4f(0.0, 0.0, -1.0, 1.0), color);
    }
    if (a.w < near) { a = mix(a, b, (near - a.w) / (b.w - a.w)); }
    if (b.w < near) { b = mix(b, a, (near - b.w) / (a.w - b.w)); }

    let along = normalize((b.xy / b.w - a.xy / a.w) * view.size + vec2f(1e-6, 0.0));
    let side = f32(index & 1u) * 2.0 - 1.0;
    var clip = select(a, b, index >= 2u);
    let half = 0.5 * from_.w * view.scale;
    clip += vec4f(vec2f(-along.y, along.x) * side * half * 2.0 / view.size * clip.w, 0.0, 0.0);
    // Depth is reversed: nearer is greater.
    clip.z *= 1.0 + to_.w;
    return Line(clip, color);
}

@fragment
fn line_fragment(in: Line) -> @location(0) vec4f {
    return in.color;
}
