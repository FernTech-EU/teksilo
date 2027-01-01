// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

// After `View::WGSL`.

struct Sound {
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

@group(1) @binding(0) var<uniform> g: Sound;
@group(1) @binding(1) var<storage, read> peaks: array<u32>;

struct Wave {
    @builtin(position) at: vec4f,
    @location(0) @interpolate(flat) rect: vec4f,
    @location(1) @interpolate(flat) color: vec4f,
    @location(2) @interpolate(flat) sound: vec2u,
    @location(3) @interpolate(flat) fraction: f32,
}

@vertex
fn wave_vertex(
    @builtin(vertex_index) index: u32,
    // Left, top, right, bottom, in device pixels.
    @location(0) rect: vec4f,
    @location(1) color: vec4f,
    // Where its sound starts in the peaks, and the sample its left edge plays.
    @location(2) sound: vec2u,
    @location(3) fraction: f32,
) -> Wave {
    let corner = vec2f(f32(index & 1u), f32(index >> 1u));
    let at = mix(rect.xy, rect.zw, corner);
    let clip = vec4f(at / view.size * vec2f(2.0, -2.0) + vec2f(-1.0, 1.0), 0.0, 1.0);
    return Wave(clip, rect, color, sound, fraction);
}

fn peak(sound: u32, n: u32) -> vec2f {
    return unpack2x16snorm(peaks[sound + g.level + n % g.blocks]);
}

@fragment
fn wave_fragment(in: Wave) -> @location(0) vec4f {
    // The blocks this pixel covers, from the one its left edge is in.
    let x = in.at.x - 0.5 - in.rect.x;
    let from_sample = in.fraction + x * g.per_pixel + f32(in.sound.y % g.block);
    let first = max(from_sample, 0.0) / f32(g.block);
    let last = max(from_sample + g.per_pixel, 0.0) / f32(g.block);
    let base = in.sound.y / g.block;
    let i = u32(first);
    let j = u32(last);
    var low = 1.0;
    var high = -1.0;
    if (g.block == 1u) {
        // Close enough to see the samples: a line goes from one to the next.
        let a = mix(peak(in.sound.x, base + i).x, peak(in.sound.x, base + i + 1u).x, fract(first));
        let b = mix(peak(in.sound.x, base + j).x, peak(in.sound.x, base + j + 1u).x, fract(last));
        low = min(a, b);
        high = max(a, b);
        for (var n = i + 1u; n <= j; n++) {
            let v = peak(in.sound.x, base + n);
            low = min(low, v.x);
            high = max(high, v.y);
        }
    } else {
        for (var n = i; n <= j; n++) {
            let v = peak(in.sound.x, base + n);
            low = min(low, v.x);
            high = max(high, v.y);
        }
    }
    let top = in.rect.y + g.strip;
    let half = (in.rect.w - top) * 0.5 - 2.0 * view.scale;
    let y = (top + half + 2.0 * view.scale - in.at.y) / half;
    // Half a point thick at least, so that silence is a line.
    let away = max(low - y, y - high) * half - 0.5 * view.scale;
    // Inside the frame of a selected clip, which has round corners.
    let radius = min(4.0 * view.scale, min(in.rect.z - in.rect.x, in.rect.w - in.rect.y) * 0.5);
    let corner = radius - min(in.at.xy - in.rect.xy, in.rect.zw - in.at.xy);
    let out = length(max(corner, vec2f(0.0))) + min(max(corner.x, corner.y), 0.0) - radius;
    let inside = clamp(0.5 - out - 2.0 * view.scale, 0.0, 1.0);
    let covered = in.color.a * clamp(0.5 - away, 0.0, 1.0) * inside;
    return vec4f(in.color.rgb * covered, covered);
}
