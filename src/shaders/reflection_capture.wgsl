// Single-bounce capture. The cubemap is not bound for reading in this pass.
fn local_reflection(p:vec3f, d:vec3f, r:f32)->vec4f {
    return vec4f(0.);
}
struct ReflectedSurface {
    @location(0) radiance:vec4f,
    @location(1) plane:vec4f,
};
fn reflected_color(p:vec3f,ij:vec2i,nr:vec4f,pixel:vec2f)->vec4f {
    let surface=shade(p,textureLoad(albedo,ij,0),nr,textureLoad(emission,ij,0),textureLoad(coat,ij,0).xy,pixel);
    return vec4f(min(surface.color,vec3f(16.)),1.);
}
// A reused depth/material face already has the exact tangent planes.
// Keep them in place and evaluate the current lighting only.
@fragment
fn relight_reflection(@builtin(position) pixel:vec4f) -> @location(0) vec4f {
    let ij=vec2i(pixel.xy);
    let z=textureLoad(depth,ij,0);
    if z<=0. {return vec4f(0.);}
    let uv=pixel.xy/vec2f(textureDimensions(depth));
    let h=frame.inv_clip*vec4f(uv*vec2f(2.,-2.)+vec2f(-1.,1.),z,1.);
    return reflected_color(h.xyz/h.w,ij,textureLoad(normals,ij,0),pixel.xy);
}
@fragment
fn capture_reflection(@builtin(position) pixel:vec4f) -> ReflectedSurface {
    let ij=vec2i(pixel.xy);
    let z=textureLoad(depth,ij,0);
    let uv=pixel.xy/vec2f(textureDimensions(depth));
    let h=frame.inv_clip*vec4f(uv*vec2f(2.,-2.)+vec2f(-1.,1.),z,1.);
    let p=h.xyz/h.w;
    let point=p-frame.eye.xyz;
    let dx=dpdx(point);
    let dy=dpdy(point);
    // RGB is premultiplied by coverage. Empty rays keep the original sky.
    if z<=0. {return ReflectedSurface(vec4f(0.),vec4f(0.));}
    let nr=textureLoad(normals,ij,0);
    let color=reflected_color(p,ij,nr,pixel.xy);
    // Depth discontinuities cannot define a reliable plane. Use the stored
    // material normal there, otherwise resolve the geometric tangent plane.
    var n=normalize(nr.xyz);
    if max(length(dx),length(dy))<length(point)*.04 {
        let cross_n=cross(dx,dy);
        if dot(cross_n,cross_n)>1e-18 {n=normalize(cross_n);}
    }
    return ReflectedSurface(color,vec4f(n,dot(point,n)));
}

// Cubemap directions do not share the main camera's view volume.
fn air_light(p:vec3f,pixel:vec2f,surface:vec3f,edge:f32)->vec4f {
    return simple_air(p,pixel,surface,edge);
}

// The sun disc is integrated by the water BRDF. Store view depth with
// the sky and terrain so attached reflections stay pinned at their base.
@fragment
fn lake_light(@builtin(position) pixel:vec4f) -> @location(0) vec4f {
    let ij=vec2i(pixel.xy);
    let z=textureLoad(depth,ij,0);
    let uv=pixel.xy*frame.viewport.xy;
    let h=frame.inv_clip*vec4f(uv*vec2f(2.,-2.)+vec2f(-1.,1.),z,1.);
    let p=h.xyz/h.w;
    if z<=0. {return vec4f(background(normalize(p-frame.eye.xyz)),500.);}
    let surface=shade(p,textureLoad(albedo,ij,0),textureLoad(normals,ij,0),
        textureLoad(emission,ij,0),textureLoad(coat,ij,0).xy,pixel.xy);
    return vec4f(surface.color,1./h.w);
}
