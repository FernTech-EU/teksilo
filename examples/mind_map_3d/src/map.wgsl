// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

struct Globals {
    view_projection: mat4x4f,
    // Linear colors.
    background: vec4f,
    link: vec4f,
    accent: vec4f,
    on_accent: vec4f,
    plate: vec4f,
    ink: vec4f,
    // The picture, in device pixels.
    size: vec2f,
    // Device pixels in a unit of the map, one unit ahead of the eye.
    per_unit: f32,
    // Device pixels in a logical point.
    dp: f32,
    // The largest text of a name, and the smallest that is drawn.
    reading: f32,
    smallest: f32,
    // Where the map starts to fade in the distance, and how fast.
    fade_from: f32,
    fade: f32,
    // Indexes of nodes. One that is past the last is none.
    selected: u32,
    hovered: u32,
    // The one the keyboard is on.
    current: u32,
}

@group(0) @binding(0) var<uniform> g: Globals;
@group(1) @binding(0) var sheet: texture_2d<f32>;
@group(1) @binding(1) var smooth_: sampler;

// What `document.rs` and `names.rs` say too.
const TEXT_PER_RADIUS = 1.5;
const GAP = 4.0;
const LINE = 1.4;
const DOT = 1.2;
const TEXT = 26.0;
const COLUMNS = 4u;
const SHEET = vec2f(1024.0, 2304.0);
const CELL = vec2f(256.0, 36.0);

const NEAR = 1.0;
const TAU = 6.2831853;
/// Out of the picture.
const NOWHERE = vec4f(0.0, 0.0, -1.0, 1.0);

struct Node {
    @location(0) at: vec3f,
    @location(1) radius: f32,
    @location(2) color: vec3f,
    // One past it: 0 is a name that is not on the sheet.
    @location(3) cell: u32,
    // Of the name, on the sheet.
    @location(4) width: f32,
}

// What is far is nearer to the color of the background.
fn faded(color: vec3f, depth: f32) -> vec3f {
    return mix(color, g.background.rgb, clamp((depth - g.fade_from) * g.fade, 0.0, 0.7));
}

// ── Nodes, each a disc that faces the eye and is lit as a ball ──

struct Ball {
    @builtin(position) clip: vec4f,
    // From its center, 1 at its edge.
    @location(0) from_center: vec2f,
    @location(1) @interpolate(flat) color: vec3f,
    @location(2) @interpolate(flat) depth: f32,
    @location(3) @interpolate(flat) index: u32,
    // On the screen.
    @location(4) @interpolate(flat) radius: f32,
}

// How thick the rings around a node are, in device pixels.
fn rings(index: u32) -> f32 {
    return g.dp * 3.0 * (f32(index == g.selected) + f32(index == g.current));
}

@vertex
fn node_vertex(
    @builtin(vertex_index) vertex: u32,
    @builtin(instance_index) index: u32,
    node: Node,
) -> Ball {
    var clip = g.view_projection * vec4f(node.at, 1.0);
    let depth = clip.w;
    if (depth < NEAR) {
        return Ball(NOWHERE, vec2f(0.0), node.color, depth, index, 0.0);
    }
    // One that is very far stays a dot.
    let radius = max(node.radius * g.per_unit / depth, DOT * g.dp);
    // A strip over a polygon of 32 sides: 0, 1, -1, 2, -2...
    let side = f32((vertex + 1u) / 2u) * select(-1.0, 1.0, (vertex & 1u) == 1u);
    let angle = side * TAU / 32.0;
    let from_center = vec2f(cos(angle), sin(angle)) * (1.0 + rings(index) / radius);
    clip += vec4f(from_center * radius * 2.0 / g.size * depth, 0.0, 0.0);
    return Ball(clip, from_center, node.color, depth, index, radius);
}

@fragment
fn node_fragment(in: Ball) -> @location(0) vec4f {
    let out = length(in.from_center);
    let normal = vec3f(in.from_center, sqrt(max(1.0 - out * out, 0.0)));
    let light = 0.45 + 0.6 * max(dot(normal, vec3f(-0.41, 0.51, 0.76)), 0.0);
    var color = faded(in.color * light, in.depth);
    if (in.index == g.hovered) {
        color = mix(color, g.ink.rgb, 0.3);
    }
    // The ring of the keyboard is around the one of the selection.
    let beyond = (out - 1.0) * in.radius;
    let edge = fwidth(out);
    if (rings(in.index) > 0.0) {
        let keyboard = in.index == g.current && beyond > rings(in.index) - 3.0 * g.dp;
        let ring = select(g.accent.rgb, g.ink.rgb, keyboard);
        color = mix(color, ring, smoothstep(1.0 - edge, 1.0 + edge, out));
    }
    return vec4f(color, 1.0);
}

// ── Names, each on a plate under its node, as far as it ──

struct Plate {
    @builtin(position) clip: vec4f,
    // On the sheet, in its points.
    @location(0) at: vec2f,
    @location(1) @interpolate(flat) cell: vec2f,
    @location(2) @interpolate(flat) depth: f32,
    @location(3) @interpolate(flat) selected: u32,
}

@vertex
fn name_vertex(
    @builtin(vertex_index) vertex: u32,
    @builtin(instance_index) index: u32,
    node: Node,
) -> Plate {
    var clip = g.view_projection * vec4f(node.at, 1.0);
    let depth = clip.w;
    let radius = node.radius * g.per_unit / max(depth, NEAR);
    let text = min(radius * TEXT_PER_RADIUS, g.reading);
    if (depth < NEAR || node.cell == 0u || text < g.smallest) {
        return Plate(NOWHERE, vec2f(0.0), vec2f(0.0), depth, 0u);
    }
    let half_ = vec2f(node.width / TEXT * text * 0.5 + GAP * g.dp, text * LINE * 0.5);
    let corner = vec2f(f32(vertex & 1u), f32(vertex >> 1u)) * 2.0 - 1.0;
    // Down, as the picture goes.
    let from_node = vec2f(0.0, radius + GAP * g.dp + half_.y) + corner * half_;
    clip += vec4f(from_node * vec2f(2.0, -2.0) / g.size * depth, 0.0, 0.0);
    // Before the links that come to its node. Depth is reversed: nearer is greater.
    clip.z *= depth / max(depth - 2.0 * node.radius, NEAR);
    let cell = node.cell - 1u;
    let from_ = vec2f(f32(cell % COLUMNS), f32(cell / COLUMNS)) * CELL;
    let at = from_ + CELL * 0.5 + corner * half_ * TEXT / text;
    return Plate(clip, at, from_, depth, u32(index == g.selected));
}

@fragment
fn name_fragment(in: Plate) -> @location(0) vec4f {
    // Not what is in the next cell: half a texel of the third level, the last one
    // that a name of the smallest size is read from.
    let at = clamp(in.at, in.cell + 2.0, in.cell + CELL - 2.0);
    let ink = textureSample(sheet, smooth_, at / SHEET).a;
    let selected = in.selected == 1u;
    let plate = select(g.plate.rgb, g.accent.rgb, selected);
    let text = select(g.ink.rgb, g.on_accent.rgb, selected);
    // As the eye sees them: in linear light, thin dark text is gray.
    let color = mix(sqrt(plate), sqrt(text), ink);
    return vec4f(color * color, 1.0);
}

// ── Links, each a quad of constant width on the screen ──

struct Link {
    @builtin(position) clip: vec4f,
    @location(0) depth: f32,
}

@vertex
fn link_vertex(
    @builtin(vertex_index) index: u32,
    @location(0) from_: vec3f,
    @location(1) to_: vec3f,
) -> Link {
    var a = g.view_projection * vec4f(from_, 1.0);
    var b = g.view_projection * vec4f(to_, 1.0);
    // Cut at the near plane what would otherwise divide by a negative w.
    if (a.w < NEAR && b.w < NEAR) {
        return Link(NOWHERE, 0.0);
    }
    if (a.w < NEAR) { a = mix(a, b, (NEAR - a.w) / (b.w - a.w)); }
    if (b.w < NEAR) { b = mix(b, a, (NEAR - b.w) / (a.w - b.w)); }

    let along = normalize((b.xy / b.w - a.xy / a.w) * g.size + vec2f(1e-6, 0.0));
    let side = f32(index & 1u) * 2.0 - 1.0;
    var clip = select(a, b, index >= 2u);
    let across = vec2f(-along.y, along.x) * side * 1.3 * g.dp;
    clip += vec4f(across / g.size * clip.w, 0.0, 0.0);
    return Link(clip, clip.w);
}

@fragment
fn link_fragment(in: Link) -> @location(0) vec4f {
    return vec4f(faded(g.link.rgb, in.depth), 1.0);
}
