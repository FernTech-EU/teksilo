// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

struct Globals {
    view_projection: mat4x4f,
    // Linear colors.
    face: vec4f,
    selected_face: vec4f,
    // Indexed by a line's kind.
    line: array<vec4f, 3>,
    to_light: vec4f,
    // The picture, in device pixels.
    size: vec2f,
    // Of a line, in device pixels.
    width: f32,
    selected: u32,
    // One past the last feature for none.
    hovered: u32,
    // The one the keyboard is on, the same way.
    current: u32,
}

@group(0) @binding(0) var<uniform> g: Globals;

// ── Faces ──

struct Face {
    @builtin(position) clip: vec4f,
    @location(0) normal: vec3f,
    @location(1) @interpolate(flat) feature: u32,
}

@vertex
fn face_vertex(
    @location(0) position: vec3f,
    @location(1) normal: vec3f,
    @location(2) feature: u32,
) -> Face {
    return Face(g.view_projection * vec4f(position, 1.0), normal, feature);
}

@fragment
fn face_fragment(in: Face) -> @location(0) vec4f {
    let normal = normalize(in.normal);
    let light = 0.45 + 0.55 * (0.5 + 0.5 * dot(normal, g.to_light.xyz));
    var color = select(g.face.rgb, g.selected_face.rgb, in.feature == g.selected);
    if (in.feature == g.hovered) {
        color = mix(color, g.selected_face.rgb, 0.35);
    }
    color *= light * light;
    // Stripes, which show on the color of the selection too.
    let across = (in.clip.x + in.clip.y) / g.width;
    if (in.feature == g.current && fract(across / 9.0) < 0.25) {
        color = g.line[0].rgb;
    }
    return vec4f(color, 1.0);
}

// ── Lines, each a quad of constant width on the screen ──

struct Line {
    @builtin(position) clip: vec4f,
    @location(0) @interpolate(flat) kind: u32,
}

@vertex
fn line_vertex(
    @builtin(vertex_index) index: u32,
    @location(0) from_: vec3f,
    @location(1) to_: vec3f,
    @location(2) kind: u32,
) -> Line {
    var a = g.view_projection * vec4f(from_, 1.0);
    var b = g.view_projection * vec4f(to_, 1.0);
    // Cut at the near plane what would otherwise divide by a negative w.
    let near = 1.0;
    if (a.w < near && b.w < near) {
        return Line(vec4f(0.0, 0.0, -1.0, 1.0), kind);
    }
    if (a.w < near) { a = mix(a, b, (near - a.w) / (b.w - a.w)); }
    if (b.w < near) { b = mix(b, a, (near - b.w) / (a.w - b.w)); }

    let along = normalize((b.xy / b.w - a.xy / a.w) * g.size + vec2f(1e-6, 0.0));
    let side = f32(index & 1u) * 2.0 - 1.0;
    var clip = select(a, b, index >= 2u);
    let width = select(g.width, g.width * 0.6, kind == 2u);
    clip += vec4f(vec2f(-along.y, along.x) * side * width / g.size * clip.w, 0.0, 0.0);
    // In front of the faces it bounds. Depth is reversed: nearer is greater.
    if (kind != 2u) { clip.z *= 1.002; }
    return Line(clip, kind);
}

@fragment
fn line_fragment(in: Line) -> @location(0) vec4f {
    return g.line[in.kind];
}
