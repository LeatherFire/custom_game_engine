@group(0) @binding(0) var<uniform> view: View;
@group(0) @binding(1) var lit: texture_2d<f32>; // scene-linear RGB, fraction excluded from the screen-space bounce
@group(0) @binding(2) var geometry: texture_2d<f32>; // world normal, roughness
@group(0) @binding(3) var depth: texture_depth_2d;
@group(0) @binding(4) var albedo: texture_2d<f32>;
@group(0) @binding(5) var ambient: texture_2d<f32>; // attenuated indirect RGB, reflection share
@group(0) @binding(6) var linear: sampler;

fn world(uv: vec2f, z: f32) -> vec3f {
    let h = view.inv_vp * vec4f(uv * vec2f(2, -2) + vec2f(-1, 1), z, 1);
    return h.xyz / h.w;
}

// A spiral estimates the solid angle of nearby blockers. Reuse each blocker
// for one diffuse bounce, rejecting backfacing radiance and far geometry.
fn gather(p: vec3f, n: vec3f, px: vec2i, linear_z: f32, noise: f32) -> vec4f {
    let size = vec2f(textureDimensions(depth));
    let radius = 2.15;
    let extent = min(0.42 * size.y, radius * view.eye_focal.w / linear_z);
    let angle = noise * 6.2831853;
    var dir = vec2f(cos(angle), sin(angle));
    let rotate = mat2x2f(vec2f(-0.737369, 0.675490), vec2f(-0.675490, -0.737369));
    var obscurance = 0.0;
    var indirect = vec3f(0.0);
    const TAPS = 14;
    for (var i = 0; i < TAPS; i++) {
        let ring = (f32(i) + 0.5) / f32(TAPS);
        // Keep more taps near the receiver. At 1080p the innermost
        // samples still resolve a thin foot on a table or a stair tread.
        let at = px + vec2i(round(dir * (1.25 + extent * ring * ring * ring)));
        dir = rotate * dir;
        if (any(at < vec2i(0)) || any(at >= vec2i(size))) { continue; }
        let z = textureLoad(depth, at, 0);
        if (z <= 0.0) { continue; }
        let delta = world((vec2f(at) + 0.5) / size, z) - p;
        let d2 = max(1e-6, dot(delta, delta));
        let ray = delta * inverseSqrt(d2);
        let weight = max(0.0, dot(n, ray) - 0.055) * max(0.0, 1.0 - d2 / (radius * radius));
        if (weight <= 0.0) { continue; }
        let facing = max(0.0, -dot(ray, textureLoad(geometry, at, 0).xyz));
        let radiance = textureLoad(lit, at, 0);
        indirect += min(radiance.rgb, vec3f(2.0)) * (weight * facing * (1.0 - radiance.a));
        // Contact is local. A distant wall may bounce light without
        // casting the same dark rim as a surface a few centimetres away.
        obscurance += weight * (0.38 + 1.05 / (1.0 + 26.0 * d2));
    }
    return vec4f(indirect, obscurance) / f32(TAPS);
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
        if (lo > reach) { break; }
        let clip = origin + step_clip * hi;
        if (clip.z <= 0.0 || clip.z >= clip.w) { break; }
        let uv = project(clip);
        if (!visible(uv)) { break; }
        let z = textureLoad(depth, vec2i(uv * size), 0);
        if (clip.z < z * clip.w) {
            for (var j = 0; j < 6; j++) {
                let mid = (lo + hi) * 0.5;
                let test = origin + step_clip * mid;
                let sample_z = textureLoad(depth, vec2i(project(test) * size), 0);
                if (test.z < sample_z * test.w) { hi = mid; } else { lo = mid; }
            }
            let hit = origin + step_clip * hi;
            let hit_uv = project(hit);
            let xy = vec2i(hit_uv * size);
            let surface = world((vec2f(xy) + 0.5) / size, textureLoad(depth, xy, 0));
            let error = distance(surface, start + hi * ray);
            let tolerance = clamp(3.0 * hit.w / view.eye_focal.w + 0.015 * hi, 0.008, 0.075);
            let edge = min(hit_uv, vec2f(1.0) - hit_uv);
            let confidence = smoothstep(0.005, 0.125, min(edge.x, edge.y))
                * (1.0 - smoothstep(tolerance, 3.0 * tolerance, error))
                * smoothstep(0.0, 0.35, -dot(ray, textureLoad(geometry, xy, 0).xyz))
                * (1.0 - smoothstep(0.48 * reach, reach, hi));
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
    let eye = normalize(view.eye_focal.xyz - p);
    let reflectance = textureLoad(albedo, px, 0);
    let metal = reflectance.a;
    let noise = fract(dot(pixel.coord.xy, vec2f(0.7548777, 0.5698403)) + view.options.x * 0.618034);
    let bounce = gather(p, n, px, linear_z, noise);
    let visibility = exp2(-5.0 * bounce.a);
    let diffuse = reflectance.rgb * (1.0 - metal);
    // Leave sunlight, emission, clearcoat and air intact. A polished
    // reflection covers a much narrower solid angle than diffuse AO.
    let env = textureLoad(ambient, px, 0);
    let reflection_visibility = mix(1.0, visibility, smoothstep(0.04, 0.65, mat.w));
    let reflected = env.rgb * env.a * reflection_visibility;
    var color = base.rgb - env.rgb + env.rgb * ((1.0 - env.a) * visibility) + reflected;
    color += 1.65 * diffuse * bounce.rgb;
    if (mat.w < 0.58) {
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
