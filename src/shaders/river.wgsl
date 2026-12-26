// The velocity field, sources of foam and bank mask live on the ribbon,
// independent of the current camera, wind and screen-space history.
struct RiverVertex {
    @builtin(position) position:vec4f,
    @location(0) world:vec3f,
    @location(1) velocity:vec2f,
    @location(2) masks:vec3f,
    @location(3) local:vec2f,
}
@vertex fn river_vertex(@location(0) p:vec3f, @location(2) velocity:vec2f,
                       @location(4) masks:vec4f)->RiverVertex {
    let xz=frame.lake_axes.xy*p.x+frame.lake_axes.zw*p.z;
    let world=frame.lake.xyz+vec3f(xz.x,p.y*frame.river.z,xz.y);
    return RiverVertex(frame.clip*vec4f(world,1.),world,velocity,masks.rgb,p.xz);
}

fn foam_hash(cell:vec2f)->f32 {
    var h=fract(cell.xyx*vec3f(.1031,.103,.0973));
    h+=dot(h,h.yzx+33.33);
    return fract((h.x+h.y)*h.z);
}
fn foam_noise(p:vec2f)->f32 {
    let cell=floor(p);
    let f=fract(p);
    let a=f*f*(3.-2.*f);
    return mix(mix(foam_hash(cell),foam_hash(cell+vec2f(1.,0.)),a.x),
               mix(foam_hash(cell+vec2f(0.,1.)),foam_hash(cell+1.),a.x),a.y);
}

// Each sample drifts only a fraction of a second. Crossfade to another
// phase before resetting to keep the pattern continuous in high shear.
fn current_detail(p:vec2f,dx:vec2f,dy:vec2f,t:f32,chop:f32,foam:f32)->vec3f {
    let warp=vec2f(sin(dot(p,vec2f(3.7,4.2))+t*1.7),cos(dot(p,vec2f(5.1,-3.2))-t*1.4));
    let q=p+(.024+chop*.055)*warp;
    let ripples=wave(vec2f(3.1,9.7),q,dx,dy,t*1.32,.025)
        +wave(vec2f(-7.8,14.1),q,dx,dy,t*2.64,.018)
        +wave(vec2f(20.4,12.1),q,dx,dy,t*3.8,.028)
        +wave(vec2f(-32.7,41.8),q,dx,dy,t*6.8,.021)
        +wave(vec2f(51.2,75.3),q,dx,dy,t*8.7,.013)
        +wave(vec2f(-98.7,76.3),q,dx,dy,t*10.2,.012);
    var bubbles=0.;
    if foam>.008 {
        let px=max(length(dx),length(dy));
        let coarse=foam_noise(q*vec2f(9.,5.));
        let streak=foam_noise(q*vec2f(32.,14.)+coarse*1.8);
        let grain=foam_noise(q*81.+streak);
        let detail=mix(grain,.5,smoothstep(.006,.024,px));
        bubbles=.38*coarse+.36*mix(streak,.5,smoothstep(.02,.075,px))+.26*detail;
    }
    return vec3f(ripples,bubbles);
}

// March in world metres through the opaque, pre-water image. Reject the
// bed, silhouettes with discontinuous depth and samples near the frame edge.
fn water_reflection(p:vec3f,ray:vec3f,rough:f32)->vec3f {
    let env=reflected_environment(p,ray,rough);
    let origin=frame.clip*vec4f(p,1.);
    let direction=frame.clip*vec4f(ray,0.);
    var lo=.014;
    for (var i=1; i<=14; i++) {
        var hi=.049*f32(i*i)+.055*f32(i);
        let probe=origin+direction*hi;
        let uv=lake_uv(probe);
        if probe.w<.05 || edge_fade(uv)==0. { break; }
        let depth=textureLoad(lake_bed,vec2i(uv*frame.viewport.zw),0).w;
        if depth>0. && depth<probe.w {
            for (var j=0;j<5;j++) {
                let mid=.5*(lo+hi);
                let q=origin+direction*mid;
                let d=textureLoad(lake_bed,vec2i(lake_uv(q)*frame.viewport.zw),0).w;
                if d>0. && d<=q.w {hi=mid;} else {lo=mid;}
            }
            let h=origin+direction*hi;
            let coord=lake_uv(h);
            let tap=textureSampleLevel(lake_bed,linear_sampler,coord,0.);
            let at=p+ray*hi;
            let tol=.035+.012*h.w;
            let above=at.y-surface_height(at.xz);
            let valid=edge_fade(coord)*(1.-smoothstep(tol,tol*3.,abs(tap.w-h.w)))
                *smoothstep(-.025,.04,above)*(1.-smoothstep(7.,10.3,hi));
            return mix(env,tap.rgb,valid);
        }
        lo=hi;
    }
    return env;
}

@fragment fn river_surface(v:RiverVertex)->LakePixel {
    let p=v.world;
    let xy=vec2i(v.position.xy);
    let uv=v.position.xy*frame.viewport.xy;
    let depth=1./v.position.w;
    let path=p-frame.eye.xyz;
    let eye=-normalize(path);
    let base=textureLoad(lake_bed,xy,0);
    let bed_point=frame.eye.xyz+path*(base.w/depth);
    let below=max(0.,water_level(bed_point.xz)-bed_point.y);
    let thickness=select(below,3.,base.w==0.);
    let dx=dpdx(v.local);
    let dy=dpdy(v.local);
    let normal=cross(dpdy(p),dpdx(p));
    let up=normalize(select(-normal,normal,normal.y>=0.));
    let speed=length(v.velocity);
    let t=frame.lake.w;
    let chop=saturate(v.masks.y*.85+.23*smoothstep(.15,1.8,speed));
    let contact=1.-smoothstep(.02,.24,thickness);
    let source=saturate(v.masks.x*.96+contact*chop*.21+.035*v.masks.z);
    let phase=fract(t*.94+.17*sin(dot(v.local,vec2f(1.27,.77))));
    let a=current_detail(v.local-v.velocity*((phase-.5)/.94),dx,dy,t,chop,source);
    let b=current_detail(v.local-v.velocity*((fract(phase+.5)-.5)/.94),dx,dy,t,chop,source);
    let flow=mix(b,a,smoothstep(0.,1.,1.-abs(phase*2.-1.)));
    let planar=frame.river.w*smoothstep(.02,2.6,v.local.y);
    var ripple=flow.xy*(.23+1.37*chop)*smoothstep(0.,.09,thickness);
    // Keep the mirror's W07 displacement bound wherever it is sampled.
    let capped=ripple*min(1.,.046/max(.0001,length(ripple)));
    ripple=mix(ripple,capped,smoothstep(-1.,.02,v.local.y));
    let axes=frame.lake_axes;
    let tilt=normalize(axes.xy)*ripple.x+normalize(axes.zw)*ripple.y;
    let n=normalize(up-vec3f(tilt.x,0.,tilt.y));
    let incidence=saturate(dot(eye,n));
    let f=lake_fresnel(incidence);
    let reflected=reflect(-eye,n);
    var mirror=vec3f(0.);
    var mirror_z=depth;
    if planar<1. {mirror=water_reflection(p,reflected,.07+chop*.16);}
    if planar>0. {
        mirror_z=textureLoad(lake_mirror,xy,0).w;
        let reach=max(0.,mirror_z-depth)*length(path)/depth;
        let hit=p+reflect(reflected,vec3f(0.,1.,0.))*reach;
        let lookup=lake_uv(frame.clip*vec4f(hit,1.));
        let sample_uv=mix(uv,lookup,edge_fade(lookup));
        let flat=textureSampleLevel(lake_mirror,linear_sampler,
            clamp(sample_uv,.5*frame.viewport.xy,1.-.5*frame.viewport.xy),0.).rgb;
        mirror=mix(mirror,flat,planar);
    }

    let sun=frame.sunlight.xyz;
    let nl=max(0.,dot(n,sun));
    let light=sunlight()*cloud_sun(p)*visibility(p,up,max(0.,dot(sun,up)),v.position.xy);
    let ray=refract(-eye,n,1./1.333);
    let bed=refracted_bed(p,ray,vec4f(base.rgb,thickness));
    let optical=bed.w*(1./max(.1,-ray.y)+.73/sqrt(.437+.563*sun.y*sun.y));
    let transmit=exp(-vec3f(1.03,.452,.315)*optical);
    let scattered=vec3f(.012,.085,.091)*(.36*frame.sunlight.w+light*nl*.45);
    let h=normalize(eye+sun+vec3f(.0000001));
    let nh=saturate(dot(n,h));
    let a2=.000033+.0014*chop*chop+.0002*smoothstep(8.,30.,depth);
    let d=1.-nh*nh*(1.-a2);
    let spec=lake_fresnel(saturate(dot(h,eye)))*a2/(4.*PI*d*d*max(.04,incidence));
    let glint=light*min(spec,9.)*smoothstep(.0,.06,nl)+water_local_glint(p,n,eye,a2,incidence,9.);
    let foam=saturate(source*smoothstep(.63-source*.205,.83-source*.16,flow.z)*1.23)
        *smoothstep(.0,.023,thickness);
    let froth=vec3f(.81,.91,.93)*(.178*frame.sunlight.w+light*nl/PI);
    let air=air_light(p,v.position.xy,vec3f(0.),0.);
    let bed_weight=(1.-foam)*(1.-f)*transmit;
    let surface=mix(mirror*f+glint+scattered*(1.-transmit)*(1.-f),froth,foam);
    let color=surface*air.a+air.rgb*(1.-bed_weight)+bed.rgb*bed_weight;
    let motion=p+path*max(0.,mirror_z/depth-1.)*smoothstep(.13,.64,f)*planar*(1.-foam);
    let prev=lake_uv(frame.previous_clip*vec4f(motion,1.));
    return LakePixel(vec4f(color,depth),uv-prev);
}
