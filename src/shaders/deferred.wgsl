@group(1) @binding(0) var albedo: texture_2d<f32>;
@group(1) @binding(1) var normals: texture_2d<f32>;
@group(1) @binding(2) var emission: texture_2d<f32>;
@group(1) @binding(3) var depth: texture_depth_2d;
@group(1) @binding(4) var coat:texture_2d<f32>;
struct DeferredLight {
    @location(0) radiance:vec4f,
    @location(1) ambient:vec4f,
}
@fragment fn light(@builtin(position) pixel:vec4f) -> DeferredLight {
    let ij=vec2i(pixel.xy);
    let z=textureLoad(depth,ij,0);
    let uv=pixel.xy/vec2f(textureDimensions(depth));
    let wp=frame.inv_clip*vec4f(uv*vec2f(2.,-2.)+vec2f(-1.,1.),z,1.);
    let p=wp.xyz/wp.w;
    if z<=0. {
        let dir=normalize(p-frame.eye.xyz);
        let sun=smoothstep(.999973,.99999,dot(dir,frame.sunlight.xyz))*sunlight()*32.;
        if frame.weather.w>0. {
            let clouded=celestial(dir,0.);
            return DeferredLight(vec4f(clouded.rgb+sun*clouded.a,0.),vec4f(0.));
        }
        return DeferredLight(vec4f(background(dir)+sun,0.),vec4f(0.));
    }
    let base=textureLoad(albedo,ij,0);
    // Leave a short-range residual to SSGI inside the probe field.
    let exclude=1.-(1.-base.a)*(1.-.72*field_weight(p));
    let surface=shade(p,base,textureLoad(normals,ij,0),textureLoad(emission,ij,0),textureLoad(coat,ij,0).xy,pixel.xy);
    return DeferredLight(vec4f(surface.color,exclude),surface.ambient);
}
