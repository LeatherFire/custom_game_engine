@group(0) @binding(0) var<uniform> view: View;
@group(0) @binding(1) var current: texture_2d<f32>;
@group(0) @binding(2) var history: texture_2d<f32>;
@group(0) @binding(3) var velocity: texture_2d<f32>;
@group(0) @binding(4) var bilinear: sampler;

// Five-tap cubic reconstruction. Merge the two positive taps along
// each axis using linear filtering and renormalize after dropping corners.
fn history_color(uv: vec2f, size: vec2f) -> vec3f {
    let p = uv * size - 0.5;
    let f = fract(p);
    let i = floor(p) + 0.5;
    // A slightly sharper kernel offsets repeated subpixel resampling.
    const K = 0.63;
    let w0 = -K * f * (1.0 - f) * (1.0 - f);
    let w3 = -K * f * f * (1.0 - f);
    let w2 = f * (K + f * (3.0 - 2.0 * K + f * (K - 2.0)));
    let wc = 1.0 - w0 - w3;
    let c = (i + w2 / wc) / size;
    let a = (i - 1.0) / size;
    let b = (i + 2.0) / size;
    let center = textureSampleLevel(history, bilinear, c, 0.0).rgb;
    let horizontal = w0.x * textureSampleLevel(history, bilinear, vec2f(a.x, c.y), 0.0).rgb
        + w3.x * textureSampleLevel(history, bilinear, vec2f(b.x, c.y), 0.0).rgb;
    let vertical = w0.y * textureSampleLevel(history, bilinear, vec2f(c.x, a.y), 0.0).rgb
        + w3.y * textureSampleLevel(history, bilinear, vec2f(c.x, b.y), 0.0).rgb;
    return (wc.x * wc.y * center + wc.x * vertical + wc.y * horizontal) / (wc.x + wc.y - wc.x * wc.y);
}

// Accumulate HDR lighting on the stable, unjittered output grid.
// Reject disocclusions, then clip the old color to the local RGB envelope.
@fragment
fn temporal(pixel: Pixel) -> @location(0) vec4f {
    let xy = vec2i(pixel.coord.xy);
    let now = textureLoad(current, xy, 0);
    if (view.options.w > 0.0 || view.lens.w > 0.0) { return now; }
    var uv = pixel.uv - textureLoad(velocity, xy, 0).xy;
    if (now.a == 0.0) {
        let h = view.sky_to_previous * vec4f(pixel.uv * vec2f(2,-2) + vec2f(-1,1), 0, 1);
        if (h.w <= 0.0) { return now; }
        uv = h.xy / h.w * vec2f(0.5,-0.5) + 0.5;
    }
    if (!visible(uv)) { return now; }
    let size = vec2i(textureDimensions(current));
    let old_z = textureLoad(history, vec2i(uv * vec2f(size)), 0).a;
    let speed = length((pixel.uv - uv) * vec2f(size));
    let invalid = abs(old_z - now.a) > 0.035 * now.a + 0.03;
    if (invalid && speed > 1.5) { return now; }
    var lo = now.rgb;
    var hi = now.rgb;
    // Zero denotes sky, which is farther away than every valid surface.
    let receiver = select(now.a, 1e6, now.a == 0.0);
    var nearest = receiver;
    var closest = xy;
    for (var y = -1; y <= 1; y++) {
        for (var x = -1; x <= 1; x++) {
            let sample_xy = clamp(xy + vec2i(x,y), vec2i(0), size - 1);
            let c = textureLoad(current, sample_xy, 0);
            if (c.a > 0.0 && c.a < nearest) { nearest = c.a; closest = sample_xy; }
            lo = min(lo, c.rgb);
            hi = max(hi, c.rgb);
        }
    }
    // Reject a departed foreground even if the exposed wall itself barely
    // moved. Retain coverage at edges when the foreground is still nearby.
    let departed = old_z > 0.0 && old_z < nearest * 0.99 - 0.003;
    if (departed && invalid) { return now; }
    // At a moving silhouette the departed foreground can still be in
    // the 3x3 neighbourhood. Use its motion relative to this receiver
    // to distinguish disocclusion from a jittered sample of a still edge.
    if (nearest < receiver && old_z > 0.0 && old_z < receiver * 0.998) {
        let foreground_velocity = textureLoad(velocity, closest, 0).xy;
        let relative_speed = length((foreground_velocity - (pixel.uv - uv)) * vec2f(size));
        if (relative_speed > 0.9) { return now; }
    }
    let previous = history_color(uv, vec2f(size));
    let clipped = clamp(previous, lo, hi);
    // For smaller depth jumps, reject only when history also falls well
    // outside local colours. A backwards camera move shifts every depth.
    if (departed && any(abs(previous - clipped) > 0.35 * (0.05 + clipped))) { return now; }
    let feedback = mix(0.92, 0.55, smoothstep(1.5, 24.0, speed));
    let weight = select(feedback, mix(0.55, 0.05, smoothstep(0., 1.5, speed)), invalid);
    // Normalize temporal weights in compressed luminance. An isolated
    // glint has less influence, but a persistent highlight stays bright.
    let current_weight = (1.0 - weight) / (0.65 + luminance(now.rgb));
    let old_weight = weight / (0.65 + luminance(clipped));
    return vec4f(mix(now.rgb, clipped, old_weight / (old_weight + current_weight)), now.a);
}
