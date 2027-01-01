// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

struct Globals {
    // Linear colors.
    line: vec4f,
    // Around the clip the keyboard is on.
    ring: vec4f,
    // The picture, in device pixels.
    size: vec2f,
    // Device pixels in a logical point.
    scale: f32,
    // Samples under one device pixel.
    per_pixel: f32,
    // Where the name of a clip ends, from its top, in device pixels.
    strip: f32,
    // The level of the peaks to read: where it starts in a sound, how many
    // samples its blocks have, and how many blocks it has.
    level: u32,
    block: u32,
    blocks: u32,
}

@group(0) @binding(0) var<uniform> g: Globals;
@group(0) @binding(1) var<storage, read> peaks: array<u32>;

const SELECTED = 1u;
const CURRENT = 2u;
const SOUND = 4u;

struct Shape {
    @builtin(position) at: vec4f,
    @location(0) @interpolate(flat) rect: vec4f,
    @location(1) @interpolate(flat) fill: vec4f,
    @location(2) @interpolate(flat) wave: vec4f,
    @location(3) @interpolate(flat) sound: vec3u,
    @location(4) @interpolate(flat) fraction: f32,
}

@vertex
fn shape(
    @builtin(vertex_index) index: u32,
    // Left, top, right, bottom, in device pixels.
    @location(0) rect: vec4f,
    @location(1) fill: vec4f,
    @location(2) wave: vec4f,
    // The flags, where its sound starts in the peaks, and the sample its left
    // edge plays.
    @location(3) sound: vec3u,
    @location(4) fraction: f32,
) -> Shape {
    let corner = vec2f(f32(index & 1u), f32(index >> 1u));
    let at = mix(rect.xy, rect.zw, corner);
    let clip = vec4f(at / g.size * vec2f(2.0, -2.0) + vec2f(-1.0, 1.0), 0.0, 1.0);
    return Shape(clip, rect, fill, wave, sound, fraction);
}

// How far `at` is outside of a rectangle with round corners.
fn outside(at: vec2f, rect: vec4f, radius: f32) -> f32 {
    let half = (rect.zw - rect.xy) * 0.5;
    let r = min(radius, min(half.x, half.y));
    let q = abs(at - rect.xy - half) - half + r;
    return length(max(q, vec2f(0.0))) + min(max(q.x, q.y), 0.0) - r;
}

@fragment
fn body(in: Shape) -> @location(0) vec4f {
    let clip = (in.sound.x & SOUND) != 0u;
    let out = outside(in.at.xy, in.rect, select(0.0, 4.0 * g.scale, clip));
    var color = in.fill;
    let selected = (in.sound.x & SELECTED) != 0u;
    if (selected && out > -2.0 * g.scale) {
        color = g.line;
    }
    // Dashes, which show on a clip that is selected too.
    let dash = fract((in.at.x + in.at.y) / (8.0 * g.scale)) < 0.6;
    if ((in.sound.x & CURRENT) != 0u && dash && out > -6.0 * g.scale && out < -3.0 * g.scale) {
        color = g.ring;
    }
    return vec4f(color.rgb, color.a * clamp(0.5 - out, 0.0, 1.0));
}

fn peak(sound: u32, n: u32) -> vec2f {
    return unpack2x16snorm(peaks[sound + g.level + n % g.blocks]);
}

@fragment
fn waveform(in: Shape) -> @location(0) vec4f {
    if ((in.sound.x & SOUND) == 0u) {
        discard;
    }
    // The blocks this pixel covers, from the one its left edge is in.
    let x = in.at.x - 0.5 - in.rect.x;
    let from_sample = in.fraction + x * g.per_pixel + f32(in.sound.z % g.block);
    let first = max(from_sample, 0.0) / f32(g.block);
    let last = max(from_sample + g.per_pixel, 0.0) / f32(g.block);
    let base = in.sound.z / g.block;
    let i = u32(first);
    let j = u32(last);
    var low = 1.0;
    var high = -1.0;
    if (g.block == 1u) {
        // Close enough to see the samples: a line goes from one to the next.
        let a = mix(peak(in.sound.y, base + i).x, peak(in.sound.y, base + i + 1u).x, fract(first));
        let b = mix(peak(in.sound.y, base + j).x, peak(in.sound.y, base + j + 1u).x, fract(last));
        low = min(a, b);
        high = max(a, b);
        for (var n = i + 1u; n <= j; n++) {
            let v = peak(in.sound.y, base + n);
            low = min(low, v.x);
            high = max(high, v.y);
        }
    } else {
        for (var n = i; n <= j; n++) {
            let v = peak(in.sound.y, base + n);
            low = min(low, v.x);
            high = max(high, v.y);
        }
    }
    let top = in.rect.y + g.strip;
    let half = (in.rect.w - top) * 0.5 - 2.0 * g.scale;
    let y = (top + half + 2.0 * g.scale - in.at.y) / half;
    // Half a point thick at least, so that silence is a line.
    let away = max(low - y, y - high) * half - 0.5 * g.scale;
    let inside = clamp(0.5 - outside(in.at.xy, in.rect, 4.0 * g.scale) - 2.0 * g.scale, 0.0, 1.0);
    return vec4f(in.wave.rgb, in.wave.a * clamp(0.5 - away, 0.0, 1.0) * inside);
}
