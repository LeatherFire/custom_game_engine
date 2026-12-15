@group(3) @binding(0) var waves:texture_2d_array<f32>;
@group(3) @binding(1) var wave_sampler:sampler;

// The camera can cross a tile edge without shifting the wave phase. The last
// rings project to the horizon, while ordinary objects retain reverse Z.
fn open_grid(ij:vec2f)->vec2f {
    let d=abs(ij);
    let outer=max(d-vec2f(158.),vec2f(0.));
    let distance=d*(.151+.000048*d*d)+.014*outer*outer*outer*outer;
    return frame.eye.xz+sign(ij)*distance;
}
fn wave_field(xz:vec2f,band:u32,footprint:f32,layer:u32)->vec4f{
    let mip=log2(max(1.,footprint*256./OCEAN_WIDTH[band]));
    return textureSampleLevel(waves,wave_sampler,ocean_uv(xz+frame.ocean_phase[band].xy,band),i32(layer+band),mip);
}
fn ocean_weight(p:vec2f)->f32 {
    if frame.sea.z>1.5 {return 1.;}
    let offshore_distance=max(abs(p.x)-24.,-p.y-18.);
    return smoothstep(0.,53.,offshore_distance);
}
struct DeepSample {
    position:vec3f,
    previous:f32,
    shore_slope:vec2f,
    speed:vec2f,
}
fn deep_vertex(p:vec2f,spacing:f32)->DeepSample {
    let t=frame.sea.x;
    let dt=frame.sea.w;
    let wind=frame.sea.y;
    let amount=ocean_weight(p);
    let swell=wave_field(p,0u,spacing,0u);
    let last=wave_field(p,0u,spacing,6u);
    var movement=swell;
    var previous=last;
    if spacing<5.0 {
        let weight=1.-smoothstep(1.4,5.,spacing);
        movement+=wave_field(p,1u,spacing,0u)*weight;
        previous+=wave_field(p,1u,spacing,6u)*weight;
    }
    if spacing<.95 {
        let weight=1.-smoothstep(.2,.95,spacing);
        movement+=wave_field(p,2u,spacing,0u)*weight;
        previous+=wave_field(p,2u,spacing,6u)*weight;
    }
    var elevation=movement.x;
    // Skip history on the first update and on frames with no fixed tick.
    let history_valid=dt>0. && t>dt;
    var old=previous.x;
    var slope=vec2f(0.);
    if amount<1. {
        let a=offshore(p,t,wind);
        let g=wave_field(p,0u,spacing,3u);
        slope=a.yz+.14*g.xy;
        elevation=mix(incident_height(p,t,wind,swell.x),elevation,amount);
        old=mix(incident_height(p,t-dt,wind,last.x),old,amount);
    }
    let lateral=movement.yz*amount;
    let world=vec3f(p.x+lateral.x,elevation,p.y+lateral.y);
    let speed=select(vec2f(0.),(movement.yz-previous.yz)/max(.001,dt),history_valid);
    return DeepSample(world,select(elevation,old,history_valid),slope,speed*amount);
}

struct OffshoreLight {
    slope:vec2f,
    variance:f32,
    white:f32,
}
fn deep_light(p:vec2f,footprint:f32)->OffshoreLight {
    let a=wave_field(p,0u,footprint,3u);
    let b=wave_field(p,1u,footprint,3u);
    let c=wave_field(p,2u,footprint,3u);
    // Filter slope moments, then return sub-pixel energy to the BRDF.
    let energy=a.z+b.z+c.z;
    let resolved=dot(a.xy,a.xy)+dot(b.xy,b.xy)+dot(c.xy,c.xy);
    let variance=max(0.,energy-resolved);
    // Big swells make a shorter wave more likely to whiten. Avoid
    // painting broad, isolated dots at each maximum of the long field.
    let foam=saturate(.19*a.w+b.w*(.46+1.22*a.w)+c.w*(.1+.7*a.w+.42*b.w));
    return OffshoreLight(a.xy+b.xy+c.xy,variance,foam);
}

// Long-distance marine haze has a longer falloff than the forest. Evaluate
// the near volume first, then continue it along the same ray to the horizon.
fn marine_air(p:vec3f,eye:vec3f,pixel:vec2f,amount:f32)->vec4f {
    let dist=length(p-frame.eye.xyz);
    let weight=amount*smoothstep(26.,82.,dist);
    if weight<=0. {return air_light(p,pixel,vec3f(0.),0.);}
    let nearby=air_light(frame.eye.xyz-eye*26.,pixel,vec3f(0.),0.);
    let trans=exp(-.00047*(dist-26.));
    let mist=background(normalize(vec3f(-eye.x,.006,-eye.z)));
    let marine=vec4f(nearby.rgb+mist*(1.-trans)*nearby.a,nearby.a*trans);
    if weight>=1. {return marine;}
    return mix(air_light(p,pixel,vec3f(0.),0.),marine,weight);
}

// Project the sky ray onto distant rock faces. Refine the hit using the
// actual opaque depth, reject out-of-screen and under-water samples.
fn marine_mirror(p:vec3f,ray:vec3f,rough:f32,depth:f32)->vec3f {
    let env=environment(normalize(vec3f(ray.x,abs(ray.y)+.006,ray.z)),rough);
    if ray.y<.001 || ray.y>.65 || depth>400. { return env; }
    let start=frame.clip*vec4f(p,1.);
    let step=frame.clip*vec4f(ray,0.);
    if step.w<.12 { return env; }
    var distance=94.;
    for (var i=0; i<3; i++) {
        let q=start+distance*step;
        let uv=lake_uv(q);
        if edge_fade(uv)==0. {return env;}
        let sample=textureLoad(lake_bed,vec2i(uv*frame.viewport.zw),0);
        if sample.w<=depth {return env;}
        if i==2 {
            let agree=1.-smoothstep(1.5,8.,abs(q.w-sample.w));
            let weight=agree*edge_fade(uv)*smoothstep(-.08,.75,p.y-frame.lake.y+distance*ray.y);
            return mix(env,sample.rgb,weight);
        }
        distance=(sample.w-depth)/step.w;
    }
    return env;
}
