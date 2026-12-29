struct Frame {
    clip: mat4x4<f32>,
    previous_clip: mat4x4<f32>,
    inv_clip: mat4x4<f32>,
    shadows: array<mat4x4<f32>, 4>,
    eye: vec4f, // XYZ camera position, W canopy cover (-1 in the mirrored view).
    sunlight: vec4f,
    ground: vec4f,
    panorama: vec4f,
    viewport: vec4f,
    grid: vec4f, // First probe centre and spacing, zero spacing selects SSGI.
    reflection: vec4f, // Capture origin and enable flag.
    weather: vec4f, // Sky origin XZ, fog (-1 clear, 0 simple, 1 volumetric), dynamic sky.
    lake: vec4f, // Centre, then weather time (-1 for still water, -2 for dry basin).
    lake_axes: vec4f, // Lake half edges, or the river model's X and Z axes.
    river: vec4f, // Local rise, run, vertical scale, planar image available.
    river_extent: vec4f,
    river_banks: array<vec4f,8>,
    sea: vec4f, // seconds, wind, domain (1 cove, 2 open, -2 dry open), time since previous frame
    phase: vec4f, // XYZ to water model space, W to atmospheric height
    shadow_shift: vec4f, // World ray offset to the output pixel centre
    ocean_phase: array<vec4f,3>, // XY periodic FFT domains, first ZW analytic wave phase
};
@group(0) @binding(0) var<uniform> frame: Frame;
struct LocalLight {
    pos_inv_range: vec4f, // xyz local position (m), w = 1/range
    color_kind: vec4f,    // rgb linear color * intensity, w = 0 point / 1 spot
    dir_outer: vec4f,     // xyz normalized spot dir, w = cos(outer_angle)
    cone_pad: vec4f,      // x inverse cosine span, y first shadow face + 1, z texel pitch
};
struct LocalProjection {
    matrix: mat4x4f,
    tile: vec4f,
};
struct LocalLights {
    count: vec4u,
    items: array<LocalLight, 64>,
    shadow_clip: array<LocalProjection, 16>,
};
@group(0) @binding(3) var<uniform> local_lights: LocalLights;
const PI = 3.14159265;

struct LightHit {
    dir: vec3f,
    radiance: vec3f,
};
fn eval_local_light(light: LocalLight, p: vec3f) -> LightHit {
    let to_light = light.pos_inv_range.xyz - p;
    let dist_sq = dot(to_light, to_light);
    let inv_r = light.pos_inv_range.w;
    let ratio_sq = dist_sq * inv_r * inv_r;
    if ratio_sq >= 1.0 {
        return LightHit(vec3f(0., 1., 0.), vec3f(0.));
    }
    let dist = sqrt(max(dist_sq, 1e-6));
    let l = to_light / dist;
    let window = max(0.0, 1.0 - ratio_sq * ratio_sq);
    var atten = (window * window) / (dist_sq + 0.04);
    if light.color_kind.w > 0.5 {
        let cos_theta = dot(light.dir_outer.xyz, -l);
        let cone = clamp((cos_theta - light.dir_outer.w) * light.cone_pad.x, 0.0, 1.0);
        atten *= cone * cone;
    }
    return LightHit(l, light.color_kind.rgb * atten);
}

fn basin_radius(p:vec3f) -> f32 {
    let u=frame.lake_axes.xy;
    let v=frame.lake_axes.zw;
    let d=p.xz-frame.lake.xz;
    let det=abs(u.x*v.y-u.y*v.x);
    return max(abs(d.x*v.y-d.y*v.x),abs(u.x*d.y-u.y*d.x))/max(1e-7,det);
}
fn river_local(xz:vec2f) -> vec2f {
    let u=frame.lake_axes.xy;
    let v=frame.lake_axes.zw;
    let d=xz-frame.lake.xz;
    return vec2f(d.x*v.y-d.y*v.x,u.x*d.y-u.y*d.x)/(u.x*v.y-u.y*v.x);
}
fn water_level(xz:vec2f)->f32 {
    if frame.river.x<=0. {return frame.lake.y;}
    let z=river_local(xz).y;
    return frame.lake.y+frame.river.x*frame.river.z*smoothstep(0.,1.,-z/frame.river.y);
}
fn inside_lake(p:vec3f) -> bool {
    if frame.river.x>0. {
        let q=river_local(p.xz);
        let span=frame.river_extent;
        if frame.lake.w<0. || q.y<span.y || q.y>span.w {return false;}
        let i=min(u32(16.*(q.y-span.y)/(span.w-span.y)),15u);
        let pairs=frame.river_banks[i/2u];
        let bank=select(pairs.xy,pairs.zw,i%2u==1u);
        return q.x>=bank.x && q.x<=bank.y;
    }
    return frame.lake.w >= -1. && any(frame.lake_axes!=vec4f(0.)) && basin_radius(p)<=1.;
}

fn solar_flux(sun:vec4f) -> vec3f {
    let trans=exp(-vec3f(.045,.14,.322)/max(.035,sun.y));
    return 6.3*trans*smoothstep(-.06,.065,sun.y)*sun.w;
}

@vertex fn fullscreen(@builtin(vertex_index) id: u32) -> @builtin(position) vec4f {
    let uv = vec2f(f32((id << 1u) & 2u), f32(id & 2u));
    return vec4f(uv * 2.0 - 1.0, 0.0, 1.0);
}
