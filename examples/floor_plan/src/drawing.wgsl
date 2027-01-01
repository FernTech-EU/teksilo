// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

// After `View::WGSL`.

@group(1) @binding(0) var sheet: texture_2d<f32>;
@group(1) @binding(1) var smooth_sheet: sampler;

// The styles of the picture: see `styled`.
fn ink() -> vec3f {
    return view.styles[0].color.rgb;
}

fn ground() -> vec3f {
    return view.styles[1].color.rgb;
}

// Device pixels in a unit of the plan.
fn zoom() -> f32 {
    return kit_pixels_per_unit(1.0);
}

fn to_clip(p: vec2f) -> vec4f {
    return kit_clip(vec3f(p, 0.0));
}

fn corner(index: u32) -> vec2f {
    return vec2f(f32(index & 1u), f32(index >> 1u));
}

// How much of a pixel a line covers, `away` from its middle, in units of the
// plan. It is a pixel wide at least.
fn line(away: f32, width: f32) -> f32 {
    let half = max(width * 0.5, 0.5 * view.scale / zoom());
    return clamp((half - abs(away)) * zoom() + 0.5, 0.0, 1.0);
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
    let width = max(size, vec2f(0.75 * view.scale / zoom()));
    let more = (width - size) * 0.5;
    let p = mix(-more, high + more, corner(index));
    let thin = size.x / width.x * size.y / width.y;
    let at = select(to_clip(rect.xy + p), vec4f(0.0), (style.x & LIFTED) != 0u);
    return Wall(at, p, size, kind, id, thin);
}

@fragment
fn wall_color(in: Wall) -> @location(0) vec4f {
    let across = in.size.y > in.size.x;
    // Along the wall, and through it.
    let p = select(in.p, in.p.yx, across);
    let size = select(in.size, in.size.yx, across);
    var color = ink();
    var cover = 1.0;
    switch in.kind {
        case PARTITION: { color = mix(color, ground(), 0.25); }
        case FENCE: { color = mix(color, ground(), 0.5); }
        case WINDOW: {
            let panes = max(line(p.y, 0.6), max(line(p.y - size.y * 0.5, 0.6), line(p.y - size.y, 0.6)));
            color = mix(ground(), color, max(panes, max(line(p.x, 0.6), line(p.x - size.x, 0.6))));
        }
        case DOOR: {
            let leaf = line(p.x - 1.0, 2.0);
            let path = line(length(p) - size.x, 0.4) * 0.6;
            cover = max(leaf, path);
        }
        default: {}
    }
    return vec4f(color, 1.0) * cover * in.thin;
}

@fragment
fn wall_edges(in: Wall) -> @location(0) vec4f {
    return vec4f(ink(), 1.0);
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
    return to_clip(in_plan(p, house));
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
    return Floor(to_clip(in_plan(p, house)), p, pattern);
}

fn nearest_line(at: f32, period: f32) -> f32 {
    return line((fract(at / period + 0.5) - 0.5) * period, 0.3);
}

// A pattern goes away before its lines touch.
fn visible(period: f32) -> f32 {
    return clamp(period * zoom() / view.scale / 4.0 - 1.0, 0.0, 1.0);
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
    let ground = mix(ground(), hue, 0.22);
    return vec4f(mix(ground, mix(hue, ink(), 0.3), marks * 0.5), 1.0);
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
    let text = min(15.0 * zoom(), 12.0 * view.scale);
    let k = text / TEXT;
    let n = (cell & 0xffffu) - 1u;
    if (cell == 0u || text < 5.0 * view.scale || width * k > room * zoom()) {
        return Label(vec4f(0.0), vec2f(0.0));
    }
    // In device pixels, y down.
    let to_ndc = vec2f(2.0, -2.0) / view.size;
    let right = normalize((view.clip_from_origin * vec4f(x, 0.0, 0.0)).xy / to_ndc);
    let down = vec2f(-right.y, right.x);
    let from_middle = (corner(index) - 0.5) * vec2f(width, CELL.y);
    let away = (right * from_middle.x + down * from_middle.y) * k - down * off;
    let in_sheet = vec2f(f32(n % 8u), f32(n / 8u)) * CELL + CELL * 0.5 + from_middle;
    return Label(to_clip(middle) + vec4f(away * to_ndc, 0.0, 0.0), in_sheet / (CELL * SHEET));
}

@vertex
fn wall_label(
    @builtin(vertex_index) index: u32,
    @location(0) rect: vec4f,
    @location(1) style: vec2u,
) -> Label {
    let across = rect.w > rect.z;
    let length = max(rect.z, rect.w);
    let off = min(rect.z, rect.w) * 0.5 * zoom() + 0.6 * min(15.0 * zoom(), 12.0 * view.scale);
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
    return vec4f(ink(), 1.0) * textureSample(sheet, smooth_sheet, in.uv).a;
}
