@group(0) @binding(0) var<uniform> view: View;
@group(0) @binding(1) var image: texture_2d<f32>;
@group(0) @binding(2) var<storage, read_write> exposure: f32;
var<workgroup> bins: array<vec2f, 256>;

// Integrate a constant speed in stops/s for large changes, then exponential
// convergence. Split the frame at the crossover so a slow frame cannot
// overshoot, even when it spans both parts of the response.
fn adapt_ev(previous: f32, desired: f32, seconds: f32) -> f32 {
    let delta = desired - previous;
    let dim = delta < 0.0;
    let speed = select(1.4, 2.4, dim);
    let rate = select(1.4, 3.0, dim);
    // Ignore fluctuations smaller than 0.01 stop in either direction.
    let error = max(0.0, abs(delta) - 0.01);
    let ramp = clamp((error - speed / rate) / speed, 0.0, seconds);
    let remaining = (error - speed * ramp) * exp(-rate * (seconds - ramp));
    return previous + sign(delta) * (error - remaining);
}

// One workgroup, one fixed sample per cell of a 64x64 grid. Each column
// covers all 64 subcell X offsets, each row all 64 Y offsets. Thin rails
// or highlights crossing the frame no longer line up with entire columns.
@compute @workgroup_size(16, 16)
fn meter(@builtin(local_invocation_id) id: vec3u, @builtin(local_invocation_index) i: u32) {
    var sum = vec2f(0.0);
    let size = vec2f(textureDimensions(image));
    for (var j = 0u; j < 16u; j++) {
        let cell = id.xy + 16u * vec2u(j & 3u, j >> 2u);
        let offset = (cell.x * vec2u(17u, 37u) + cell.y * vec2u(27u, 12u)) & vec2u(63u);
        let uv = (vec2f(cell) + (vec2f(offset) + 0.5) / 64.0) / 64.0;
        let sample = textureLoad(image, vec2i(uv * size), 0);
        let d = uv - 0.5;
        let weight = select(0.16, 1.0, sample.a > 0.0) * (1.0 - 1.7 * dot(d, d));
        sum += weight * vec2f(log2(clamp(luminance(sample.rgb), 0.006, 2.5)), 1.0);
    }
    bins[i] = sum;
    for (var k = 128u; k > 0u; k >>= 1u) {
        workgroupBarrier();
        if (i < k) { bins[i] += bins[i+k]; }
    }
    if (i == 0u) {
        // Hold highlights and preserve a sense of night in very dark scenes.
        let ev = clamp(log2(0.216) - bins[0].x / bins[0].y, -1.7, 1.65);
        if (view.options.w > 0.0 || exposure <= 0.0) {
            exposure = exp2(ev);
        } else if (view.options.y > 0.0) {
            let old = log2(exposure);
            let next = adapt_ev(old, ev, view.options.y);
            if (next != old) { exposure = exp2(next); }
        }
    }
}
