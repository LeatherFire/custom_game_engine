@group(0) @binding(0) var<uniform> view: View;
@group(0) @binding(1) var lit: texture_2d<f32>; // scene-linear RGB, fraction excluded from the screen-space bounce
@group(0) @binding(2) var geometry: texture_2d<f32>; // world normal, roughness
@group(0) @binding(3) var depth: texture_depth_2d;
@group(0) @binding(4) var albedo: texture_2d<f32>;
@group(0) @binding(5) var ambient: texture_2d<f32>; // attenuated indirect RGB, reflection share
@group(0) @binding(6) var linear: sampler;
@group(0) @binding(7) var layers: texture_2d<f32>;

fn world(uv: vec2f, z: f32) -> vec3f {
    let h = view.inv_vp * vec4f(uv * vec2f(2, -2) + vec2f(-1, 1), z, 1);
    return h.xyz / h.w;
}

const RADIUS = 2.15;
const TAPS = 14;
const_assert TAPS % 2 == 0;

fn tap(p: vec3f, n: vec3f, at: vec2i, size: vec2f, z: f32, diffuse: bool) -> vec4f {
    if (any(at < vec2i(0)) || any(at >= vec2i(size))) { return vec4f(0.); }
    if (z <= 0.0) { return vec4f(0.); }
    let delta = world((vec2f(at) + 0.5) / size, z) - p;
    let d2 = max(1e-6, dot(delta, delta));
    let ray = delta * inverseSqrt(d2);
    let weight = max(0.0, dot(n, ray) - 0.055) * max(0.0, 1.0 - d2 / (RADIUS * RADIUS));
    if (weight <= 0.0) { return vec4f(0.); }
    // Contact is local. A distant wall may bounce light without
    // casting the same dark rim as a surface a few centimetres away.
    let obscurance = weight * (0.38 + 1.05 / (1.0 + 26.0 * d2));
    // A pure metal or black receiver can still have contact shadows.
    // Only the diffuse term needs the emitter normal and radiance.
    if (!diffuse) { return vec4f(0., 0., 0., obscurance); }
    let facing = max(0.0, -dot(ray, textureLoad(geometry, at, 0).xyz));
    if (facing <= 0.) { return vec4f(0., 0., 0., obscurance); }
    let radiance = textureLoad(lit, at, 0);
    let indirect = min(radiance.rgb, vec3f(2.0)) * (weight * facing * (1.0 - radiance.a));
    return vec4f(indirect, obscurance);
}

// A spiral estimates the solid angle of nearby blockers. Reuse each blocker
// for one diffuse bounce, rejecting backfacing radiance and far geometry.
fn gather(p: vec3f, n: vec3f, px: vec2i, linear_z: f32, noise: f32, diffuse: bool) -> vec4f {
    let size = vec2f(textureDimensions(depth));
    let extent = min(0.42 * size.y, RADIUS * view.eye_focal.w / linear_z);
    let angle = noise * 6.2831853;
    var dir = vec2f(cos(angle), sin(angle));
    let rotate = mat2x2f(vec2f(-0.737369, 0.675490), vec2f(-0.675490, -0.737369));
    var sum = vec4f(0.);
    // Issue both independent depth reads before shading either tap.
    // Keep the original cubic spacing, rotation recurrence and sum order.
    // Clamp only the fetch. An offscreen tap still contributes zero.
    for (var i = 0; i < TAPS; i += 2) {
        let rings = (vec2f(f32(i)) + vec2f(0.5, 1.5)) / f32(TAPS);
        let radii = 1.25 + extent * rings * rings * rings;
        let other = rotate * dir;
        let a = px + vec2i(round(dir * radii.x));
        let b = px + vec2i(round(other * radii.y));
        dir = rotate * other;
        let za = textureLoad(depth, clamp(a, vec2i(0), vec2i(size) - 1), 0);
        let zb = textureLoad(depth, clamp(b, vec2i(0), vec2i(size) - 1), 0);
        sum += tap(p, n, a, size, za, diffuse);
        sum += tap(p, n, b, size, zb, diffuse);
    }
    return sum / f32(TAPS);
}

fn project(clip: vec4f) -> vec2f {
    return clip.xy / clip.w * vec2f(0.5, -0.5) + 0.5;
}

// March in homogeneous clip space, then bisect the first depth crossing.
// Misses leave the existing environment specular intact.
fn reflect_scene(p: vec3f, n: vec3f, ray: vec3f, noise: f32, roughness: f32, texel: f32) -> vec4f {
    if (dot(n,ray) <= 0.) { return vec4f(0.); }
    let start = p + n * clamp(1.5 * texel, 0.001, 0.024);
    let origin = view.vp * vec4f(start, 1);
    let step_clip = view.vp * vec4f(ray, 0);
    let size = vec2f(textureDimensions(depth));
    var lo = 0.0;
    // Distant features only survive reflection by a narrow specular lobe.
    let reach = mix(20.0, 4.5, smoothstep(0.13, 0.55, roughness));
    for (var i = 0; i < 31; i++) {
        let t = f32(i) + noise;
        var hi = max(2.0 * texel, 0.006) + t * (0.014 + 0.022 * t);
        if (lo >= reach) { break; }
        let clip = origin + step_clip * hi;
        if (clip.z <= 0.0 || clip.z >= clip.w) { break; }
        let uv = project(clip);
        if (!visible(uv)) { break; }
        let z = textureLoad(depth, vec2i(uv * size), 0);
        if (clip.z < z * clip.w) {
            // The upper endpoint always has a known depth. Keep both in
            // sync and only test the range after refining the crossing.
            var hit_z = z;
            var hit = clip;
            for (var j = 0; j < 6; j++) {
                let mid = (lo + hi) * 0.5;
                let test = origin + step_clip * mid;
                let sample_z = textureLoad(depth, vec2i(project(test) * size), 0);
                if (test.z < sample_z * test.w) {
                    hi = mid;
                    hit_z = sample_z;
                    hit = test;
                } else { lo = mid; }
            }
            if (hi >= reach) { break; }
            let hit_uv = project(hit);
            let edge = min(hit_uv, vec2f(1.0) - hit_uv);
            if (min(edge.x, edge.y) <= 0.005) { break; }
            let xy = vec2i(hit_uv * size);
            let surface = world((vec2f(xy) + 0.5) / size, hit_z);
            let error = distance(surface, start + hi * ray);
            let tolerance = clamp(3.0 * hit.w / view.eye_focal.w + 0.015 * hi, 0.008, 0.075);
            if (error >= 3.0 * tolerance) { break; }
            let confidence = smoothstep(0.005, 0.125, min(edge.x, edge.y))
                * (1.0 - smoothstep(tolerance, 3.0 * tolerance, error))
                * smoothstep(0.0, 0.35, -dot(ray, textureLoad(geometry, xy, 0).xyz))
                * (1.0 - smoothstep(0.48 * reach, reach, hi));
            if (confidence <= 0.) { break; }
            return vec4f(textureSampleLevel(lit, linear, hit_uv, 0.).rgb, confidence);
        }
        lo = hi;
    }
    return vec4f(0.0);
}

@fragment
fn indirect(pixel: Pixel) -> @location(0) vec4f {
    let px = vec2i(pixel.coord.xy);
    let base = textureLoad(lit, px, 0);
    let z = textureLoad(depth, px, 0);
    if (z <= 0.0) { return vec4f(base.rgb, 0.0); }
    let mat = textureLoad(geometry, px, 0);
    let n = normalize(mat.xyz);
    let p = world(pixel.uv, z);
    let linear_z = (view.vp * vec4f(p, 1)).w;
    let reflectance = textureLoad(albedo, px, 0);
    let metal = reflectance.a;
    let noise = fract(dot(pixel.coord.xy, vec2f(0.7548777, 0.5698403)) + view.options.x * 0.618034);
    var env = textureLoad(ambient, px, 0);
    var front = 1.;
    // The bounce arrives on the visible side only. Keep the full base
    // colour for metallic reflections, including mixed dielectric texels.
    if env.a < 0. {
        env.a = -env.a - 1.;
        front -= textureLoad(layers, px, 0).x;
    }
    var bounce = vec4f(0.);
    let receives_bounce = metal < 1.0 && any(reflectance.rgb > vec3f(0.));
    // Even without ambient light, a potential SSR hit uses visibility
    // between the polished limit and the screen reflection cutoff.
    let needs_visibility = any(env.rgb > vec3f(0.)) || (mat.w > 0.04 && mat.w < 0.58);
    if (receives_bounce || needs_visibility) {
        bounce = gather(p, n, px, linear_z, noise, receives_bounce);
    }
    let visibility = exp2(-5.0 * bounce.a);
    let diffuse = reflectance.rgb * (1.0 - metal) * front;
    // Leave sunlight, emission, clearcoat and air intact. A polished
    // reflection covers a much narrower solid angle than diffuse AO.
    let reflection_visibility = mix(1.0, visibility, smoothstep(0.04, 0.65, mat.w));
    let reflected = env.rgb * env.a * reflection_visibility;
    var color = base.rgb - env.rgb + env.rgb * ((1.0 - env.a) * visibility) + reflected;
    color += 1.65 * diffuse * bounce.rgb;
    if (mat.w < 0.58) {
        let eye = normalize(view.eye_focal.xyz - p);
        let r = fract(dot(pixel.coord.xy, vec2f(0.367, 0.713)) + view.options.x * 0.414214);
        let cone = mat.w * mat.w * 1.9 * sqrt(r);
        let mirror = reflect(-eye, n);
        let axis = select(vec3f(0, 1, 0), vec3f(1, 0, 0), abs(mirror.y) > 0.9);
        let tangent = normalize(cross(mirror, axis));
        let phi = noise * 6.2831853;
        let spread = cross(mirror, tangent) * sin(phi) + tangent * cos(phi);
        let ray = normalize(mirror + cone * spread);
        let hit = reflect_scene(p, n, ray, noise, mat.w, linear_z / view.eye_focal.w);
        let fresnel = pow(1.0 - saturate(dot(n, eye)), 5.0);
        let specular = mix(vec3f(0.04), reflectance.rgb, metal);
        let tint = mix(specular, max(vec3f(1.0 - mat.w), specular), fresnel) * (1.0 - mat.w * 0.65);
        let weight = hit.a * (1.0 - smoothstep(0.03, 0.58, mat.w));
        color += weight * (hit.rgb * tint * reflection_visibility - reflected);
    }
    return vec4f(color, min(65504.0, linear_z));
}
