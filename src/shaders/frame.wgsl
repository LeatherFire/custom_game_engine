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
    weather: vec4f, // Sky origin in world XZ, volumetric fog, dynamic sky.
    lake: vec4f, // Centre, then weather time (-1 for still water, -2 for dry basin).
    lake_axes: vec4f, // Horizontal half edges in world XZ. Zero outside lake scenes.
};
@group(0) @binding(0) var<uniform> frame: Frame;
const PI = 3.14159265;

fn basin_radius(p:vec3f) -> f32 {
    let u=frame.lake_axes.xy;
    let v=frame.lake_axes.zw;
    let d=p.xz-frame.lake.xz;
    let det=abs(u.x*v.y-u.y*v.x);
    return max(abs(d.x*v.y-d.y*v.x),abs(u.x*d.y-u.y*d.x))/max(1e-7,det);
}
fn inside_lake(p:vec3f) -> bool {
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
