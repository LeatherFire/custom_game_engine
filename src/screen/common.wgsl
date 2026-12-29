// UV (0,0) is at the top left, NDC depth is in [0,1].
struct View {
    vp: mat4x4f,
    inv_vp: mat4x4f,
    sky_to_previous: mat4x4f, // rotation and FOV only, no parallax
    eye_focal: vec4f, // world eye position and vertical focal length in pixels
    options: vec4f,   // temporal sequence, elapsed seconds, encode sRGB, reset
    lens: vec4f,      // focus distance, far blur radius, radius cap, camera cut
    grade: vec4f,     // exposure compensation multiplier, natural look, reserved
    style: vec4f,     // 0 standard, 1 line, 2 print. Ink opacity and levels.
    palette: array<vec4f,4>, // ink, shadows, paper and sky in display space
}

struct Pixel {
    @builtin(position) coord: vec4f,
    @location(0) uv: vec2f,
}

@vertex
fn fullscreen(@builtin(vertex_index) index: u32) -> Pixel {
    let uv = vec2f(f32((index << 1u) & 2u), f32(index & 2u));
    return Pixel(vec4f(uv * vec2f(2, -2) + vec2f(-1, 1), 0, 1), uv);
}

fn luminance(rgb: vec3f) -> f32 {
    return dot(rgb, vec3f(0.2126, 0.7152, 0.0722));
}

fn visible(uv: vec2f) -> bool {
    return all(uv >= vec2f(0.0)) && all(uv < vec2f(1.0));
}
