// VehicleSurface is set once per material at import. A negative wind tag
// restricts this to the affected rigid instance. Never use a screen-space
// seed: the broken edge must travel with the window or the released lamp.
fn damaged_pane(obj:Instance)->bool {
    return obj.wind.w<0. && obj.previous[0].w==1.;
}
fn damaged_lamp(obj:Instance)->bool {
    return obj.wind.w<0. && obj.previous[0].w==2.;
}
fn lamp_blow(p:vec3f,mark:vec4f)->f32 {
    if is_scratch(mark.w) {return 0.;}
    let s=decode_press(mark.w);
    let d=(p-mark.xyz)/s.radius;
    // Reject the second mark from folding a loose cover upwards.
    if s.axis.y!=0. {return 0.;}
    // A crushed housing cuts power. Limit the transition to a short band
    // so an intense emissive map cannot shine through a damaged reflector.
    let load=s.strength*(1.-smoothstep(.51,1.14,dot(d,d)));
    return smoothstep(.21,.36,load);
}
fn failed_lamp(obj:Instance,p:vec3f)->f32 {
    var failed=lamp_blow(p,obj.wind);
    let n=mark_count(obj);
    for(var i=1u;i<n && failed<1.;i++){
        failed=max(failed,lamp_blow(p,mark_at(obj,i)));
    }
    return failed;
}

// An irregular network of radial cracks and intermittent cross fractures.
// The inner boundary is shared by coverage, the visible glass and exit depth.
struct Fracture {
    line:f32, frost:f32, missing:f32,
};
fn splinter(uv:vec2f,energy:f32,seed:f32,pixel:f32)->Fracture {
    let r=length(uv);
    if r>1. || energy<=0. {return Fracture();}
    let grain=noise(uv*36.+seed);
    let warp=noise(uv*8.+seed)-.5;
    let q=uv+vec2f(warp,.5-grain)*vec2f(.037,.008);
    let theta=atan2(q.y,q.x+.00001)+seed;
    let chips=noise(uv*97.+seed);
    let ray=theta*2.54648+.24*sin(3.*theta)+.12*sin(7.*theta)+.045*(chips-.5);
    let arc=length(q)*12.+.16*sin(5.*theta)+.07*sin(13.*theta)+.17*(chips-.5);
    let radial=abs(fract(ray+.5)-.5)*max(.04,r)*.39;
    let rings=abs(fract(arc+.5)-.5)/12.;
    let branch=abs(fract(ray*1.5+1.85*r+.1+.22*grain)-.5)*r*.26;
    let spokes=1.-smoothstep(.44+warp*.5,.99,r);
    let width=clamp(pixel,.001,.024);
    let a=1.-smoothstep(.001,.002+width,radial);
    let b=1.-smoothstep(0.,.001+width,rings);
    let c=1.-smoothstep(0.,.0015+width,branch);
    let core=energy*energy*energy*.138;
    let rim=r-core*(.84+.11*sin(5.*theta)+.66*warp+.24*grain+.11*chips);
    let dust=1.-smoothstep(.0,.27,abs(rim));
    let web=max(a*spokes,max(b*smoothstep(.28,.73,grain+warp)*dust,
                               c*max(dust,.46*spokes)*smoothstep(.12,.51,grain)));
    let line=max(web,1.-smoothstep(.001,.008+width,abs(rim)));
    let cover=energy*(1.-smoothstep(.52,1.,r))*.006/max(width,.006);
    return Fracture(line*cover,dust*(grain+.5*chips)*cover,select(0.,1.,rim<0. && energy>.58));
}

fn pane_damage(local:vec3f,mark:vec4f,pixel:f32)->Fracture {
    let s=decode_press(mark.w);
    let energy=smoothstep(.42,.84,s.strength);
    if energy<=0. || is_scratch(mark.w) || (s.axis.y!=0. && !roof_load(mark.w)) {return Fracture();}
    let d=local-mark.xyz;
    let depth=dot(d,s.axis);
    let size=clamp(s.radius/(.23+.53*s.strength),.55,3.);
    if roof_load(mark.w) {
        // Stress travels from the compressed roof toward the upper pane
        // edges. The break follows the closest edge, never the far side.
        let r=length(d.xz)/size;
        if r>.76 || abs(d.y)>.41*size {return Fracture();}
        let edge=1.-smoothstep(.38,.74,r);
        let reach=size*(.14+.24*energy);
        // Use one projection per strike. Switching planes at every
        // fragment folds the fracture into mirror images at the centre.
        let hit=select(vec2f(d.z,d.y+.105*size),vec2f(d.x,.86*d.z+.50*d.y),
                       abs(mark.z)>.19*size);
        return splinter(hit/reach,energy*edge,mark.z*13.7+mark.x,pixel/reach);
    }
    var uv=d.zy-vec2f(.042,.235)*size;
    if s.axis.z!=0. {
        // Project a nose or tail strike to the inclined pane behind it.
        // A lateral impact instead hits the glass above the door skin.
        if depth<.12*size || depth>1.28*size {return Fracture();}
        uv=vec2f(d.x+.067*size,.8*d.y+.56*depth-.68*size);
    } else if abs(depth)>.26*size {return Fracture();}
    let reach=size*(.18+.25*energy);
    if s.axis.x!=0. {
        // Fewer retained shards on a strongly hit side window.
        uv*=1.-.53*energy;
    }
    return splinter(uv/reach,energy,mark.x*11.+mark.z*1.61,pixel/reach);
}
fn broken_pane(obj:Instance,world:vec3f,pixel:f32)->Fracture {
    let p=impact_local(obj,world);
    var a=pane_damage(p,obj.wind,pixel);
    let n=mark_count(obj);
    for(var i=1u;i<n && a.missing==0.;i++){
        let b=pane_damage(p,mark_at(obj,i),pixel);
        a=Fracture(max(a.line,b.line),max(a.frost,b.frost),max(a.missing,b.missing));
    }
    return a;
}

// The common impact frame is shared by both lamps. Offset the broken
// optical centre by side and impact location so both halves of a single
// glTF primitive can fail independently, including on a detached bonnet.
fn lens_damage(obj:Instance,p:vec3f,loss:f32,pixel:f32)->Fracture {
    if loss<=0. {return Fracture();}
    var hit=obj.wind;
    var strongest=lamp_blow(p,hit);
    let n=mark_count(obj);
    for(var i=1u;i<n && strongest<1.;i++) {
        let mark=mark_at(obj,i);
        let strength=lamp_blow(p,mark);
        if strength>strongest {hit=mark; strongest=strength;}
    }
    let s=decode_press(hit.w);
    let width=clamp(s.radius/(.23+.53*s.strength),.55,3.);
    let side=sign(p.x);
    let seed=dot(hit.xyz,vec3f(2.17,8.4,.71))+side*1.86;
    let aim=vec2f(side*(.34+.025*sin(seed)),.094+.014*cos(seed))*width;
    let uv=p.xy-vec2f(aim.x+hit.x*.11,aim.y+hit.y);
    let size=width*(.13+.047*sin(seed*.68));
    return splinter(uv/size,loss,seed,pixel/size);
}
