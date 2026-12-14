// Single scattering in a spherical atmosphere. Distances in km.
// The equirectangular lookup table is regenerated when the sun changes.
const EARTH = 6360.;
const TOP = 6460.;
const BETA_R = vec3f(.005802,.013558,.0331);
const BETA_M = vec3f(.003996);
fn exit_distance(p:vec3f, ray:vec3f, radius:f32) -> f32 {
    let b = dot(p,ray);
    return -b + sqrt(max(0.0,b*b + radius*radius-dot(p,p)));
}
fn density(p:vec3f) -> vec2f {
    return exp(-max(0.,length(p)-EARTH)/vec2f(8.,1.2));
}
fn extinction(d:vec2f) -> vec3f {
    return exp(-BETA_R*d.x - BETA_M*1.11*d.y);
}
fn sun_transmittance(p:vec3f, dir:vec3f) -> vec3f {
    let b=dot(p,dir);
    if b<0. && dot(p,p)-b*b<EARTH*EARTH {return vec3f(0.);}
    let step_size=exit_distance(p,dir,TOP)/8.;
    var optical=vec2f(0.);
    for(var j=0; j<8; j++) {
        optical += density(p+dir*(f32(j)+.5)*step_size);
    }
    return extinction(optical*step_size);
}

@fragment fn atmosphere(@builtin(position) pixel:vec4f)->@location(0) vec4f {
    let angle=(pixel.x / 512.-.5)*2.*PI;
    let elevation=(1.-pixel.y/256.)*.5*PI;
    let dir=vec3f(sin(angle)*cos(elevation),sin(elevation),cos(angle)*cos(elevation));
    let sun=frame.sunlight.xyz;
    let eye=vec3f(0.,EARTH+.02,0.);
    let dt=exit_distance(eye,dir,TOP)/16.;
    let mu=dot(dir,sun);
    let rayleigh=3.*(1.+mu*mu)/(16.*PI);
    let g=.76;
    let mie=(1.-g*g)/(4.*PI*pow(1.+g*g-2.*g*mu,1.5));
    var optical=vec2f(0.);
    var scatter=vec3f(0.);
    for(var i=0;i<16;i++) {
        let p=eye+dir*(f32(i)+.5)*dt;
        let rho=density(p)*dt;
        let t=extinction(optical+.5*rho)*sun_transmittance(p,sun);
        scatter+=t*(BETA_R*rho.x*rayleigh + BETA_M*rho.y*mie);
        optical+=rho;
    }
    let broad=vec3f(.035,.066,.11)*smoothstep(-.14,.26,sun.y);
    let horizon=vec3f(.20,.155,.125)*exp(-elevation*15.)*smoothstep(-.12,.2,sun.y);
    let color=scatter*vec3f(7.1,9.5,13.1)+broad+horizon;
    return vec4f(color*frame.sunlight.w,1.);
}
