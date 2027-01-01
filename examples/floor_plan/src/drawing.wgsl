// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

struct Globals {
    // Linear colors.
    ink: vec4f,
    ground: vec4f,
    accent: vec4f,
    // Around what the keyboard is on, in the plan. Empty for nothing.
    ring: vec4f,
    // From the plan to the picture, in device pixels.
    turn: vec2f,
    pan: vec2f,
    size: vec2f,
    // Device pixels in a logical point, and in a unit of the plan.
    scale: f32,
    zoom: f32,
}

@group(0) @binding(0) var<uniform> g: Globals;
@group(1) @binding(0) var sheet: texture_2d<f32>;
@group(1) @binding(1) var smooth_sheet: sampler;

fn to_pixels(p: vec2f) -> vec2f {
    return vec2f(p.x * g.turn.x - p.y * g.turn.y, p.x * g.turn.y + p.y * g.turn.x) + g.pan;
}

fn to_clip(pixels: vec2f) -> vec4f {
    return vec4f(pixels / g.size * vec2f(2.0, -2.0) + vec2f(-1.0, 1.0), 0.0, 1.0);
}

fn corner(index: u32) -> vec2f {
    return vec2f(f32(index & 1u), f32(index >> 1u));
}

// How much of a pixel a line covers, `away` from its middle, in units of the
// plan. It is a pixel wide at least.
fn line(away: f32, width: f32) -> f32 {
    let half = max(width * 0.5, 0.5 * g.scale / g.zoom);
    return clamp((half - abs(away)) * g.zoom + 0.5, 0.0, 1.0);
}

// ── The walls ──

const PARTITION = 1u;
const WINDOW = 2u;
const DOOR = 3u;
const FENCE = 4u;
const KIND = 7u;
const LIFTED = 8u;

struct Wall {
    @builtin(position) at: vec4f,
    // From its top left corner, in units of the plan.
    @location(0) p: vec2f,
    @location(1) @interpolate(flat) size: vec2f,
    @location(2) @interpolate(flat) kind: u32,
    @location(3) @interpolate(flat) id: u32,
    // How much of its width on the screen it really has.
    @location(4) @interpolate(flat) thin: f32,
}

@vertex
fn wall(
    @builtin(vertex_index) index: u32,
    @builtin(instance_index) id: u32,
    @location(0) rect: vec4f,
    @location(1) style: vec2u,
) -> Wall {
    let size = rect.zw;
    let kind = style.x & KIND;
    var high = size;
    if (kind == DOOR) {
        // Room for the leaf and the quarter of a circle it goes through.
        high = vec2f(max(size.x, size.y));
    }
    // From far away a wall is thinner than a pixel: it gets lighter instead.
    let width = max(size, vec2f(0.75 * g.scale / g.zoom));
    let more = (width - size) * 0.5;
    let p = mix(-more, high + more, corner(index));
    let thin = size.x / width.x * size.y / width.y;
    let at = select(to_clip(to_pixels(rect.xy + p)), vec4f(0.0), (style.x & LIFTED) != 0u);
    return Wall(at, p, size, kind, id, thin);
}

@fragment
fn wall_color(in: Wall) -> @location(0) vec4f {
    let across = in.size.y > in.size.x;
    // Along the wall, and through it.
    let p = select(in.p, in.p.yx, across);
    let size = select(in.size, in.size.yx, across);
    var color = g.ink.rgb;
    var cover = 1.0;
    switch in.kind {
        case PARTITION: { color = mix(color, g.ground.rgb, 0.25); }
        case FENCE: { color = mix(color, g.ground.rgb, 0.5); }
        case WINDOW: {
            let panes = max(line(p.y, 0.6), max(line(p.y - size.y * 0.5, 0.6), line(p.y - size.y, 0.6)));
            color = mix(g.ground.rgb, color, max(panes, max(line(p.x, 0.6), line(p.x - size.x, 0.6))));
        }
        case DOOR: {
            let leaf = line(p.x - 1.0, 2.0);
            let path = line(length(p) - size.x, 0.4) * 0.6;
            cover = max(leaf, path);
        }
        default: {}
    }
    return vec4f(color, cover * in.thin);
}

@fragment
fn wall_edges(in: Wall) -> @location(0) vec4f {
    return vec4f(g.ink.rgb, 1.0);
}

// What is under the pointer: 0 is nothing.
@fragment
fn wall_id(in: Wall) -> @location(0) u32 {
    if (in.kind == DOOR && any(in.p > in.size)) {
        discard;
    }
    return in.id + 1u;
}

// ── The floors ──

struct House {
    @location(0) origin: vec2f,
    @location(1) mirrored: f32,
}

// A house is 400 units wide.
fn in_plan(p: vec2f, house: House) -> vec2f {
    return house.origin + vec2f(select(p.x, 400.0 - p.x, house.mirrored > 0.0), p.y);
}

@vertex
fn outline(house: House, @location(2) p: vec2f) -> @builtin(position) vec4f {
    return to_clip(to_pixels(in_plan(p, house)));
}

@fragment
fn nothing() -> @location(0) vec4f {
    return vec4f(0.0);
}

struct Floor {
    @builtin(position) at: vec4f,
    @location(0) p: vec2f,
    @location(1) @interpolate(flat) pattern: u32,
}

@vertex
fn cover(house: House, @location(2) p: vec2f, @location(3) pattern: u32) -> Floor {
    return Floor(to_clip(to_pixels(in_plan(p, house))), p, pattern);
}

fn nearest_line(at: f32, period: f32) -> f32 {
    return line((fract(at / period + 0.5) - 0.5) * period, 0.3);
}

// A pattern goes away before its lines touch.
fn visible(period: f32) -> f32 {
    return clamp(period * g.zoom / g.scale / 4.0 - 1.0, 0.0, 1.0);
}

@fragment
fn floor_color(in: Floor) -> @location(0) vec4f {
    var hue: vec3f;
    var marks: f32;
    switch in.pattern {
        case 0u: {
            // Boards of 12 cm by 1.20 m, one in two half a length further.
            let row = floor(in.p.y / 6.0);
            let along = in.p.x + select(0.0, 30.0, row % 2.0 == 0.0);
            let end = nearest_line(along, 60.0);
            marks = max(nearest_line(in.p.y, 6.0), end) * visible(6.0);
            hue = vec3f(0.45, 0.22, 0.07);
        }
        case 1u, 2u: {
            let side = select(15.0, 5.0, in.pattern == 2u);
            marks = max(nearest_line(in.p.x, side), nearest_line(in.p.y, side)) * visible(side);
            hue = vec3f(0.1, 0.25, 0.45);
        }
        default: {
            // Blades in staggered rows.
            let row = floor(in.p.y / 9.0);
            let x = (fract(in.p.x / 14.0 + select(0.0, 0.5, row % 2.0 == 0.0)) - 0.5) * 14.0;
            let y = (fract(in.p.y / 9.0) - 0.5) * 9.0;
            marks = line(abs(x) - 1.2 - y * 0.2, 0.3) * line(y, 3.0) * visible(9.0);
            hue = vec3f(0.1, 0.35, 0.08);
        }
    }
    let ground = mix(g.ground.rgb, hue, 0.22);
    return vec4f(mix(ground, mix(hue, g.ink.rgb, 0.3), marks * 0.5), 1.0);
}

// ── The labels ──

// The sheet, in points: see `labels`.
const CELL = vec2f(256.0, 52.0);
const SHEET = vec2f(8.0, 20.0);
const TEXT = 40.0;

struct Label {
    @builtin(position) at: vec4f,
    @location(0) uv: vec2f,
}

// The text of a cell centered on a point of the plan, or `off` lines above it,
// along `x`. Nothing where it is too small to read or wider than `room`.
fn label(index: u32, cell: u32, middle: vec2f, x: vec2f, off: f32, room: f32) -> Label {
    let width = f32(cell >> 16u);
    // 30 cm in the plan, and 12 points at the most.
    let text = min(15.0 * g.zoom, 12.0 * g.scale);
    let k = text / TEXT;
    let n = (cell & 0xffffu) - 1u;
    if (cell == 0u || text < 5.0 * g.scale || width * k > room * g.zoom) {
        return Label(vec4f(0.0), vec2f(0.0));
    }
    let right = vec2f(x.x * g.turn.x - x.y * g.turn.y, x.x * g.turn.y + x.y * g.turn.x) / g.zoom;
    let down = vec2f(-right.y, right.x);
    let from_middle = (corner(index) - 0.5) * vec2f(width, CELL.y);
    let at = to_pixels(middle) - down * off
        + (right * from_middle.x + down * from_middle.y) * k;
    let in_sheet = vec2f(f32(n % 8u), f32(n / 8u)) * CELL + CELL * 0.5 + from_middle;
    return Label(to_clip(at), in_sheet / (CELL * SHEET));
}

@vertex
fn wall_label(
    @builtin(vertex_index) index: u32,
    @location(0) rect: vec4f,
    @location(1) style: vec2u,
) -> Label {
    let across = rect.w > rect.z;
    let length = max(rect.z, rect.w);
    let off = min(rect.z, rect.w) * 0.5 * g.zoom + 0.6 * min(15.0 * g.zoom, 12.0 * g.scale);
    let x = select(vec2f(1.0, 0.0), vec2f(0.0, -1.0), across);
    let cell = select(style.y, 0u, (style.x & LIFTED) != 0u);
    return label(index, cell, rect.xy + rect.zw * 0.5, x, off, length);
}

@vertex
fn room_label(
    @builtin(vertex_index) index: u32,
    house: House,
    @location(2) at: vec2f,
    @location(3) cell: u32,
) -> Label {
    return label(index % 4u, cell, in_plan(at, house), vec2f(1.0, 0.0), 0.0, 200.0);
}

@fragment
fn label_color(in: Label) -> @location(0) vec4f {
    return vec4f(g.ink.rgb, textureSample(sheet, smooth_sheet, in.uv).a);
}

// ── The keyboard ──

struct Ring {
    @builtin(position) at: vec4f,
    @location(0) p: vec2f,
    @location(1) @interpolate(flat) size: vec2f,
}

@vertex
fn ring(@builtin(vertex_index) index: u32) -> Ring {
    let more = vec2f(5.0 * g.scale / g.zoom);
    let p = mix(-more, g.ring.zw + more, corner(index));
    let size = (g.ring.zw + 2.0 * more) * g.zoom;
    return Ring(to_clip(to_pixels(g.ring.xy + p)), (p + more) * g.zoom, size);
}

@fragment
fn ring_color(in: Ring) -> @location(0) vec4f {
    let inside = min(in.p, in.size - in.p);
    let edge = min(inside.x, inside.y) < 2.5 * g.scale;
    let dash = fract((in.p.x + in.p.y) / (8.0 * g.scale)) < 0.65;
    if (!edge || !dash) {
        discard;
    }
    return g.accent;
}
