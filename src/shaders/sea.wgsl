// World-fixed grid runs through the beach and extends offshore. The first
// outer vertices use the exact boundary wave, then spacing increases smoothly.
struct SeaVertex {
    @builtin(position) clip:vec4f,
    @location(0) world:vec3f,
    @location(1) slope:vec2f,
    @location(2) velocity:vec2f,
    @location(3) wash:vec3f, // depth, foam, breaker front
    @location(4) previous_y:f32,
    @location(5) param:vec2f,
}
fn wet_surface(i:u32)->vec2f {
    let c=sea_cells[i];
    let w=smoothstep(.001,.008,c.flow.x);
    return vec2f((c.shore.x+c.flow.x)*w,w);
}
fn sea_neighbor(i:u32,center:f32)->f32 {
    let c=sea_cells[i];
    return mix(center,c.shore.x+c.flow.x,smoothstep(.001,.025,c.flow.x));
}
@vertex fn sea_vertex(@builtin(vertex_index) i:u32)->SeaVertex {
    let ij=vec2i(vec2u(i%641u,i/641u))-vec2i(128);
    let d=vec2f(ij-clamp(ij,vec2i(0),vec2i(384,240)));
    let ocean=frame.sea.z>1.5;
    let edge=max(abs(d)-vec2f(110.),vec2f(0.));
    var xz=vec2f(ij)*.125-vec2f(24.,18.)+.00023*d*d*d
                +sign(d)*.16*edge*edge*edge*edge;
    var spacing=.125+.00069*dot(d,d);
    if ocean {
        let index=vec2f(f32(i%385u),f32(i/385u))-vec2f(192.);
        xz=open_grid(index);
        let radius=max(abs(index.x),abs(index.y));
        let outer=max(0.,radius-158.);
        spacing=.151+.000144*radius*radius+.056*outer*outer*outer;
    }
    var displaced=xz;
    let t=frame.sea.x;
    let breeze=frame.sea.y;
    var y=0.;
    var prev=0.;
    var slope=vec2f(0.);
    var velocity=vec2f(0.);
    var wash=vec3f(2.,0.,0.);
    if !ocean && all(d==vec2f(0.)) {
        let k=sea_index(vec2u(ij));
        let c=sea_cells[k];
        let h=c.flow.x;
        let elevation=c.shore.x+h;
        let shore=smoothstep(.0,.011,h);
        // Extend the incident free surface through the shoreline triangle
        // but stop under dry obstacles. No drop to sea level up the beach.
        var submerged=c.shore.x-.008;
        if h<.011 {
            let near=wet_surface(k-min(u32(ij.x),1u))+wet_surface(k+min(384u-u32(ij.x),1u))
                +wet_surface(k-min(u32(ij.y),1u)*385u)+wet_surface(k+min(240u-u32(ij.y),1u)*385u);
            submerged=min(submerged,near.x/max(.0001,near.y));
        }
        y=mix(submerged,elevation,shore);
        prev=select(y,c.shore.w,shore>.9 && frame.sea.w>0.);
        let l=sea_neighbor(k-min(u32(ij.x),1u),elevation);
        let r=sea_neighbor(k+min(384u-u32(ij.x),1u),elevation);
        let b=sea_neighbor(k-min(u32(ij.y),1u)*385u,elevation);
        let f=sea_neighbor(k+min(240u-u32(ij.y),1u)*385u,elevation);
        slope=vec2f(r-l,f-b)*4.*shore;
        velocity=c.flow.yz/max(.015,h);
        wash=vec3f(h,c.flow.w,c.shore.z);
        // Disrupt a smooth breaking lip, leaving the shallow contact intact.
        let cap=c.shore.z*smoothstep(.08,.36,h)*smoothstep(.05,.24,elevation);
        if cap>.01 {
            let curl=vec2f(sin(12.8*xz.x+5.2*xz.y-7.*t),cos(8.3*xz.y-6.9*xz.x-14.*t));
            let lift=cap*(.023*curl.x+.017*curl.y);
            y+=lift;
            prev+=lift;
            slope+=cap*.088*curl;
        }
        if ij.y<12 || abs(xz.x)>22.5 {
            let edge=1.-smoothstep(0.,1.5,min(xz.y+18.,24.-abs(xz.x)));
            slope=mix(slope,offshore(xz,t,breeze).yz+.14*wave_field(xz,0u,.125,3u).xy,edge);
        }
    } else {
        let v=deep_vertex(xz,spacing);
        y=v.position.y;
        displaced=v.position.xz;
        prev=v.previous;
        slope=v.shore_slope;
        velocity=v.speed;
    }
    let p=vec3f(displaced.x,y,displaced.y)+frame.lake.xyz;
    var clip=frame.clip*vec4f(p,1.);
    clip.z=max(clip.z,clip.w*1e-7);
    return SeaVertex(clip,p,slope,velocity,wash,prev+frame.lake.y,xz);
}

fn sea_foam(xz:vec2f,drift:vec2f,u:f32,footprint:f32)->f32 {
    let p=xz-drift*u;
    let lace=foam_noise(p*vec2f(4.3,6.3));
    let bubbles=foam_noise(p*23.+lace*2.3);
    let flecks=foam_noise(p*89.+bubbles);
    return .4*lace+.37*mix(bubbles,.5,smoothstep(.018,.08,footprint))
            +.23*mix(flecks,.5,smoothstep(.005,.02,footprint));
}

@fragment fn sea_surface(v:SeaVertex)->LakePixel {
    let p=v.world;
    let dx=dpdx(v.param);
    let dy=dpdy(v.param);
    let footprint=max(length(dx),length(dy));
    if v.wash.x<=.002 {discard;}
    let xy=vec2i(v.clip.xy);
    let uv=v.clip.xy*frame.viewport.xy;
    let depth=1./v.clip.w;
    let path=p-frame.eye.xyz;
    let eye=-normalize(path);
    let base=textureLoad(lake_bed,xy,0);
    let t=frame.sea.x;
    let wind=frame.sea.y;
    let breaking=v.wash.z;
    let local=p-frame.lake.xyz;
    let pattern=select(local,p+vec3f(frame.ocean_phase[0].z,0.,frame.ocean_phase[0].w),frame.sea.z>1.5);
    let q=pattern.xz+vec2f(.134*sin(dot(pattern.xz,vec2f(.85,2.3))-t*1.1),
                    .093*cos(dot(pattern.xz,vec2f(2.6,-1.14))+t*1.3))
             +.175*vec2f(cos(.43*pattern.x+t*.53),sin(.83*pattern.z-t*.45));
    let chop=wave(vec2f(-3.12,4.3),q,dx,dy,t*6.85,.047)
        +wave(vec2f(4.81,7.21),q,dx,dy,t*9.06,.042)
        +wave(vec2f(11.7,9.1),q,dx,dy,t*11.6,.035)
        +wave(vec2f(-14.1,26.7),q,dx,dy,t*16.38,.037)
        +wave(vec2f(31.9,32.1),q,dx,dy,t*21.14,.023)
        +wave(vec2f(-63.4,47.21),q,dx,dy,t*27.6,.021);
    let amount=ocean_weight(v.param);
    var slope=v.slope+chop*(.16+.84*wind+breaking*1.32)*smoothstep(.0,.12,v.wash.x);
    var variance=0.;
    var caps=0.;
    if amount>0. {
        let deep=deep_light(v.param,footprint);
        slope=mix(slope,deep.slope+chop*(.10+.70*wind),amount);
        variance=deep.variance*amount;
        caps=deep.white*amount;
    }
    let normal=normalize(vec3f(-slope.x,1.,-slope.y));
    let eye_dot=saturate(dot(normal,eye));
    let fresnel=lake_fresnel(eye_dot);
    let reflected=reflect(-eye,normal);
    let rough=mix(.068+.16*breaking+.1*smoothstep(10.,60.,depth),
                 .072+.37*sqrt(variance)+.095*caps,amount);
    var mirror=vec3f(0.);
    let distant=smoothstep(.48,.97,amount);
    if distant<1. {
        if depth<40. {
            mirror=water_reflection(p,reflected,rough);
        } else {
            mirror=reflected_environment(p,reflected,rough);
        }
    }
    if distant>0. {
        mirror=mix(mirror,marine_mirror(p,reflected,rough,depth),distant);
    }
    let sun=frame.sunlight.xyz;
    let nl=max(0.,dot(normal,sun));
    let light=sunlight()*cloud_sun(p)*visibility(p,vec3f(0.,1.,0.),max(0.,sun.y),v.clip.xy);
    let ray=refract(-eye,normal,1./1.337);
    let bed_y=frame.eye.y+path.y*(base.w/depth);
    // At a low view angle the unrefracted eye ray can miss the bed
    // entirely. Never switch the refracted lookup by its depth. Use the
    // simulated water column for absorption where the screen runs out.
    let water_column=max(.0,v.wash.x);
    let apparent=select(max(0.,p.y-bed_y),20.,base.w==0.);
    let confidence=1.-smoothstep(water_column+.1,water_column+1.8,apparent);
    let sandy=vec3f(.29,.213,.128)*(.22*frame.sunlight.w+light*.17);
    let original=vec4f(mix(sandy,base.rgb,confidence),water_column);
    var bed=original;
    if depth<42. && amount<1. {
        bed=mix(refracted_bed(p,ray,original),original,smoothstep(27.,42.,depth));
    }
    bed.w=mix(bed.w,5.,smoothstep(13.,35.,-local.z));
    bed.w=mix(bed.w,18.,amount);
    let optical=bed.w*(1./max(.12,-ray.y)+.79/sqrt(.437+.563*sun.y*sun.y));
    let transmit=exp(-vec3f(1.34,.53,.42)*optical);
    let sea_color=mix(vec3f(.006,.152,.171),vec3f(.004,.046,.09),smoothstep(.53,3.3,bed.w));
    let rim=pow(saturate(dot(-eye,sun)),6.)*smoothstep(.04,.36,p.y);
    let back=smoothstep(.14,1.08,p.y)*pow(saturate(dot(-eye,sun)),4.);
    let subsurface=vec3f(.001,.047,.062)*back*light;
    let blue=vec3f(.002,.026,.054)*(.65*frame.sunlight.w+light*(.14+nl*.39))+subsurface;
    let scatter=mix(sea_color*(.55*frame.sunlight.w+light*(.19+nl*.34+rim*.26)),blue,amount);
    let h=normalize(eye+sun+vec3f(.000001));
    let nh=saturate(dot(normal,h));
    let a2=mix(.000045+.0015*breaking+.00065*smoothstep(7.,48.,depth),
                 .00015+.47*variance+.0012*caps,amount);
    let d=1.-nh*nh*(1.-a2);
    let spec=lake_fresnel(saturate(dot(h,eye)))*a2/(4.*PI*d*d*max(.046,eye_dot));
    let glint=light*min(spec,16.)*smoothstep(0.,.052,nl)+water_local_glint(p,normal,eye,a2,eye_dot,16.);

    let phase=fract(t*1.24+.16*sin(pattern.x*1.4+.41*pattern.z));
    let crest=smoothstep(.05,.32,local.y)*smoothstep(.08,.29,breaking);
    let coverage=saturate(v.wash.y*.69+breaking*.32+crest*.35);
    var foam=0.;
    if coverage>.012 {
        // Include height on the steep leading face, otherwise vertical
        // foam streaks stretch across the whole depth of the breaker.
        let coord=local.xz+vec2f(.16,-.88)*local.y;
        let drift=v.velocity/1.24;
        let a=sea_foam(coord,drift,phase-.5,footprint);
        let b=sea_foam(coord,drift,fract(phase+.5)-.5,footprint);
        let noise=mix(b,a,smoothstep(0.,1.,1.-abs(phase*2.-1.)));
        let islands=foam_noise(local.xz*vec2f(2.8,3.6)+.47*sin(local.z*6.8-t*2.));
        let lace=noise+.17*(islands-.5);
        let head=crest*smoothstep(.31,.66,lace);
        foam=saturate(smoothstep(.685-.252*coverage,.86-.236*coverage,lace)*coverage+.63*head)
            *smoothstep(.004,.042,v.wash.x);
    }
    if caps>.009 {
        let fixed=select(v.param,v.param+frame.phase.xz,frame.sea.z>1.5);
        let foam_p=fixed*.86;
        let detail=mix(sea_foam(foam_p,v.velocity*.33,fract(phase+.5)-.5,footprint),
                       sea_foam(foam_p,v.velocity*.33,phase-.5,footprint),
                       1.-abs(phase*2.-1.));
        // Lace, streaks of draining foam and a fine fringe share the same
        // compressed coordinates. Reduce only subpixel contrast in the distance.
        let along=dot(fixed,vec2f(.887,.462));
        let across=dot(fixed,vec2f(-.462,.887));
        let ribbons=foam_noise(vec2f(along*2.7,across*12.-.46*t)+detail*1.2);
        let density=.68*detail+.32*ribbons;
        let small=smoothstep(.51-.32*caps,.73-.3*caps,density)*smoothstep(.01,.84,caps);
        foam=max(foam,mix(small,.42*caps,smoothstep(.035,.72,footprint)));
    }
    let froth=mix(vec3f(.86,.94,.97),vec3f(.54,.72,.79),amount)*((.19+.16*crest)*frame.sunlight.w+light*(.15+nl*.29));
    let air=marine_air(p,eye,v.clip.xy,amount);
    let weight=(1.-foam)*(1.-fresnel)*transmit;
    let surface=mix(mirror*fresnel+glint+scatter*(1.-transmit)*(1.-fresnel),froth,foam);
    let water_light=surface*air.a+air.rgb*(1.-weight)+bed.rgb*weight;
    let contact=smoothstep(.002,.036,water_column)*smoothstep(0.,.046,base.w-depth);
    let color=mix(base.rgb,water_light,select(contact,1.,base.w==0.));
    let previous_motion=select(foam,1.,amount>0.);
    let old=vec3f(p.x,v.previous_y,p.z)-vec3f(v.velocity.x,0.,v.velocity.y)*frame.sea.w*previous_motion;
    let prev=lake_uv(frame.previous_clip*vec4f(old,1.));
    return LakePixel(vec4f(color,depth),uv-prev);
}

// Short, depth-tested droplet arcs. No feedback from the camera or screen.
struct Spray {
    @builtin(position) pos:vec4f,
    @location(0) local:vec2f,
    @location(1) opacity:f32,
}
@vertex fn spray_vertex(@builtin(vertex_index) i:u32, @builtin(instance_index) k:u32)->Spray {
    let seed=sea_cells[k].launch;
    let age=seed.w;
    if age>.44 {return Spray(vec4f(2.,2.,2.,1.),vec2f(0.),0.);}
    let xz=sea_point(vec2u(k%385u,k/385u));
    let u=foam_hash(xz*81.);
    let v=foam_hash(xz*50.+.42);
    let y=seed.x+age*(.73+1.38*v-4.905*age);
    let p=xz+age*(seed.yz+(vec2f(u,v)-.5)*1.54);
    let corner=array<vec2f,6>(vec2f(-1.,-1.),vec2f(1.,-1.),vec2f(-1.,1.),vec2f(-1.,1.),vec2f(1.,-1.),vec2f(1.,1.))[i];
    let center=frame.clip*vec4f(vec3f(p.x,y,p.y)+frame.lake.xyz,1.);
    let radius=vec2f(.016,.031)*(.55+.83*u);
    let offset=corner*radius*vec2f(frame.viewport.w*frame.viewport.x,1.);
    return Spray(center+vec4f(offset,0.,0.),corner,(1.-smoothstep(.12,.42,age))*.7);
}
@fragment fn spray_surface(v:Spray)->@location(0) vec4f {
    let alpha=(1.-smoothstep(.17,1.,length(v.local)))*v.opacity;
    return vec4f(vec3f(.34,.38,.4)*frame.sunlight.w+.09*sunlight(),alpha);
}
