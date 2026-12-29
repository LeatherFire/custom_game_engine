@group(2) @binding(7) var clouds:texture_2d<f32>;
// Both the deferred and translucent paths use the same lights and BRDF.
@group(2) @binding(0) var atlas: texture_depth_2d_array;
@group(2) @binding(1) var compare: sampler_comparison;
@group(2) @binding(2) var sky: texture_2d<f32>;
@group(2) @binding(3) var linear_sampler: sampler;
@group(2) @binding(4) var panorama: texture_2d<f32>;
@group(2) @binding(8) var<storage,read> cached_ao:array<vec4f>;

// Match the light azimuth. Compress the elevation shift towards the horizon
// so a change of sun elevation doesn't lift the landscape off the ground.
fn radiance(dir:vec3f,level:f32)->vec3f {
    let azimuth=atan2(dir.x,dir.z+.0000001)/(2.*PI);
    let elevation=asin(clamp(dir.y,-1.,1.))/PI;
    let offset=frame.panorama.y*smoothstep(.0,.2,elevation);
    let uv=vec2f(azimuth+frame.panorama.x,.5-elevation+offset);
    let color=textureSampleLevel(panorama,linear_sampler,uv,level).rgb;
    return color*frame.sunlight.w*smoothstep(-.10,.33,frame.sunlight.y);
}

fn atmosphere_color(dir:vec3f) -> vec3f {
    let uv=vec2f(atan2(dir.x,dir.z+.0000001)/(2.*PI)+.5,1.-asin(clamp(dir.y,0.,1.))*2./PI);
    return textureSampleLevel(sky,linear_sampler,uv,0.).rgb;
}
// The physical single-scattering LUT supplies the clear sky. Warm the
// lower atmosphere at grazing sun angles and keep the zenith cooler.
fn celestial(dir:vec3f,rough:f32)->vec4f {
    let s=frame.sunlight.xyz;
    let elevation=max(dir.y,0.);
    let mu=clamp(dot(s,dir),-1.,1.);
    let day=smoothstep(.01,.38,s.y);
    let twilight=smoothstep(-.16,.04,s.y);
    let glow=pow(max(0.,mu),6.);
    let air=atmosphere_color(dir);
    let zenith=vec3f(.053,.18,.565);
    let horizon=vec3f(.73,.96,1.29);
    var clear=mix(horizon,zenith,1.-exp(-4.6*elevation))*frame.sunlight.w;
    clear=mix(clear,air*vec3f(.9,1.,1.06),.39);
    let dusk_high=vec3f(.04,.069,.21);
    let dusk_low=mix(vec3f(.35,.16,.18),vec3f(1.72,.48,.135),glow);
    let dusk=mix(dusk_high,dusk_low,exp(-5.4*elevation));
    clear=mix(.24*air+twilight*dusk*frame.sunlight.w,clear,day);
    let aureole=.007/(1.008-mu)+.018*pow(max(0.,mu),14.);
    clear+=aureole*mix(vec3f(1.,.4,.116),vec3f(1.,.9,.74),day)*frame.sunlight.w*twilight;
    let level=clamp(log2(1.+330.*rough*rough),0.,6.);
    let layer=cloud_light(dir,level);
    return vec4f(clear*layer.a+layer.rgb,layer.a);
}

fn background(dir:vec3f) -> vec3f {
    if frame.weather.w>0. {return celestial(dir,0.).rgb;}
    let horizon=smoothstep(-.035,.10,dir.y);
    let detail=radiance(dir,0.);
    return mix(atmosphere_color(dir),detail, .24+.44*horizon);
}
fn sunlight() -> vec3f {
    return solar_flux(frame.sunlight);
}
fn environment(d:vec3f, r:f32) -> vec3f {
    let width=.05+r*r*.7;
    // Both blends below select the dynamic sky exactly in this range.
    if frame.weather.w>0. && r<=.31 && d.y>=width {return celestial(d,r).rgb;}
    let incoming=radiance(d,6.*pow(r,1./1.45));
    let ground=frame.ground.w>= -9000.;
    let floor_light=frame.ground.rgb*(sunlight()*max(0.,frame.sunlight.y)/PI+vec3f(.15,.2,.29)*frame.sunlight.w);
    let lower=select(incoming,floor_light,ground);
    if d.y<=-width {return lower;}
    let upper=atmosphere_color(normalize(vec3f(d.x+.00001,max(.0,d.y)+.07*r,d.z)));
    var sky_light=mix(upper,incoming,.83);
    if frame.weather.w>0. {
        // Above this roughness the cloud weight is zero, including the
        // diffuse lobe on every material.
        sky_light=mix(upper,incoming,.62);
        if r<.88 {
            sky_light=mix(celestial(d,r).rgb,sky_light,smoothstep(.31,.88,r));
        }
    }
    return mix(lower,sky_light,smoothstep(-width,width,d.y));
}
// Golden-angle offsets sqrt(i+.5) * (cos, sin)(i * 2.39996323).
// Rotate this unit pattern once per filter. Each kernel keeps its tap count.
const DISK=array<vec2f,20>(
    vec2f(0.70710678,0.00000000), vec2f(-0.90308875,0.82730327),
    vec2f(0.13823221,-1.57508471), vec2f(1.13828488,1.48469106),
    vec2f(-2.08889275,-0.36949572), vec2f(1.97878157,-1.25873886),
    vec2f(-0.66186371,2.46210000), vec2f(-1.26224587,-2.43037762),
    vec2f(2.73856864,1.00012088), vec2f(-2.84902435,1.17603583),
    vec2f(1.37341800,-2.93491448), vec2f(1.01492095,3.23572796),
    vec2f(-3.05898356,-1.77274351), vec2f(3.58853594,-0.78892955),
    vec2f(-2.19002763,3.11508892), vec2f(-0.50594708,-3.90435879),
    vec2f(3.10601889,2.61775603), vec2f(-4.17972782,0.17284485),
    vec2f(3.04879061,-3.03395383), vec2f(-0.20397593,4.41116695),
);
fn rotation(phase:f32)->mat2x2f {
    let v=vec2f(cos(phase),sin(phase));
    return mat2x2f(v,vec2f(-v.y,v.x));
}
// Reproject the receiver with the same projection jitter. Even a static
// road has large motion under a moving camera. In that case colour history
// cannot integrate a new random rotation on each frame. Keep the spatially
// stratified disk, but limit how far its taps can turn between frames.
fn filter_history(p:vec3f,pixel:vec2f)->f32 {
    if frame.shadow_shift.w==0. { return 1.; }
    let prev=frame.previous_clip*vec4f(p,1.);
    let px=(prev.xy/max(.0001,prev.w)*vec2f(.5,-.5)+.5)*frame.viewport.zw;
    return 1.-smoothstep(.75,4.,length(px-pixel));
}
// When the fast receiver has little history, sample its tangent plane
// at the pixel centre. The G-buffer, geometry jitter, and kernel counts
// are untouched. Protect grazing views and keep the shift local.
fn shadow_receiver(p:vec3f,n:vec3f,history:f32)->vec3f {
    if history==1. {return p;}
    let shift=frame.shadow_shift.xyz*((frame.clip*vec4f(p,1.)).w*(1.-history));
    let ray=(p-frame.eye.xyz)+shift;
    let denom=dot(ray,n);
    if abs(denom)<.06*length(ray){return p;}
    let offset=shift-ray*(dot(shift,n)/denom);
    return p+offset*min(1.,.03/max(1e-6,length(offset)));
}
// Cascades are texel-snapped in light space. Depth spans 320 metres.
fn visibility(p:vec3f,n:vec3f,ndotl:f32, pixel:vec2f) -> f32 {
    if frame.sunlight.w==0. {return 0.;}
    let history=filter_history(p,pixel);
    let receiver=shadow_receiver(p,n,history);
    var level=0;
    var sc=vec3f(0.);
    for(var c=0;c<3;c++){
        let offset=array<f32,3>(.003,.011,.04)[c];
        sc=(frame.shadows[c]*vec4f(receiver+n*offset*(1.-ndotl),1.)).xyz;
        level=c;
        if max(abs(sc.x),abs(sc.y))<.96 {break;}
    }
    let uv=sc.xy*vec2f(.5,-.5)+.5;
    if any(uv<vec2f(0.)) || any(uv>vec2f(1.)){return 1.;}
    // Permute all 32 frame phases so the TAA history does not accumulate
    // the same edge pattern every frame.
    let phase=fract(52.982*fract(dot(pixel,vec2f(.06711056,.00583715)))
        +fract(frame.panorama.z*(13./32.))*history)*2.*PI;
    let res=f32(textureDimensions(atlas).x);
    let z=sc.z-(.001+.003*(1.-ndotl))*array<f32,3>(1.,4.,18.)[level]/320.;
    let spin=rotation(phase);
    var radius=1.6;
    var taps=8;
    var slope=vec2f(0.);
    if level==0 {
        // Orthographic near cascade spans 10 m in XY and 320 m in depth.
        // Project the receiver tangent plane into UV space (V points down).
        // A constant reference across a wide disk counts a sloping receiver
        // as its own blocker. Limit extrapolation on grazing surfaces.
        let plane=(frame.shadows[0]*vec4f(n,0.)).xy;
        slope=plane*vec2f(1.,-1.)*(50./320.)/max(.16,ndotl);
        var separation=0.;
        var count=0.;
        let search=spin*(22./sqrt(12.)/res);
        // Issue four independent depth reads before applying the blocker
        // test. Keep the original disk, slope bias, threshold and sum order.
        for(var i=0;i<12;i+=4){
            let a=search*DISK[i];
            let b=search*DISK[i+1];
            let c=search*DISK[i+2];
            let d=search*DISK[i+3];
            let depths=vec4f(
                textureLoad(atlas,vec2i((uv+a)*res),level,0),
                textureLoad(atlas,vec2i((uv+b)*res),level,0),
                textureLoad(atlas,vec2i((uv+c)*res),level,0),
                textureLoad(atlas,vec2i((uv+d)*res),level,0));
            let gaps=z+vec4f(dot(slope,a),dot(slope,b),dot(slope,c),dot(slope,d))-depths;
            let blocker=gaps>vec4f(.000008);
            let g=select(vec4f(0.),gaps,blocker);
            separation=separation+g.x+g.y+g.z+g.w;
            count+=dot(select(vec4f(0.),vec4f(1.),blocker),vec4f(1.));
        }
        radius=clamp((separation/max(1.,count))*320.*.032*res/10.,1.1,22.);
        // A contact-sized footprint needs only eight bilinear comparisons.
        // Still test the centre region when the wide search misses a thin edge.
        if radius>1.6 {taps=20;}
    }
    var result=0.;
    let kernel=spin*(radius/(sqrt(f32(taps))*res));
    // Both kernels (8 and 20) cover whole groups of four. Each comparison
    // still uses its own bilinear footprint and receiver depth.
    for(var i=0;i<taps;i+=4){
        let a=kernel*DISK[i];
        let b=kernel*DISK[i+1];
        let c=kernel*DISK[i+2];
        let d=kernel*DISK[i+3];
        let p0=textureSampleCompareLevel(atlas,compare,uv+a,level,z+dot(slope,a));
        let p1=textureSampleCompareLevel(atlas,compare,uv+b,level,z+dot(slope,b));
        let p2=textureSampleCompareLevel(atlas,compare,uv+c,level,z+dot(slope,c));
        let p3=textureSampleCompareLevel(atlas,compare,uv+d,level,z+dot(slope,d));
        result=result+p0+p1+p2+p3;
    }
    return result/f32(taps);
}
// Every entry bounds a whole 32 x 32 tile plus all possible tap positions.
// A zeroed entry falls through to the full filters on a changed map.
fn ao_limits(uv:vec2f)->vec4f {
    let xy=clamp(vec2u(uv*64.),vec2u(0u),vec2u(63u));
    return cached_ao[xy.x+xy.y*64u];
}
// World-space contact approximation. A floor-facing depth layer captures
// the underside of all meshes, including occluders outside the camera.
// Overlap three footprints so contact stays narrow under a small object
// while larger clearances shade a wider, softer region.
fn floor_visibility(p:vec3f,pixel:vec2f) -> f32 {
    let projected=frame.shadows[3]*vec4f(p.x,frame.ground.w,p.z,1.);
    let q=projected.xy;
    if max(abs(q.x),abs(q.y))>=1. {return 1.;}
    let uv=q*vec2f(.5,-.5)+.5;
    // A minimum of one means every tap reads clear depth. The second
    // bound covers just the first ten taps (the two smaller disks).
    let bounds=ao_limits(uv);
    if bounds.x>=1. {return 1.;}
    let size=f32(textureDimensions(atlas).x);
    let angle=fract(dot(pixel,vec2f(.7548777,.5698403))+frame.panorama.z*(19./32.));
    let spin=rotation(angle*2.*PI);
    var occ=0.;
    for(var i=select(0,10,bounds.y>=1.);i<16;i++){
        let near=i<4;
        let radius=select(select(.56,.145,i<10),.036,near);
        let tap=select(select(i-10,i-4,i<10),i,near);
        let offset=(spin*DISK[tap])*(radius*select(1./sqrt(6.),.5,near));
        let texel=clamp(vec2i((uv+offset/16.)*size),vec2i(0),vec2i(i32(size)-1));
        let depth=textureLoad(atlas,texel,3,0);
        // Measure relative to the actual floor plane, not the near clip.
        let clearance=max(0.,(depth-projected.z)*4.);
        occ+=select(exp(-clearance*1.18/radius),0.,depth>=1.);
    }
    return 1.-.96*occ/16.*smoothstep(0.,.08,1.-max(abs(q.x),abs(q.y)));
}
fn sky_visibility(p:vec3f,n:vec3f,pixel:vec2f) -> f32 {
    const SKY_TAPS=6;
    let q=(frame.shadows[3]*vec4f(p,1.)).xyz;
    let edge=max(abs(q.x),abs(q.y));
    if edge>=1. || q.z<=0. || q.z>=1. {return 1.;}
    let uv=q.xy*vec2f(.5,-.5)+.5;
    // All six depth offsets (.12 + .38 * |delta|) / 100 are strictly
    // between .003 and .011. Only bypass comparisons if all agree.
    let bounds=ao_limits(uv).zw;
    if bounds.x>0. && q.z-.003<bounds.x {return 1.;}
    if bounds.y>0. && q.z-.011>bounds.y {return 1.-.59*(1.-smoothstep(.78,1.,edge));}
    let phase=fract(dot(pixel,vec2f(.7548777,.5698403))
        +fract(frame.panorama.z*.618034)*filter_history(p,pixel))*2.*PI;
    var occ=0.;
    let kernel=rotation(phase)*(2.45/sqrt(f32(SKY_TAPS)));
    for(var i=0;i<SKY_TAPS;i++){
        let delta=kernel*DISK[i];
        // Offset along the normal to avoid treating the receiver as a blocker.
        let pos=uv+(delta+vec2f(-n.x,-n.z)*.25)/48.;
        let z=q.z-(.12+length(delta)*.38)/100.;
        occ+=1.-textureSampleCompareLevel(atlas,compare,pos,3,z);
    }
    return 1.-.59*(occ/f32(SKY_TAPS))*(1.-smoothstep(.78,1.,edge));
}
fn fresnel(f0:vec3f,cosine:f32)->vec3f{
    return f0+(1.-f0)*pow(1.-saturate(cosine),5.);
}
// Continue the near blend at 30 m with the same value and slope. Fading
// to a live cloud image by 110 m used to hide every distant silhouette.
// Use clear-air scattering over land, merging with the actual background
// only as we approach the 500 m camera limit.
fn distant_air(nearby:vec4f, dir:vec3f, dist:f32, edge:f32) -> vec4f {
    // Keep the silhouettes and their reflections in the same marine air.
    if abs(frame.sea.z)>1.5 {
        if dist<=48. {return nearby;}
        let mist=background(dir);
        let transmission=exp(-.00059*(dist-48.));
        let far=mix(vec4f(mist,0.),nearby,transmission);
        return mix(far,vec4f(mist,0.),smoothstep(385.,495.,dist));
    }
    if dist<=18. {return nearby;}
    if dist<=30. {
        return mix(nearby,vec4f(background(dir),0.),smoothstep(18.,110.,dist));
    }
    let t=12./92.;
    let initial=t*t*(3.-2.*t);
    let slope=(6.*t*(1.-t)/92.)/(1.-initial);
    let d=dist-30.;
    var far=smoothstep(350.,490.,dist);
    // Only distant, grazing views of a broad procedural floor fade earlier.
    // Keep real silhouettes, small platforms and nearby edges intact.
    if edge>0. {
        let shallow=1.-smoothstep(.08,.20,abs(dir.y));
        far=mix(far,1.,edge*shallow*smoothstep(30.,68.,dist));
    }
    let trans=(1.-initial)*exp(-slope*d/(1.+.002*d))*(1.-far);
    let clear=smoothstep(30.,60.,dist)*(1.-far);
    var haze=atmosphere_color(dir);
    if clear<1. {haze=mix(background(dir),haze,clear);}
    return mix(vec4f(haze,0.),nearby,trans);
}

// Sample the existing shadow atlas along the viewing ray. This is only
// in-scattering: it does not change the surface shadowing or indirect light.
fn simple_air(p:vec3f, pixel:vec2f, surface:vec3f, edge:f32) -> vec4f {
    const AIR_STEPS=8;
    var origin=frame.eye.xyz;
    // A negative canopy flag denotes the planar capture. Its virtual
    // eye sits underground. The real eye-to-water leg is integrated later.
    if frame.eye.w<0. {
        let start=(frame.lake.y-origin.y)/max(.0001,p.y-origin.y);
        origin=mix(origin,p,min(.9999,start));
    }
    let path=p-origin;
    let dist=length(path);
    let dir=path/max(dist,.0001);
    let mu=dot(frame.sunlight.xyz,dir);
    // Clear-air documents keep the real sky, shadows and reflections.
    // Only soften the clipping horizon and procedural ground boundary.
    if frame.weather.z<0. {
        var fade=smoothstep(350.,490.,dist);
        if edge>0. {
            let shallow=1.-smoothstep(.08,.20,abs(dir.y));
            fade=mix(fade,1.,edge*shallow*smoothstep(30.,68.,dist));
        }
        if fade<=0. {return vec4f(surface,1.);}
        return mix(vec4f(surface,1.),vec4f(background(dir),0.),fade);
    }
    let step_size=min(55.,dist)/f32(AIR_STEPS);
    let jitter=fract(dot(pixel,vec2f(.754877666,.56984029))+frame.panorama.z*.61803398875);
    var column=0.;
    var lit=0.;
    for(var i=0;i<AIR_STEPS;i++){
        let pos=origin+dir*((f32(i)+jitter)*step_size);
        let density=exp(-.12*max(0.,pos.y+frame.phase.w));
        column+=density;
        if frame.sunlight.w!=0. {
            var cascade=1;
            var q=(frame.shadows[1]*vec4f(pos,1.)).xyz;
            if max(abs(q.x),abs(q.y))>.98{
                cascade=2;
                q=(frame.shadows[2]*vec4f(pos,1.)).xyz;
            }
            let visible=textureSampleCompareLevel(atlas,compare,q.xy*vec2f(.5,-.5)+.5,cascade,q.z-.00004);
            lit+=visible*density;
        }
    }
    let forward=.11/pow(max(.06,1.35-1.29*mu),1.25);
    let in_scatter=step_size*(.00025*column*atmosphere_color(dir)+.00095*lit*sunlight()*(forward+.038));
    let trans=exp(-column*step_size*.0026);
    let nearby=vec4f(trans*surface+in_scatter,trans);
    return distant_air(nearby,dir,dist,edge);
}

struct SurfaceLight {
    color:vec3f,
    // Only this energy can be occluded in screen space. Alpha estimates
    // the share of the base reflection within the ambient term.
    ambient:vec4f,
}
// The local cubemap stores premultiplied light and coverage. A fully
// covered ray needs neither a sky lookup nor a floor shadow filter.
fn reflected_environment(p:vec3f,d:vec3f,r:f32)->vec3f {
    let local=local_reflection(p,d,r);
    if local.a==1. {return local.rgb;}
    return environment(d,r)*(1.-local.a)+local.rgb;
}

fn surface_reflection(p:vec3f,spec_dir:vec3f,rough:f32,pixel:vec2f,l:vec3f)->vec3f {
    let local=local_reflection(p,spec_dir,rough);
    if local.a==1. {return local.rgb;}
    var spec_env=environment(spec_dir,rough);
    // The analytic sky fallback has no local occlusion. Use the actual
    // sun map when a glossy reflection hits the floor outside the screen.
    if spec_dir.y<0. && p.y>frame.ground.w+.001 && frame.ground.w> -9000. && rough<.58 {
        let t=(frame.ground.w-p.y)/spec_dir.y;
        let weight=smoothstep(0.,.34,-spec_dir.y)*(1.-smoothstep(.22,.58,rough))*(1.-smoothstep(7.,15.,t));
        // Keep the original fades. Only a zero coefficient removes a term.
        if !SKIP_ZERO_FLOOR || weight>0. {
            let floor_pos=p+spec_dir*t;
            let light_uv=(frame.shadows[0]*vec4f(floor_pos,1.)).xyz;
            let influence=.78*(1.-smoothstep(.68,.99,max(abs(light_uv.x),abs(light_uv.y))));
            var shadow=1.;
            if frame.sunlight.w!=0. && (!SKIP_ZERO_FLOOR || influence>0.) {
                let angle=fract(dot(pixel,vec2f(.754877,.56984)))*2.*PI;
                let spread=clamp(rough*rough*3.2*t,.02,.94);
                let kernel=rotation(angle)*(spread*.25);
                var sum=0.;
                for(var i=0;i<16;i++){
                    let o=kernel*DISK[i];
                    let position=floor_pos+vec3f(o.x,0.,o.y);
                    let q=(frame.shadows[0]*vec4f(position,1.)).xyz;
                    sum+=textureSampleCompareLevel(atlas,compare,q.xy*vec2f(.5,-.5)+.5,0,q.z-.00004);
                }
                shadow=mix(1.,sum/16.,influence);
            }
            let floor_light=frame.ground.rgb*(sunlight()*max(0.,l.y)*shadow*cloud_sun(floor_pos)/PI+vec3f(.13,.17,.25)*frame.sunlight.w);
            spec_env=mix(spec_env,floor_light,weight);
        }
    }
    return spec_env*(1.-local.a)+local.rgb;
}

// Approximate a thin pigmented sheet. Preserve the texture's own hue
// and reserve energy for the reflected side, even on pale cutouts.
fn leaf_transmittance(albedo:vec3f)->vec3f {
    let high=max(albedo.r,max(albedo.g,albedo.b));
    let low=min(albedo.r,min(albedo.g,albedo.b));
    let pigment=smoothstep(.12,.55,(high-low)/max(high,.025));
    let budget=clamp(.96-albedo,vec3f(0.),vec3f(.32));
    return min(budget,albedo*mix(.38,.95,pigment));
}

// Approximate caustic folds on the actual illuminated bed. Project toward
// the refracted sun so the pattern slides with the light, never the camera.
fn shallow_caustics(p:vec3f, sun_dir:vec3f)->f32 {
    if frame.sea.z>0. && p.y-frame.lake.y>1.1 {return 1.;}
    let depth=surface_height(p.xz)-p.y;
    if depth<=0. || depth>=1.9 || frame.lake.w<0. || (frame.sea.z==0. && !inside_lake(p)) {return 1.;}
    let incoming=refract(-sun_dir,vec3f(0.,1.,0.),1./1.333);
    let q=(p.xz+frame.phase.xz-incoming.xz*(depth/max(.1,-incoming.y)))*12.;
    let t=frame.lake.w;
    let cell=q+1.23*sin(q.yx*1.3+vec2f(t*1.7,t*1.2))+.75*cos(q*.72-t*1.5);
    let a=sin(cell.x+.27*cell.y+t*.78)+cos(cell.y*1.21-t*.82);
    let b=sin(cell.y-.48*cell.x-t)+cos(cell.x*1.14+t*.63);
    let folds=exp(-9.*a*a)+exp(-12.*b*b);
    let strength=smoothstep(.0,.2,depth)*(1.-smoothstep(.6,1.9,depth))
        *(1.-smoothstep(6.,20.,distance(p,frame.eye.xyz)));
    return 1.+strength*(1.22*folds-.42);
}
fn diffuse_light(p:vec3f,n:vec3f,ao:f32,metal:f32)->vec3f {
    let diffuse_sky=environment(normalize(n+vec3f(.001,.43,0.)),.98);
    let irradiance=mix(diffuse_sky,radiance(n,7.),.56);
    let ambient_sky=mix(irradiance,vec3f(dot(irradiance,vec3f(.21,.72,.07))),.19)*.64;
    var ambient_diffuse=ambient_sky*ao;
    let influence=field_weight(p);
    if influence>0. && metal<.995 {
        let local=probe_light(p,n);
        let sky_term=ambient_sky*ao*mix(1.,local.a,.82);
        let indirect=local.rgb*mix(.55,1.,ao);
        ambient_diffuse=mix(ambient_diffuse,sky_term+indirect,influence);
    }
    return ambient_diffuse;
}

fn shade_surface(p:vec3f,base:vec4f,nr:vec4f,packed_em:vec4f,packed_coat:vec2f,pixel:vec2f,
                 dielectric:f32, transmitted:vec4f)->SurfaceLight {
    let layer=packed_em.a<0.;
    let mapped=packed_em.a>=3.;
    var em=select(packed_em,vec4f(0.,0.,0.,packed_coat.y),layer);
    if mapped {em=vec4f(0.,0.,0.,packed_em.a-3.);}
    let coat=select(packed_coat,vec2f(0.),layer);
    let fraction=select(0.,packed_coat.x,layer);
    let path=max(0.,-packed_em.a-.0009765625);
    let n=normalize(nr.xyz);
    let thin=coat.x==0. && coat.y==1.;
    let v=normalize(frame.eye.xyz-p);
    let l=frame.sunlight.xyz;
    let half_sum=v+l;
    let h=half_sum*inverseSqrt(max(dot(half_sum,half_sum),1e-8));
    let nv=max(.001,dot(n,v));
    let cosine=dot(n,l);
    let nl=max(0.,cosine);
    let through=select(0.,saturate(-cosine),thin || layer);
    let nh=max(0.,dot(n,h));
    let rough=nr.w;
    let a2=pow(max(.075,rough),4.);
    let d=min(nh*nh,1.)*(a2-1.)+1.;
    let distribution=a2/(PI*d*d);
    let smith=.5/max(.0001,nl*sqrt(nv*nv*(1.-a2)+a2)+nv*sqrt(nl*nl*(1.-a2)+a2));
    let f0=mix(vec3f(select(dielectric,.021,thin)),base.rgb,base.a);
    let f=fresnel(f0,dot(v,h));
    let diffuse=base.rgb*(1.-base.a)*(1.-transmitted.a)*(1.-fraction);
    let back=select(vec3f(0.),packed_em.rgb*(1.-base.a)*(1.-transmitted.a),layer);
    var leaf=vec3f(0.);
    var sheen=1.;
    if thin {
        leaf=leaf_transmittance(diffuse);
        // A perturbed normal on a two-sided cutout can point behind the
        // observer. Fade the waxy reflection as it turns away.
        sheen=smoothstep(.0,.36,nv);
    }
    var direct=vec3f(0.);
    var direct_visibility=0.;
    // Front and back faces can share a single shadow filter on a leaf.
    if frame.sunlight.w!=0. && nl+through>0. {
        let point=select(p,p-n*path,through>0.);
        direct_visibility=visibility(point,select(n,-n,through>0.),nl+through,pixel)*cloud_sun(p);
        direct=((1.-f)*diffuse/PI+distribution*smith*f*sheen)*sunlight()*nl*direct_visibility;
        if layer && through>0. {
            direct+=back*(1.-fresnel(f0,nv))*sunlight()*(through*direct_visibility/PI);
        }
        if any(frame.lake_axes!=vec4f(0.)) {
            direct*=shallow_caustics(p,l);
        }
    }
    var coat_local=vec3f(0.);
    var leaf_local=vec3f(0.);
    let light_count=local_lights.count.x;
    for(var li=0u;li<light_count;li++){
        let source=local_lights.items[li];
        var hit=eval_local_light(source,p);
        if all(hit.radiance==vec3f(0.)) {continue;}
        let ll=hit.dir;
        let cos_l=dot(n,ll);
        let l_nl=max(0.,cos_l);
        let l_through=select(0.,saturate(-cos_l),thin || layer);
        if l_nl+l_through<=0. {continue;}
        if source.cone_pad.y>0. {
            hit.radiance*=local_visibility(source,p,n,hit.dir,atlas,compare);
        }
        if l_nl>0. {
            let hs=v+ll;
            let lh=hs*inverseSqrt(max(dot(hs,hs),1e-8));
            let l_nh=max(0.,dot(n,lh));
            let ld=min(l_nh*l_nh,1.)*(a2-1.)+1.;
            let l_dist=a2/(PI*ld*ld);
            let l_smith=.5/max(.0001,l_nl*sqrt(nv*nv*(1.-a2)+a2)+nv*sqrt(l_nl*l_nl*(1.-a2)+a2));
            let lf=fresnel(f0,dot(v,lh));
            direct+=((1.-lf)*diffuse/PI+l_dist*l_smith*lf*sheen)*hit.radiance*l_nl;
            if coat.x>0. {
                let rc=max(coat.y,.085);
                let a4=pow(rc,4.);
                let den=(a4-1.)*saturate(l_nh*l_nh)+1.;
                let c_spec=a4/(PI*den*den);
                let c_mask=.5/max(.0001,l_nl*sqrt(nv*nv*(1.-a4)+a4)+nv*sqrt(l_nl*l_nl*(1.-a4)+a4));
                let c_f=coat.x*(.04+.96*pow(1.-saturate(dot(v,lh)),5.));
                coat_local+=c_f*c_spec*c_mask*l_nl*hit.radiance;
            }
        }
        if layer && l_through>0. {
            direct+=back*(1.-fresnel(f0,nv))*hit.radiance*(l_through/PI);
        } else if thin && l_through>0. {
            let fwd=saturate(dot(-v,ll));
            let f2=fwd*fwd;
            let phase=(.48+1.56*f2*f2)/PI;
            leaf_local+=leaf*hit.radiance*(phase*l_through);
        }
    }
    let reflection=reflect(-v,n);
    // Approximate the diffuse cosine lobe and the specular lobe separately.
    let spec_dir=normalize(mix(reflection,n,rough*rough*.62));
    let spec_env=surface_reflection(p,spec_dir,rough,pixel,l);
    let grazing=f0+(max(vec3f(1.-rough),f0)-f0)*pow(1.-saturate(nv),5.);
    var ao=1.;
    let height=p.y-frame.ground.w;
    if frame.ground.w< -9000. {
        ao=sky_visibility(p,n,pixel);
    } else if abs(height)<.004 && n.y>.95 {
        ao=floor_visibility(p,pixel);
    } else if height>=0. && height<1.5 {
        ao=1.-.70*exp(-height*7.)*(1.-saturate(n.y));
    }
    // A fully transmissive dielectric or pure metal has no diffuse lobe.
    // Skip the sky and probe fetches without changing its specular response.
    var ambient_diffuse=vec3f(0.);
    if mapped {
        ambient_diffuse=packed_em.rgb;
    } else if base.a<1. && transmitted.a<1. {
        ambient_diffuse=diffuse_light(p,n,ao,base.a);
    }
    let reflected=ao*spec_env*grazing*(1.-rough*.65)*mix(.47,1.,sheen);
    let diffuse_back=leaf*(.16+.48*saturate(-n.y));
    var indirect=(diffuse*(1.-grazing)+diffuse_back)*ambient_diffuse+reflected;
    if layer && any(back>vec3f(0.)) {
        indirect+=back*(1.-grazing)*diffuse_light(p-n*path,-n,ao,base.a);
    }
    let occlusion=min(1.,em.a);
    var ambient=indirect*occlusion;
    let contact=select(mix(.52,1.,ao),1.,frame.ground.w< -9000.);
    // Transmission replaces only the diffuse lobe. A polished surface
    // retains its reflected light even when all its diffuse light passes through.
    let through_glass=transmitted.rgb*transmitted.a*base.rgb*(1.-base.a)*(1.-grazing);
    var result=direct*contact+ambient+em.rgb+through_glass;
    if coat.x>0. {
        // Dielectric over-layer, IOR 1.5. Attenuate the base lobe
        // before adding light reflected at the outer interface.
        let f_coat=coat.x*(.04+.96*pow(1.-saturate(nv),5.));
        let rc=max(coat.y,.085);
        let a4=pow(rc,4.);
        let den=(a4-1.)*saturate(nh*nh)+1.;
        let spec=a4/(PI*den*den);
        let masking=.5/max(.0001,nl*sqrt(nv*nv*(1.-a4)+a4)+nv*sqrt(nl*nl*(1.-a4)+a4));
        let coat_sun=coat.x*(.04+.96*pow(1.-saturate(dot(v,h)),5.));
        let coat_env=reflected_environment(p,reflection,rc)*occlusion*ao;
        ambient*=1.-f_coat;
        result=result*(1.-f_coat)+f_coat*coat_env+coat_sun*spec*masking*nl*direct_visibility*sunlight()+coat_local;
    } else if thin {
        if through>0. {
            // Broad forward lobe on the sun's far side. The same shadow
            // and cloud samples gate the transmitted and reflected lobes.
            let forward=saturate(dot(-v,l));
            let f2=forward*forward;
            let phase=(.48+1.56*f2*f2)/PI;
            result+=leaf*sunlight()*(phase*through*direct_visibility);
        }
        result+=leaf_local;
    }
    let air=air_light(p,pixel,result,em.a-1.);
    let weights=vec3f(.2126,.7152,.0722);
    let share=dot(reflected,weights)/max(.00001,dot(indirect,weights));
    return SurfaceLight(air.rgb,vec4f(ambient*air.a,select(share,-1.-share,layer)));
}

fn water_local_glint(p:vec3f,n:vec3f,eye:vec3f,a2:f32,eye_dot:f32,cap:f32)->vec3f {
    var glint=vec3f(0.);
    let count=local_lights.count.x;
    for(var li=0u;li<count;li++){
        let source=local_lights.items[li];
        var hit=eval_local_light(source,p);
        if all(hit.radiance==vec3f(0.)) {continue;}
        let nl=max(0.,dot(n,hit.dir));
        if nl<=0. {continue;}
        if source.cone_pad.y>0. {
            hit.radiance*=local_visibility(source,p,n,hit.dir,atlas,compare);
        }
        let h=normalize(eye+hit.dir+vec3f(.000001));
        let nh=saturate(dot(n,h));
        let d=1.-nh*nh*(1.-a2);
        let f_h=.02+.98*pow(1.-saturate(dot(h,eye)),5.);
        let spec=f_h*a2/(4.*PI*d*d*max(.046,eye_dot));
        glint+=hit.radiance*min(spec,cap)*smoothstep(0.,.06,nl);
    }
    return glint;
}

fn shade(p:vec3f,base:vec4f,nr:vec4f,em:vec4f,coat:vec2f,pixel:vec2f)->SurfaceLight {
    return shade_surface(p,base,nr,em,coat,pixel,.04,vec4f(0.));
}
