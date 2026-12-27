@group(0) @binding(0) var image: texture_2d<f32>;
@group(0) @binding(1) var bilinear: sampler;
@group(0) @binding(2) var<storage, read> exposure: f32;
@group(0) @binding(3) var<uniform> view: View;

fn tent(uv: vec2f, radius: f32) -> vec3f {
    let step = radius / vec2f(textureDimensions(image));
    let diag = step * vec2f(1,-1);
    return 0.25 * (
        textureSampleLevel(image, bilinear, uv - step, 0).rgb +
        textureSampleLevel(image, bilinear, uv + step, 0).rgb +
        textureSampleLevel(image, bilinear, uv - diag, 0).rgb +
        textureSampleLevel(image, bilinear, uv + diag, 0).rgb);
}

@fragment
fn bright(pixel: Pixel) -> @location(0) vec4f {
    let color = tent(pixel.uv, 1.0) * (exposure * view.grade.x);
    let knee = smoothstep(0.65, 1.8, luminance(color));
    return vec4f(min(vec3f(7.0), color) * knee, 1.0);
}

@fragment
fn down(pixel: Pixel) -> @location(0) vec4f {
    let c = textureSampleLevel(image, bilinear, pixel.uv, 0).rgb;
    return vec4f(0.4 * c + 0.6 * tent(pixel.uv, 1.5), 1.0);
}
