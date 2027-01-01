// Snapshot of opaque HDR after screen-space lighting. Alpha is view depth
// in metres, with zero for sky. Never sample the surface we are writing.
@group(3) @binding(0) var opaque_light:texture_2d<f32>;

@group(3) @binding(1) var exit_faces:texture_2d<f32>;

fn screen_point(clip:vec4f)->vec2f {
    return clip.xy/max(clip.w,.0001)*vec2f(.5,-.5)+.5;
}
fn in_image(uv:vec2f)->bool {
    return all(uv>=vec2f(0.)) && all(uv<vec2f(1.));
}

// At each step, intersect the internal ray with the local tangent plane
// reconstructed at its projected endpoint. Fall back to the authored
// thickness if that boundary is missing, nearly tangent or inconsistent.
fn trace_exit(p:vec3f,ray:vec3f,limit:f32)->vec4f {
    var t=limit;
    for(var i=0;i<5;i++){
        let probe=p+t*ray;
        let clip=frame.clip*vec4f(probe,1.);
        let uv=screen_point(clip);
        if clip.w<=.001 || !in_image(uv) {break;}
        let back=textureSampleLevel(exit_faces,linear_sampler,uv,0.);
        let denom=dot(back.xyz,ray);
        if denom<.09 || dot(back.xyz,back.xyz)<.94 {break;}
        let step=dot(back.xyz,probe-frame.eye.xyz)*(back.w/clip.w-1.)/denom;
        t+=step;
        if t<limit*.08 || t>limit*2. {break;}
        if abs(step)<max(.002*clip.w,.003*limit) {
            return vec4f(normalize(back.xyz),t);
        }
    }
    return vec4f(0.,0.,0.,limit);
}

// Follow the outgoing ray through the opaque depth image. A foreground
// discontinuity cannot be the target. Missing rays use the local capture.
fn trace_background(p:vec3f,ray:vec3f)->vec3f {
    let a=frame.clip*vec4f(p,1.);
    let b=frame.clip*vec4f(ray,0.);
    var lo=0.;
    for(var i=1;i<=16;i++){
        var hi=.035*f32(i*i);
        let clip=a+hi*b;
        let uv=screen_point(clip);
        if clip.w<=.01 || !in_image(uv) {break;}
        let z=textureLoad(opaque_light,vec2i(uv*frame.viewport.zw),0).a;
        if z>0. && clip.w>=z {
            for(var j=0;j<5;j++){
                let mid=.5*(lo+hi);
                let test=a+mid*b;
                let xy=vec2i(screen_point(test)*frame.viewport.zw);
                let depth=textureLoad(opaque_light,xy,0).a;
                if depth>0. && test.w>=depth {hi=mid;} else {lo=mid;}
            }
            let hit=a+hi*b;
            let q=screen_point(hit);
            let depth=textureLoad(opaque_light,vec2i(q*frame.viewport.zw),0).a;
            let confidence=1.-smoothstep(.035,.14,abs(hit.w-depth));
            return vec3f(q,confidence);
        }
        // Far buildings and scenery behind a window can lie beyond the
        // 8.96 m near march. Reproject the actual depth on that same ray.
        // Keep the dense foreground tests above. Accept only a depth match,
        // never the original (unbent) UV or a surface in front of the exit.
        if i==16 && z>clip.w && b.w>.0001 {
            var candidate_z=z;
            for(var step=0;step<4;step++){
                let far_clip=a+((candidate_z-a.w)/b.w)*b;
                let projected=screen_point(far_clip);
                if !in_image(projected) {break;}
                let sampled=textureLoad(opaque_light,vec2i(projected*frame.viewport.zw),0).a;
                if sampled<=clip.w {break;}
                let error=abs(candidate_z-sampled);
                if error<.14 {
                    return vec3f(projected,1.-smoothstep(.035,.14,error));
                }
                candidate_z=sampled;
            }
        }
        lo=hi;
    }
    return vec3f(0.);
}

fn background_tap(uv:vec2f,front_depth:f32,fallback:vec3f)->vec3f {
    let edge=min(uv,1.-uv);
    let border=.5*frame.viewport.xy;
    let point=clamp(uv,border,1.-border);
    let behind=textureSampleLevel(opaque_light,linear_sampler,point,0.);
    let z=textureLoad(opaque_light,vec2i(point*frame.viewport.zw),0).a;
    // Screen-space rays cannot recover hidden geometry. Never bend a
    // foreground object into a surface behind it, or wrap around the image.
    let valid=select(smoothstep(front_depth-.001,front_depth+.012,z),1.,z==0.);
    return mix(fallback,behind.rgb,valid*smoothstep(0.,.028,min(edge.x,edge.y)));
}

fn refracted_light(v:Raster,g:GBuffer,ior:f32,thickness:f32)->vec3f {
    let incident=normalize(v.world-frame.eye.xyz);
    let ray=refract(incident,g.normal.xyz,1./ior);
    let m=objects[v.instance].model;
    let thickness_m=thickness*length((m*vec4f(ray,0.)).xyz);
    let depth=1./v.pos.w;
    var path=thickness_m;
    var uv=v.pos.xy*frame.viewport.xy;
    var fallback=textureLoad(opaque_light,vec2i(v.pos.xy),0).rgb;
    var confidence=1.;
    if path>.0001 {
        let back=trace_exit(v.world,ray,path);
        path=back.w;
        let exit_point=v.world+path*ray;
        uv=screen_point(frame.clip*vec4f(exit_point,1.));
        if dot(back.xyz,back.xyz)>.9 {
            let outgoing=refract(ray,-back.xyz,ior);
            if dot(outgoing,outgoing)>.5 {
                let hit=trace_background(exit_point,outgoing);
                uv=hit.xy;
                confidence=hit.z;
                let border=min(uv,1.-uv);
                if confidence<1. || min(border.x,border.y)<.03 {
                    fallback=reflected_environment(exit_point,outgoing,g.normal.w);
                }
            } else {
                // Total internal reflection. Approximate one trapped bounce.
                let bounced=reflect(ray,back.xyz);
                fallback=reflected_environment(exit_point,bounced,g.normal.w);
                confidence=0.;
                path*=2.;
            }
        }
    }
    if confidence==0. {return fallback*exp(-mat.absorption.rgb*path);}
    var light=background_tap(uv,depth,fallback);
    // Gather a narrow cone for frosted materials. The TAA jitter sequence
    // rotates it. Clear glass only requires the centre sample.
    let radius=g.normal.w*g.normal.w*min(1.,2.*(ior-1.))*.056;
    if radius*frame.viewport.w>.5 {
        let turn=6.2831853*fract(frame.panorama.z*.618034+hash(v.pos.xy));
        let extent=vec2f(frame.viewport.w*frame.viewport.x,1.)*radius;
        for(var i=0;i<12;i++) {
            let a=turn+f32(i)*2.399963;
            let offset=vec2f(cos(a),sin(a))*extent*sqrt((f32(i)+.5)/12.);
            light+=background_tap(uv+offset,depth,fallback);
        }
        light/=13.;
    }
    return mix(fallback,light,confidence)*exp(-mat.absorption.rgb*path);
}

fn forward_surface(v:Raster,front:bool)->vec4f {
    let base=base_color(v.uv,v.color);
    let dx=dpdx(v.uv);
    let dy=dpdy(v.uv);
    let curvature=normal_variance(v.normal);
    let footprint=max(length(dpdx(v.world)),length(dpdy(v.world)));
    if (!front && (mat.pbr.w<.5 || mat.optics.y>0.)) || base.a<mat.pbr.z {discard;}
    let obj=objects[v.instance];
    var fracture=Fracture();
    var failed=0.;
    if USE_DENTS && damaged_pane(obj) {
        fracture=broken_pane(obj,v.world,footprint);
        if fracture.missing>0. {discard;}
    } else if USE_DENTS && damaged_lamp(obj) {
        let p=impact_local(obj,v.world);
        failed=failed_lamp(obj,p);
        fracture=lens_damage(obj,p,failed,footprint);
    }
    let g=material(v,front,base,dx,dy,curvature);
    let ior=select(max(1.,mat.optics.z),1e6,mat.optics.z==0.);
    let ratio=(ior-1.)/(ior+1.);
    var optics=mat.optics.xy*vec2f(objects[v.instance].params.w,1.);
    optics.x*=mix(1.-.87*failed,.88,fracture.missing);
    if mat.absorption.w>0. {optics*=textureSampleGrad(ao_tex,textures,v.uv,dx,dy).gb;}
    var transmitted=vec4f(0.);
    if optics.x>0. && g.base.a<1. {
        transmitted=vec4f(refracted_light(v,g,ior,optics.y),optics.x);
    }
    let surface=shade_surface(v.world,g.base,g.normal,g.emissive,g.coat,v.pos.xy,ratio*ratio,transmitted);
    let white=saturate(.77*fracture.line+.26*fracture.frost)*(1.-fracture.missing);
    let color=mix(surface.color,vec3f(.82,.94,1.08),white);
    return vec4f(color,max(base.a,max(white,.82*failed)));
}

// OPAQUE/MASK coverage and optical transmission are independent in glTF.
// A fully covered glass surface provides its own focus depth and TAA motion.
struct GlassPixel {
    @location(0) radiance:vec4f,
    @location(1) velocity:vec2f,
};
@fragment fn glass(v:Raster,@builtin(front_facing) front:bool)->GlassPixel {
    let value=forward_surface(v,front);
    let previous_uv=v.prev.xy/max(v.prev.z,.001)*vec2f(.5,-.5)+.5;
    return GlassPixel(vec4f(value.rgb,1./v.pos.w),v.pos.xy*frame.viewport.xy-previous_uv);
}
@fragment fn transparent(v:Raster,@builtin(front_facing) front:bool)->@location(0) vec4f {
    return forward_surface(v,front);
}
