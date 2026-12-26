// One finite plane, composited in HDR after opaque lighting and before glass/TAA.
// Alpha of both inputs is linear camera depth. Neither input includes water.
@group(1) @binding(0) var lake_bed:texture_2d<f32>;
@group(1) @binding(1) var lake_mirror:texture_2d<f32>;

struct LakeVertex {
    @builtin(position) position:vec4f,
    @location(0) world:vec3f,
}
struct LakePixel {
    @location(0) light:vec4f,
    @location(1) velocity:vec2f,
}

@vertex fn lake_vertex(@builtin(vertex_index) i:u32) -> LakeVertex {
    let corner=array<vec2f,6>(vec2f(-1.,-1.),vec2f(1.,-1.),vec2f(-1.,1.),
        vec2f(-1.,1.),vec2f(1.,-1.),vec2f(1.,1.))[i];
    let xz=frame.lake_axes.xy*corner.x+frame.lake_axes.zw*corner.y;
    let p=frame.lake.xyz+vec3f(xz.x,0.,xz.y);
    return LakeVertex(frame.clip*vec4f(p,1.),p);
}

fn lake_uv(clip:vec4f) -> vec2f {
    return clip.xy/max(clip.w,.001)*vec2f(.5,-.5)+.5;
}

// Sum analytic slopes, not heights. Filter each wave independently along
// its projected axis to keep subpixel ripples out of distant tree silhouettes.
fn wave(k:vec2f, p:vec2f, dx:vec2f, dy:vec2f, phase:f32, slope:f32)->vec2f {
    let bandwidth=max(abs(dot(dx,k)),abs(dot(dy,k)));
    let weight=1.-smoothstep(.66,3.35,bandwidth);
    return normalize(k)*(slope*weight*cos(dot(k,p)-phase));
}
fn lake_slopes(p:vec2f, dx:vec2f, dy:vec2f) -> vec2f {
    let t=frame.lake.w;
    if t<0. {return vec2f(0.);}
    // Match the +X/-Z travelling gusts that animate the foliage.
    let drift=t-dot(p,vec2f(.9486833,-.3162278))/3.4;
    let seed=dot(p,vec2f(1.73,2.31));
    let amplitude=.5+.5*sin(1.13*drift+.78*sin(.67*drift+.04*seed));
    let q=p+.092*vec2f(sin(p.y*.84+t*.57),cos(p.x*.95-t*.34))
        +.026*sin(p.yx*vec2f(4.31,3.6)-t*.73);
    let swell=wave(vec2f(2.61,-2.32),q,dx,dy,t*5.86,.0046)
        +wave(vec2f(1.48,4.13),q,dx,dy,t*6.56,.0031)
        +wave(vec2f(8.64,-.76),q,dx,dy,t*9.22,.0041);
    let ripples=wave(vec2f(12.7,-17.8),q,dx,dy,t*14.63,.0065)
        +wave(vec2f(21.1,8.61),q,dx,dy,t*14.95,.0045)
        +wave(vec2f(30.6,-6.23),q,dx,dy,t*17.5,.0049)
        +wave(vec2f(38.9,-42.8),q,dx,dy,t*23.84,.0054)
        +wave(vec2f(71.2,23.4),q,dx,dy,t*27.15,.0037)
        +wave(vec2f(121.,-65.),q,dx,dy,t*36.76,.003);
    return swell+(.52+1.13*amplitude*amplitude)*ripples;
}

// Unpolarized reflectance for an air-to-freshwater interface.
fn lake_fresnel(cos_i:f32) -> f32 {
    let eta=1.333;
    let cos_t=sqrt(1.-(1.-cos_i*cos_i)/(eta*eta));
    let s=(cos_i-eta*cos_t)/(cos_i+eta*cos_t);
    let p=(eta*cos_i-cos_t)/(eta*cos_i+cos_t);
    return .5*(s*s+p*p);
}

fn edge_fade(uv:vec2f)->f32 {
    let margin=min(uv,1.-uv)*frame.viewport.zw;
    return smoothstep(1.,15.,min(margin.x,margin.y));
}

// Follow a refracted ray in the already-lit depth image. A depth jump onto
// dry land is a miss, never a sample from behind a rock. Refine successful
// crossings, and fade back to the undistorted tap near the image boundary.
fn refracted_bed(p:vec3f, ray:vec3f, original:vec4f) -> vec4f {
    let origin=frame.clip*vec4f(p,1.);
    let delta=frame.clip*vec4f(ray,0.);
    var lo=0.;
    for (var i=1; i<=10; i++) {
        var hi=.052*f32(i*i);
        let probe=origin+hi*delta;
        let uv=lake_uv(probe);
        if probe.w<=.01 || edge_fade(uv)==0. {break;}
        let z=textureLoad(lake_bed,vec2i(uv*frame.viewport.zw),0).a;
        if z>0. && probe.w>=z {
            for (var j=0; j<5; j++) {
                let mid=.5*(lo+hi);
                let q=origin+mid*delta;
                let d=textureLoad(lake_bed,vec2i(lake_uv(q)*frame.viewport.zw),0).a;
                if d>0. && d<=q.w { hi=mid; } else { lo=mid; }
            }
            let q=origin+hi*delta;
            let coord=lake_uv(q);
            let tap=textureSampleLevel(lake_bed,linear_sampler,coord,0.);
            let y=frame.eye.y-frame.lake.y;
            var submerged=(y-hi*ray.y)*tap.w/q.w-y;
            if frame.river.x>0. || frame.sea.z>0. {
                let hit=frame.eye.xyz+(p+hi*ray-frame.eye.xyz)*(tap.w/q.w);
                submerged=surface_height(hit.xz)-hit.y;
            }
            let tol=.009+.0025*q.w;
            let footprint=length(coord-lake_uv(origin));
            let valid=smoothstep(.0,.026,submerged)*edge_fade(coord)
                *(1.-smoothstep(.064,.17,footprint))
                *(1.-smoothstep(tol,tol*3.,abs(q.w-tap.w)));
            return mix(original,vec4f(tap.rgb,submerged),valid);
        }
        lo=hi;
    }
    return original;
}

@fragment fn lake_surface(v:LakeVertex)->LakePixel {
    let xy=vec2i(v.position.xy);
    let uv=v.position.xy*frame.viewport.xy;
    // Interpolation across two large clipped triangles perturbs the phase
    // of the shortest waves differently on Metal and WebGPU. Intersect the
    // pixel ray with the lake plane. Use the reverse-Z far point in homogeneous
    // space to avoid subtracting two nearly equal positions near the eye.
    let far=frame.inv_clip*vec4f(uv*vec2f(2.,-2.)+vec2f(-1.,1.),0.,1.);
    let line=far.xyz-frame.eye.xyz*far.w;
    var p=v.world;
    if abs(line.y)>1e-5 {
        p=frame.eye.xyz+line*((frame.lake.y-frame.eye.y)/line.y);
    }
    let depth=1./v.position.w;
    let path=p-frame.eye.xyz;
    let eye=-normalize(path);
    let base=textureLoad(lake_bed,xy,0);
    let vertical=max(.0001,frame.eye.y-frame.lake.y);
    let water_depth=select(max(0.,vertical*(base.w/depth-1.)),20.,base.w==0.);
    let slope=lake_slopes(p.xz+frame.phase.xz,dpdx(p.xz),dpdy(p.xz))*smoothstep(.0,.19,water_depth);
    let n=normalize(vec3f(-slope.x,1.,-slope.y));
    let up=vec3f(0.,1.,0.);
    let incidence=saturate(dot(eye,n));
    let f=lake_fresnel(incidence);

    // The planar image already projects the exact reflected ray for a flat
    // lake. Only bend the portion of the ray *beyond* its water contact.
    let mirror_z=textureLoad(lake_mirror,xy,0).w;
    let reflected=reflect(-eye,n);
    let virtual_ray=reflect(reflected,up);
    let reach=max(0.,mirror_z-depth)*length(path)/depth;
    let hit=p+virtual_ray*reach;
    let lookup=lake_uv(frame.clip*vec4f(hit,1.));
    // A perturbed ray can miss the mirror near the frame edge. Return
    // gradually to the valid unperturbed ray, keeping the same shoreline.
    let sample_uv=mix(uv,lookup,edge_fade(lookup));
    let mirror=textureSampleLevel(lake_mirror,linear_sampler,
        clamp(sample_uv,.5*frame.viewport.xy,1.-.5*frame.viewport.xy),0.).rgb;

    let ray=refract(-eye,n,1./1.333);
    let bed=refracted_bed(p,ray,vec4f(base.rgb,water_depth));
    let bottom=bed.rgb;
    let thickness=bed.w;
    let sun=frame.sunlight.xyz;
    let nl=max(.0,dot(n,sun));
    let irradiance=sunlight()*cloud_sun(p);
    let vis=visibility(p,up,max(0.,sun.y),v.position.xy);
    let light=irradiance*vis;
    // Extinction includes the submerged view ray and the sunlight path.
    let optical=thickness*(1./max(.1,-ray.y)+.73/sqrt(.437+.563*sun.y*sun.y));
    let transmit=exp(-vec3f(.79,.335,.235)*optical);
    let scattered=vec3f(.009,.068,.073)*(.32*frame.sunlight.w+light*nl*.43);
    // A finite solar lobe avoids treating the disc as a point in the
    // mirror map. Widen it as the view footprint loses fine detail.
    let h=normalize(eye+sun+vec3f(.0000001));
    let nh=saturate(dot(n,h));
    let a2=.000006+.000024*smoothstep(9.,35.,depth);
    let d=1.-nh*nh*(1.-a2);
    let spec=lake_fresnel(saturate(dot(h,eye)))*a2/(4.*PI*d*d*max(.04,incidence));
    let glint=light*min(spec,14.)*smoothstep(.0,.06,nl)+water_local_glint(p,n,eye,a2,incidence,14.);
    let air=air_light(p,v.position.xy,vec3f(0.),0.);
    // Opaque light already contains the foreground air. Apply it only
    // to the part we replace, so shore contacts match the dry geometry.
    let bed_weight=(1.-f)*transmit;
    let surface=mirror*f+glint+scattered*(1.-transmit)*(1.-f);
    let color=surface*air.a+air.rgb*(1.-bed_weight)+bottom*bed_weight;
    // Reproject distant scenery using its virtual depth. The near shore
    // follows the water contact, including at a disocclusion.
    let motion=p+path*max(0.,mirror_z/depth-1.)*smoothstep(.13,.64,f);
    let prev=lake_uv(frame.previous_clip*vec4f(motion,1.));
    return LakePixel(vec4f(color,depth),uv-prev);
}
