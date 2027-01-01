// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

// After `view.wgsl`.

struct Batch {
    // From the view's origin to the one of the items.
    offset: vec3f,
    // Keys, `NO_ITEM` for none.
    selected: u32,
    hovered: u32,
    current: u32,
    // Of the text of labels, the smallest and the largest, in device pixels. Of
    // points, how many corners they have.
    sizes: vec2f,
}

@group(1) @binding(0) var<uniform> batch: Batch;

// `teksilo_gpu_kit::PaintData`.
struct Paint {
    @location(2) color: vec4f,
    @location(3) style: u32,
    @location(4) key: u32,
}

fn is_selected(paint: Paint) -> bool {
    return paint.key == batch.selected || (paint.style & 512u) != 0u;
}

fn clip_of(position: vec3f) -> vec4f {
    return view.clip_from_origin * vec4f(position + batch.offset, 1.0);
}

// Whatever its state is.
fn own_color(paint: Paint) -> vec4f {
    let style = view.styles[paint.style & 15u].color;
    let own = select(
        pow((paint.color.rgb + 0.055) / 1.055, vec3f(2.4)),
        paint.color.rgb / 12.92,
        paint.color.rgb <= vec3f(0.04045),
    );
    return select(style, vec4f(own, paint.color.a), (paint.style & 256u) != 0u);
}

fn hover(color: vec4f, key: u32) -> vec4f {
    return select(color, mix(color, view.accent, 0.35), key == batch.hovered);
}

fn color_of(paint: Paint) -> vec4f {
    if (is_selected(paint)) {
        return view.accent;
    }
    return hover(own_color(paint), paint.key);
}

// Where the depths of what is in front of the rest start: a sixteenth of them
// each, lines, points and meshes behind labels. Depth is reversed, nearer is
// greater, and these are the nearest eighth of it.
const FRONT = 0.875;
const FRONT_LABEL = 0.9375;

// The depth `z` of `w`, as the style moves it.
fn moved(z: f32, w: f32, style: KitStyle, from_: f32) -> f32 {
    return select(z * style.lift, z * 0.0625 + w * from_, style.lift == 0.0);
}

// The same, never nearer than the nearest: for what is whole before the near
// plane.
fn depth_of(z: f32, w: f32, style: KitStyle, from_: f32) -> f32 {
    return min(moved(z, w, style, from_), w);
}

// The width of a style there, in device pixels.
fn width_at(style: KitStyle, w: f32) -> f32 {
    return style.width * select(
        view.scale * view.wider,
        kit_pixels_per_unit(w),
        style.in_model_units != 0u,
    );
}

// To the right, up, and to the eye: directions of length 1.
fn screen_axes() -> mat3x3f {
    let m = view.clip_from_origin;
    let right = normalize(vec3f(m[0].x, m[1].x, m[2].x));
    let up = normalize(vec3f(m[0].y, m[1].y, m[2].y));
    return mat3x3f(right, up, cross(right, up));
}

// Stripes, which show on the color of the selection too.
fn is_striped(key: u32, at: vec4f) -> bool {
    return key == batch.current && fract((at.x + at.y) / (12.0 * view.scale)) < 0.25;
}

// Their color, on an item of this one: the ink, or its opposite where the two
// have a contrast under 3, as white stripes on a white line.
fn stripe_on(color: vec4f) -> vec4f {
    let weights = vec3f(0.2126, 0.7152, 0.0722);
    let ink = dot(view.ink.rgb, weights);
    let under = dot(color.rgb, weights);
    if (max(ink, under) + 0.05 >= 3.0 * (min(ink, under) + 0.05)) {
        return view.ink;
    }
    return vec4f(vec3f(select(0.0, 1.0, ink < 0.18)), 1.0);
}

fn premultiplied(color: vec4f) -> vec4f {
    return vec4f(color.rgb * color.a, color.a);
}

// ── Lines ──

struct Line {
    @builtin(position) clip: vec4f,
    @location(0) @interpolate(flat) color: vec4f,
    @location(1) @interpolate(flat) key: u32,
}

// Half a round end: along the line away from its middle, and across it.
const ROUND = array(
    vec2f(1.0, 0.0),
    vec2f(0.8660254, 0.5),
    vec2f(0.5, 0.8660254),
    vec2f(0.0, 1.0),
);

@vertex
fn line_vertex(
    @builtin(vertex_index) index: u32,
    @location(0) from_: vec3f,
    @location(1) to_: vec3f,
    paint: Paint,
) -> Line {
    let style = view.styles[paint.style & 15u];
    let color = color_of(paint);
    var a = clip_of(from_);
    var b = clip_of(to_);
    // Cut at the near plane what would otherwise divide by a negative w. A
    // little after it, so that what is lifted stays before it.
    let near = view.near * 1.01;
    if (a.w < near && b.w < near) {
        return Line(vec4f(0.0, 0.0, -1.0, 1.0), color, paint.key);
    }
    if (a.w < near) { a = mix(a, b, (near - a.w) / (b.w - a.w)); }
    if (b.w < near) { b = mix(b, a, (near - b.w) / (a.w - b.w)); }

    // A strip: two sides at each of four steps of the first end, then of the
    // other.
    let along = normalize((b.xy / b.w - a.xy / a.w) * view.size + vec2f(1e-6, 0.0));
    let across = vec2f(-along.y, along.x);
    let step = index / 2u;
    let side = f32(index & 1u) * 2.0 - 1.0;
    let at_b = step >= 4u;
    var clip = select(a, b, at_b);
    var round = ROUND;
    let corner = round[select(step, 7u - step, at_b)];
    let out = along * corner.x * select(-1.0, 1.0, at_b) + across * corner.y * side;

    // Half the width in pixels, and a pixel is two of `size` in clip space.
    clip += vec4f(out * max(width_at(style, clip.w), 1.0) / view.size * clip.w, 0.0, 0.0);
    clip.z = depth_of(clip.z, clip.w, style, FRONT);
    return Line(clip, color, paint.key);
}

@fragment
fn line_fragment(in: Line) -> @location(0) vec4f {
    if (is_striped(in.key, in.clip)) {
        return stripe_on(in.color);
    }
    return premultiplied(in.color);
}

// ── Meshes ──

struct Face {
    @builtin(position) clip: vec4f,
    @location(0) normal: vec3f,
    @location(1) @interpolate(flat) color: vec4f,
    @location(2) @interpolate(flat) key: u32,
}

@vertex
fn mesh_vertex(
    @location(0) position: vec3f,
    @location(1) normal: vec4f,
    paint: Paint,
) -> Face {
    var clip = clip_of(position);
    // The near plane cuts it after this.
    clip.z = moved(clip.z, clip.w, view.styles[paint.style & 15u], FRONT);
    return Face(clip, normal.xyz, color_of(paint), paint.key);
}

@fragment
fn mesh_fragment(in: Face) -> @location(0) vec4f {
    if (is_striped(in.key, in.clip)) {
        return stripe_on(in.color);
    }
    return premultiplied(vec4f(kit_lit(in.color.rgb, in.normal), in.color.a));
}

// ── Points: each a disc that faces the eye, lit as a ball where its size is one
// of the model ──

// How wide a ring around a point is, in logical points.
const RING = 3.0;

struct Point {
    @builtin(position) clip: vec4f,
    // From its center, 1 at its edge.
    @location(0) from_center: vec2f,
    @location(1) @interpolate(flat) color: vec4f,
    @location(2) @interpolate(flat) state: u32,
    @location(3) @interpolate(flat) radius: f32,
    @location(4) @interpolate(flat) is_ball: u32,
}

const SELECTED = 1u;
const CURRENT = 2u;

fn state_of(paint: Paint) -> u32 {
    return select(0u, SELECTED, is_selected(paint))
        | select(0u, CURRENT, paint.key == batch.current);
}

// How wide the rings around a point are, in device pixels.
fn rings(state: u32) -> f32 {
    return RING * view.scale * f32(countOneBits(state));
}

@vertex
fn point_vertex(
    @builtin(vertex_index) index: u32,
    @location(0) position: vec3f,
    paint: Paint,
) -> Point {
    let style = view.styles[paint.style & 15u];
    let color = hover(own_color(paint), paint.key);
    let state = state_of(paint);
    var clip = clip_of(position);
    if (clip.w < view.near) {
        return Point(vec4f(0.0, 0.0, -1.0, 1.0), vec2f(0.0), color, state, 1.0, 0u);
    }
    // At least the middle of one pixel is in it.
    let radius = max(width_at(style, clip.w) * 0.5, 0.72);
    // A strip over a polygon: its corners 0, 1, -1, 2, -2... One of few corners
    // covers as much as the disc, and a square stands on a side.
    let corners = batch.sizes.x;
    let few = corners < 32.0;
    let turn = 6.2831853 / corners;
    let side = f32((index + 1u) / 2u) * select(-1.0, 1.0, (index & 1u) == 1u);
    let angle = (side + select(0.0, 0.5, few)) * turn;
    let out = select(1.0 + rings(state) / radius, sqrt(turn / sin(turn)), few);
    let from_center = vec2f(cos(angle), sin(angle)) * out;
    clip += vec4f(from_center * radius * 2.0 / view.size * clip.w, 0.0, 0.0);
    clip.z = depth_of(clip.z, clip.w, style, FRONT);
    return Point(clip, from_center, color, state, radius, style.in_model_units);
}

@fragment
fn point_fragment(in: Point) -> @location(0) vec4f {
    let out = length(in.from_center);
    var color = in.color;
    if (in.is_ball != 0u) {
        let normal = vec3f(in.from_center, sqrt(max(1.0 - out * out, 0.0)));
        color = vec4f(kit_lit(color.rgb, screen_axes() * normal), color.a);
    }
    let edge = fwidth(out);
    let rings = rings(in.state);
    if (rings == 0.0) {
        return premultiplied(color);
    }
    // The ring of the keyboard is around the one of the selection.
    let keyboard = (in.state & CURRENT) != 0u
        && (out - 1.0) * in.radius > rings - RING * view.scale;
    let ring = select(view.accent, view.ink, keyboard);
    return mix(premultiplied(color), ring, smoothstep(1.0 - edge, 1.0 + edge, out));
}

// ── Labels: each a part of a sheet of text ──

@group(2) @binding(0) var sheet: texture_2d<f32>;
@group(2) @binding(1) var smooth_: sampler;

struct Label {
    @builtin(position) clip: vec4f,
    // On the sheet, in its points.
    @location(0) at: vec2f,
    // From the middle, in device pixels.
    @location(1) from_middle: vec2f,
    @location(2) @interpolate(flat) half_: vec2f,
    // The corner of its part of the sheet, and the width of the text.
    @location(3) @interpolate(flat) place: vec3f,
    @location(4) @interpolate(flat) text: vec4f,
    @location(5) @interpolate(flat) plate: vec4f,
    @location(6) @interpolate(flat) key: u32,
}

@vertex
fn label_vertex(
    @builtin(vertex_index) index: u32,
    @location(0) position: vec3f,
    // Of the ball it is under, below 0 where it is on its position.
    @location(1) radius: f32,
    paint: Paint,
    @location(5) on_sheet: vec4u,
) -> Label {
    let style = view.styles[paint.style & 15u];
    let place = vec3f(on_sheet.xyz);
    var text = color_of(paint);
    var plate = style.behind;
    if (plate.a > 0.0) {
        let selected = is_selected(paint);
        text = select(own_color(paint), view.on_accent, selected);
        plate = select(hover(plate, paint.key), view.accent, selected);
    }
    var clip = clip_of(position);
    let per_unit = kit_pixels_per_unit(clip.w);
    let asked = style.width * select(
        view.scale * view.text_scale,
        per_unit,
        style.in_model_units != 0u,
    );
    let size = min(asked, batch.sizes.y);
    if (clip.w < view.near || place.z == 0.0 || size < batch.sizes.x) {
        let nowhere = vec4f(0.0, 0.0, -1.0, 1.0);
        return Label(nowhere, vec2f(), vec2f(), vec2f(1.0), place, text, plate, paint.key);
    }
    let gap = GAP * view.scale;
    let half_ = vec2f(place.z / TEXT * size * 0.5 + gap, size * LINE * 0.5);
    let corner = vec2f(f32(index & 1u), f32(index >> 1u)) * 2.0 - 1.0;
    let from_middle = corner * half_;
    let down = select(0.0, radius * per_unit + gap + half_.y, radius >= 0.0);
    clip += vec4f((from_middle - vec2f(0.0, down)) * 2.0 / view.size * clip.w, 0.0, 0.0);

    // As far as the near side of its ball and a radius more: before the lines
    // that come to it, and behind what is before it.
    let nearer = position + batch.offset + screen_axes()[2] * 2.0 * max(radius, 0.0);
    let before = view.clip_from_origin * vec4f(nearer, 1.0);
    let depth = select(1.0, before.z / before.w, before.w > view.near);
    clip.z = depth_of(depth, 1.0, style, FRONT_LABEL) * clip.w;

    let middle = place.xy + vec2f(PAD + place.z * 0.5, ROW * 0.5);
    let at = middle + from_middle * vec2f(1.0, -1.0) * TEXT / size;
    return Label(clip, at, from_middle, half_, place, text, plate, paint.key);
}

@fragment
fn label_fragment(in: Label) -> @location(0) vec4f {
    // Not what is beside it: half a texel of the smallest copy a text is read
    // from.
    let from_ = in.place.xy + 4.0;
    let to_ = in.place.xy + vec2f(in.place.z + 2.0 * PAD, ROW) - 4.0;
    let share = textureSample(sheet, smooth_, clamp(in.at, from_, to_) / SHEET).a * in.text.a;
    let inside = in.half_ - abs(in.from_middle);
    if (in.key == batch.current && min(inside.x, inside.y) < 1.5 * view.scale) {
        return view.ink;
    }
    let alpha = share + in.plate.a * (1.0 - share);
    if (alpha < 0.02) {
        discard;
    }
    // As the eye sees them: in linear light, thin dark text is gray.
    let color = mix(sqrt(in.plate.rgb), sqrt(in.text.rgb), share / alpha);
    return vec4f(color * color * alpha, alpha);
}

// ── Rectangles, seen from straight ahead ──

struct Rect {
    @builtin(position) clip: vec4f,
    // From the middle of the picture, in device pixels along its own sides, as
    // its left, top, right and bottom are.
    @location(4) at: vec2f,
    @location(0) @interpolate(flat) sides: vec4f,
    @location(1) @interpolate(flat) color: vec4f,
    @location(2) @interpolate(flat) state: u32,
    @location(3) @interpolate(flat) radius: f32,
}

// Where x and y go, from the middle of the picture to the right and down.
fn rect_axes() -> mat2x2f {
    let m = view.clip_from_origin;
    let pixels = view.size * vec2f(1.0, -1.0);
    return mat2x2f(normalize(m[0].xy * pixels), normalize(m[1].xy * pixels));
}

@vertex
fn rect_vertex(
    @builtin(vertex_index) index: u32,
    @location(0) from_: vec2f,
    @location(1) to_: vec2f,
    paint: Paint,
) -> Rect {
    let style = view.styles[paint.style & 15u];
    let axes = rect_axes();
    let half_ = view.size * vec2f(0.5, -0.5);
    let a = clip_of(vec3f(from_, 0.0));
    let b = clip_of(vec3f(to_, 0.0));
    let p = (a.xy * half_) * axes;
    let q = (b.xy * half_) * axes;
    let sides = vec4f(min(p, q), max(p, q));
    // A pixel more, for the ones its sides go through.
    let corner = vec2f(f32(index & 1u), f32(index >> 1u));
    let at = mix(sides.xy - 1.0, sides.zw + 1.0, corner);
    return Rect(
        vec4f(axes * at / half_, depth_of(a.z, 1.0, style, FRONT), 1.0),
        at,
        sides,
        hover(own_color(paint), paint.key),
        state_of(paint),
        style.radius * view.scale,
    );
}

@fragment
fn rect_fragment(in: Rect) -> @location(0) vec4f {
    let before = in.at - in.sides.xy;
    let after = in.sides.zw - in.at;
    // How much of the pixel is between its sides, be it thinner than one.
    let part = clamp(min(before, vec2f(0.5)) + min(after, vec2f(0.5)), vec2f(0.0), vec2f(1.0));
    // And how far it is out of the round corners.
    let size = in.sides.zw - in.sides.xy;
    let radius = min(in.radius, min(size.x, size.y) * 0.5);
    let corner = radius - min(before, after);
    let out = length(max(corner, vec2f(0.0))) + min(max(corner.x, corner.y), 0.0) - radius;
    let covered = min(part.x * part.y, clamp(0.5 - out, 0.0, 1.0));

    var color = premultiplied(in.color);
    if ((in.state & SELECTED) != 0u && out > -2.0 * view.scale) {
        color = view.accent;
    }
    // Inside the frame of the selection, and in dashes: both show.
    let dash = fract((in.at.x + in.at.y) / (8.0 * view.scale)) < 0.6;
    let inner = out > -6.0 * view.scale && out < -3.0 * view.scale;
    if ((in.state & CURRENT) != 0u && inner && dash) {
        color = view.ink;
    }
    return color * covered;
}
