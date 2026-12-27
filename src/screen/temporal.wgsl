@group(0) @binding(0) var<uniform> view: View;
@group(0) @binding(1) var current: texture_2d<f32>;
@group(0) @binding(2) var history: texture_2d<f32>;
@group(0) @binding(3) var velocity: texture_2d<f32>;
@group(0) @binding(4) var bilinear: sampler;

// Five-tap cubic reconstruction. Merge the two positive taps along
// each axis using linear filtering and renormalize after dropping corners.
fn history_color(uv: vec2f, size: vec2f, k: f32) -> vec3f {
    let p = uv * size - 0.5;
    let f = fract(p);
    let i = floor(p) + 0.5;
    // A slightly sharper kernel offsets repeated subpixel resampling.
    let w0 = -k * f * (1.0 - f) * (1.0 - f);
    let w3 = -k * f * f * (1.0 - f);
    let w2 = f * (k + f * (3.0 - 2.0 * k + f * (k - 2.0)));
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
    var lo = now.rgb;
    var neighbours = vec3f(-65504.);
    // Zero denotes sky, which is farther away than every valid surface.
    let receiver = select(now.a, 1e6, now.a == 0.0);
    var nearest = receiver;
    var farthest = receiver;
    var closest = xy;
    var matches = 0u;
    let tolerance = 0.035 * now.a + 0.03;
    for (var y = -1; y <= 1; y++) {
        for (var x = -1; x <= 1; x++) {
            let sample_xy = clamp(xy + vec2i(x,y), vec2i(0), size - 1);
            let c = textureLoad(current, sample_xy, 0);
            let z = select(c.a, 1e6, c.a == 0.0);
            if (z < nearest) { nearest = z; closest = sample_xy; }
            farthest = max(farthest, z);
            matches += u32(abs(c.a - now.a) <= tolerance);
            lo = min(lo, c.rgb);
            if (x != 0 || y != 0) { neighbours = max(neighbours, c.rgb); }
        }
    }
    // A subpixel branch and the sky can take turns covering a pixel.
    // Fade in only across distant depth breaks, including opaque silhouettes.
    // Test against the centre: a sloped surface can span twice the depth
    // tolerance from side to side while every neighbour still agrees.
    let edge = select(0.0, smoothstep(5.0, 7.5, nearest), matches < 9u);
    var moving_edge = false;
    if (nearest < receiver * 0.998) {
        let foreground = textureLoad(velocity, closest, 0).xy;
        let relative_speed = length((foreground - (pixel.uv - uv)) * vec2f(size));
        moving_edge = relative_speed > 0.9;
        // Follow the foreground through a narrow gap (at most a third
        // of the footprint). A broad reveal keeps its own motion.
        if (edge > 0.0 && (!moving_edge || matches <= 3u)) {
            uv = pixel.uv - foreground;
            if (!visible(uv)) { return now; }
            moving_edge = false;
        }
    }
    let old_z = textureLoad(history, vec2i(uv * vec2f(size)), 0).a;
    let speed = length((pixel.uv - uv) * vec2f(size));
    let invalid = abs(old_z - now.a) > tolerance;
    let departed = old_z > 0.0 && old_z < nearest * 0.99 - 0.003;
    if (departed && invalid) { return now; }
    if (moving_edge && old_z > 0.0 && old_z < receiver * 0.998) { return now; }
    let old_depth = select(old_z, 1e6, old_z == 0.0);
    // Only keep a mismatched sample inside the local depth range. An old
    // sky pixel therefore needs sky still visible in the neighbourhood.
    let coverage = select(0.0, edge, old_depth <= 1.035 * farthest);
    if (coverage == 0.0 && invalid && speed > 1.5) { return now; }
    let previous = history_color(uv, vec2f(size), mix(0.63, 0.80, coverage));
    let clipped = clamp(previous, lo, max(now.rgb, neighbours));
    // For smaller depth jumps, reject only when history also falls well
    // outside local colours. A backwards camera move shifts every depth.
    if (departed && any(abs(previous - clipped) > 0.35 * (0.05 + clipped))) { return now; }
    let feedback = mix(0.92, 0.55, smoothstep(1.5, 24.0, speed));
    let fallback = mix(0.55, 0.05, smoothstep(0., 1.5, speed));
    let weight = select(feedback, mix(fallback, feedback, coverage), invalid);
    // A very bright emitter in a rough screen reflection can be sampled
    // by just one ray. In the natural look, compress only the part above
    // both the reprojected colour and its eight current neighbours. Preserve
    // edges and persistent highlights; no extra taps or history surfaces.
    var estimate = now.rgb;
    if view.grade.y > 0. && matches == 9u && !invalid {
        let level = max(0., max(luminance(clipped), luminance(neighbours)));
        let value = luminance(now.rgb);
        let width = 0.004 + 0.18 * level;
        let excess = max(0., value - level - width);
        let limit = level + width * (1. + excess / (width + excess));
        estimate *= min(1., limit / max(value, 1e-6));
    }
    // Normalize temporal weights in compressed luminance.
    let current_weight = (1.0 - weight) / (0.65 + luminance(estimate));
    let old_weight = weight / (0.65 + luminance(clipped));
    return vec4f(mix(estimate, clipped, old_weight / (old_weight + current_weight)), now.a);
}
