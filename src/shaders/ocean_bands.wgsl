// Periods in metres. Texel centres coincide with the world-space FFT nodes.
const OCEAN_WIDTH=vec3f(271.,49.,7.45);
fn ocean_uv(xz:vec2f,band:u32)->vec2f {
    return xz/OCEAN_WIDTH[band]+vec2f(.5/256.);
}
