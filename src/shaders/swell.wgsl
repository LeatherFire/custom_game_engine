// One height per point for the flow solver. Keep the breaking front, local
// transport and spray takeoff data independent of the displayed surface.
struct SeaCell {
    flow: vec4f, // depth in m, discharge in X and Z, advected foam
    shore: vec4f, // bed Y, saturation of sand, breaker intensity, last frame Y
    launch: vec4f, // takeoff Y, XZ velocity, age in seconds
}

fn sea_grid(xz:vec2f)->vec2f {return (xz+vec2f(24.,18.))*8.;}
fn sea_point(ij:vec2u)->vec2f {return vec2f(ij)*.125-vec2f(24.,18.);}
fn sea_index(ij:vec2u)->u32 {return ij.y*385u+ij.x;}

// The same wave train drives the open boundary and the outer mesh. Height
// and slope come from the same phase, even across the shoulder of a crest.
fn ocean_wave(p:vec2f,k:vec2f,t:f32,amplitude:f32)->vec3f {
    let phase=dot(k,p)-t;
    let c=cos(phase);
    return amplitude*vec3f(c+.155*(2.*c*c-1.),-k*sin(phase)*(1.+.62*c));
}
fn offshore(p:vec2f,t:f32,wind:f32)->vec3f {
    return ocean_wave(p,vec2f(.086,.406),t*1.65347+1.2,.205+.051*wind)
         + ocean_wave(p,vec2f(-.17,.514),t*2.036-.73,.067+.018*wind)
         + ocean_wave(p,vec2f(.31,.807),t*2.72+1.83,.042*wind)
         + ocean_wave(p,vec2f(-.81,1.11),t*3.63,.021*wind);
}

// A sheltered swell supplements the long open-water mode in this cove.
// Keep the level within the shallow solver's depth and velocity envelope.
fn incident_height(p:vec2f,t:f32,breeze:f32,long_wave:f32)->f32 {
    return offshore(p,t,breeze).x+.14*long_wave;
}
