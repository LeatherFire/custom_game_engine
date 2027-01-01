// Permanent, part-local impact marks. Rigid parts share the two unused bend
// vectors. The negative tag cannot be emitted by a plant or a rigid default.
// Packing is defined in physics/vehicle/damage/dents.rs.
// Intact pipeline variants remove damage from the shader at compile time.
override USE_DENTS: bool = true;

// Extra marks use a single shared 192-byte row of the existing object
// buffer per affected entity. The sign records a first-frame impact.
// Never index the buffer for intact objects or the original two slots.
fn mark_count(obj:Instance)->u32 {
    let key=u32(abs(obj.previous[3].w));
    if key>2u {return key&15u;}
    return select(1u,2u,obj.previous_wind.w<0.);
}
fn mark_at(obj:Instance,i:u32)->vec4f {
    if i==0u {return obj.wind;}
    if i==1u {return obj.previous_wind;}
    let slot=u32(abs(obj.previous[3].w))>>4u;
    if i<4u {return objects[slot].model[i];}
    if i<8u {return objects[slot].previous[i-4u];}
    if i==8u {return objects[slot].tint;}
    if i==9u {return objects[slot].params;}
    if i==10u {return objects[slot].wind;}
    return objects[slot].previous_wind;
}

struct Stamp {
    axis:vec3f, radius:f32, strength:f32, lateral:f32, gain:f32,
};
fn decode_press(w:f32) -> Stamp {
    let word=u32(-w)&4095u;
    var axis=vec3f(0.);
    axis[(word>>1u)&3u]=select(1.,-1.,(word&1u)!=0u);
    var cm=f32(word>>3u);
    var lateral=1.;
    var gain=1.;
    if cm>300. && !is_scratch(w) {
        let wide=cm>400.;
        cm=(cm-select(300.,400.,wide))*2.;
        lateral=select(.64,1.36,wide);
        gain=select(1.24,.76,wide);
    }
    return Stamp(axis, cm*.01, fract(-w)/.875, lateral, gain);
}
fn is_scratch(w:f32)->bool { return (u32(-w)&4096u)!=0u; }
fn roof_load(w:f32)->bool { return (u32(-w)&12288u)==8192u; }
// Keep the optical reach, thickness and vertical falloff independent of
// the horizontal contact width. A roof takes load over both planar axes.
fn press_scale(s:Stamp)->vec3f {
    let lateral=select(vec3f(1.,0.,0.),vec3f(0.,0.,1.),s.axis.x!=0.);
    let mask=select(lateral,vec3f(1.,0.,1.),s.axis.y!=0.);
    return vec3f(1.)+mask*(1./s.lateral-1.);
}
fn stroke_axes(s:Stamp,w:f32)->mat2x3f {
    let base=select(vec3f(0.,0.,1.),vec3f(1.,0.,0.),s.axis.z!=0.);
    let up=abs(cross(s.axis,base));
    let angle=u32(-w)>>13u;
    var rot=vec2f(1.,0.);
    switch min(angle,8u-angle) {
        case 1u: {rot=vec2f(.996815,.079745);}
        case 2u: {rot=vec2f(.970143,.242536);}
        case 3u: {rot=vec2f(.8,.6);}
        case 4u: {rot=vec2f(0.,1.);}
        default: {}
    }
    if angle>4u {rot.y=-rot.y;}
    return mat2x3f(base*rot.x+up*rot.y,up*rot.x-base*rot.y);
}
fn axis_scale(m:mat4x4f) -> vec3f {
    return max(vec3f(1e-5),vec3f(length(m[0].xyz),length(m[1].xyz),length(m[2].xyz)));
}
struct Crease {
    offset:vec3f, gradient:vec3f, direction:vec3f,
};
// Project perpendicular to the force. A crease and its flipped lip travel
// together. A shorter oblique buckle turns across the first. Use only the
// displacement from this contact so hinges and material seams stay welded.
fn fold_axis(mark:vec4f)->vec2f {
    let band=(u32(-mark.w)>>14u)&3u;
    if band==1u {return vec2f(-.28,.96);}
    if band==2u {return vec2f(.28,-.96);}
    if band==3u {return vec2f(-.8,-.6);}
    return vec2f(1.,0.);
}
fn fold_tracks(uv:vec2f)->vec2f {
    return vec2f(uv.x+uv.y*(.37+.42*uv.y)-.16,
                 uv.y+uv.x*(-.27+.33*uv.x)+.11);
}
fn crease(p:vec3f,mark:vec4f) -> Crease {
    let s=decode_press(mark.w);
    if is_scratch(mark.w) {
        // One shallow channel follows the rail, with a compact quadratic
        // falloff through the skin. Keep the opposite door untouched.
        let axes=stroke_axes(s,mark.w);
        let scale=mat3x3f(axes[0]/(s.radius+.032),axes[1]/(.054+.087*s.strength),s.axis/.26);
        let d=(p-mark.xyz)*scale;
        let rim=1.-dot(d,d);
        if rim<=0. { return Crease(); }
        let a=.035*s.strength*s.strength;
        return Crease(s.axis*(rim*rim*a),-4.*rim*a*(scale*d),s.axis);
    }
    let scale=press_scale(s);
    let d=(p-mark.xyz)*scale/s.radius;
    let rim=1.-dot(d,d);
    if rim<=0. { return Crease(); }
    let rot=fold_axis(mark);
    let side=s.axis.yzx*rot.x+s.axis.zxy*rot.y;
    let up=s.axis.zxy*rot.x-s.axis.yzx*rot.y;
    let uv=vec2f(dot(d,side),dot(d,up));
    let path=fold_tracks(uv);
    let sharp=vec3f(17.,21.,13.);
    let x=vec3f(path.x,path.x+.104,path.y)*sharp;
    let ridge=1./(1.+x*x);
    // Small pushes leave a broad dip. Deep ones pinch the steel into an
    // overlapping ridge and valley. metal_shape limits total displacement.
    let weight=vec3f(-.134,.068,.052)*smoothstep(.18,.82,s.strength);
    let buckle=dot(weight,ridge);
    let depth=.233+rim*buckle;
    // Differentiate both the curved tracks and the envelope. Use this
    // same profile in the colour, shadow and reflection vertex paths.
    let slope=-2.*x*sharp*weight*ridge*ridge;
    let a=side+(.37+.84*uv.y)*up;
    let b=up+(-.27+.66*uv.x)*side;
    let f=rim*rim*s.strength;
    let grad=(a*(slope.x+slope.y)+b*slope.z)*(rim*f)
             -2.*d*(rim*s.strength*(2.*depth+rim*buckle));
    if roof_load(mark.w) {
        // The footprint may span the entire roof. Limit penetration
        // independently so instruments below the header stay seated.
        // Include the derivative of the vertical mask in the normal.
        let drop=mark.y-p.y;
        let t=clamp((drop-.055)/.275,0.,1.);
        let shell=1.-t*t*(3.-2.*t);
        let rise=6.*t*(1.-t)/.275;
        let span=min(s.radius,.53)*s.gain;
        let delta=depth*f*span;
        let slope3=grad*scale*(shell*span/s.radius)+vec3f(0.,rise*delta,0.);
        return Crease(s.axis*(delta*shell),slope3,s.axis);
    }
    return Crease(s.axis*(depth*f*s.radius*s.gain),grad*scale*s.gain,s.axis);
}
// A loose bumper stays attached at the fenders. Weight only the shallow,
// lower end band in the hit frame. Smooth ramps keep the joint continuous
// across painted trim, grille, fasteners and separate draw calls.
fn loose_lip(rest:vec3f, mark:vec4f) -> Crease {
    let s=decode_press(mark.w);
    if is_scratch(mark.w) || s.axis.z==0. || s.strength<=.48 || s.radius<.60 { return Crease(); }
    let d=rest-mark.xyz;
    let width=clamp(s.radius*.93*s.lateral,.65,1.45);
    let x=d.x/width;
    let z=d.z*s.axis.z;
    if abs(x)>=1. || z>=.46 || d.y>=.092 { return Crease(); }
    let end=clamp((.46-z)/.36,0.,1.);
    let low=clamp((.092-d.y)/.20,0.,1.);
    let mask=end*end*(3.-2.*end);
    let height=low*low*(3.-2.*low);
    let side=1.-x*x;
    let leverage=.85-.15*x;
    let span=side*leverage;
    let drop=.134*smoothstep(.48,.84,s.strength);
    let slope=vec3f(
        height*mask*(-2.*x*leverage-.15*side)/width,
        -span*mask*6.*low*(1.-low)/.20,
        -span*height*6.*end*(1.-end)*s.axis.z/.36);
    let direction=vec3f(0.,-1.,-.40*s.axis.z);
    return Crease(direction*(span*mask*height*drop),slope*drop,direction);
}
fn lip_motion(rest:vec3f,obj:Instance) -> Crease {
    var best=Crease();
    let n=mark_count(obj);
    for(var i=0u;i<n;i++) {
        let candidate=loose_lip(rest,mark_at(obj,i));
        if candidate.offset.y<best.offset.y {best=candidate;}
    }
    return best;
}
// Mounted wheels use -1, distinct from all body presses (at most -32).
// wind.xy is the compressed patch vector in the rotating wheel frame,
// wind.z the unloaded radius. previous_wind.xy stores a fixed rim buckle
// and previous_wind.z the section width. Only the patch follows the road.
struct Deformed {
    point:vec3f, jacobian:mat3x3f,
};
fn wheel_shape(p:vec3f,contact_vec:vec2f,radius:f32,rim:vec3f)->Deformed {
    let identity=mat3x3f(vec3f(1.,0.,0.),vec3f(0.,1.,0.),vec3f(0.,0.,1.));
    var jac=identity;
    var pos=p;
    let severity=length(rim.xy);
    if severity>0. {
        let edge=rim.xy/severity;
        let d=p.yz/radius-edge*.636;
        let u=max(0.,1.-dot(d,d)/.134);
        // Push the rim edge inwards, with a small out-of-plane kink.
        let axis=vec3f(.36,-edge);
        let bend=.169*severity;
        pos+=axis*(radius*bend*u*u);
        let slope=(-4.*bend/.134)*u*d;
        jac[1]+=axis*slope.x;
        jac[2]+=axis*slope.y;
    }
    let loss=length(contact_vec);
    if loss>.00001 {
        let down=vec3f(0.,contact_vec/loss);
        let depth=dot(pos,down)-(radius-loss);
        // Round the shoulder into a flat sole. Retain a small derivative
        // even on the sole for well-defined tangents on vertical faces.
        let soft=min(.083*radius,loss);
        let t=saturate(.5+.5*depth/soft);
        let travel=select(soft*t*t,depth,depth>soft);
        let x=p.x/rim.z;
        let spread=.96*x*(1.3-x*x);
        // The sidewall folds out above the contact patch. Keep the bead
        // attached and avoid dragging a rigid rim across the road.
        let u=saturate((dot(pos,down)/radius-.71)/.29);
        let arch=4.*u*(1.-u);
        let side=.54*travel+.81*loss*arch*arch;
        let slope=.54*t+.81*loss*8.*arch*(1.-2.*u)/(.29*radius);
        pos+=vec3f(spread*side,0.,0.)-.984*down*travel;
        let drift=vec3f(spread*slope,0.,0.)-.984*down*t;
        for(var i=0u;i<3u;i++) {
            jac[i]+=drift*dot(down,jac[i]);
        }
        jac[0].x+=.96*(1.3-3.*x*x)*side/rim.z;
    }
    return Deformed(pos,jac);
}
// Compose all folds in the undeformed part frame. Smooth saturation
// bounds overlapping impacts without clipping the normals at the limit.
// The position-only shadow path consumes no tangent information.
fn metal_shape(rest:vec3f,obj:Instance)->Deformed {
    var shift=vec3f(0.);
    var slope=mat3x3f();
    var lip=Crease();
    let n=mark_count(obj);
    for(var i=0u;i<n;i++) {
        let mark=mark_at(obj,i);
        let c=crease(rest,mark);
        shift+=c.offset;
        slope+=mat3x3f(c.direction*c.gradient.x,c.direction*c.gradient.y,c.direction*c.gradient.z);
        let bumper=loose_lip(rest,mark);
        if bumper.offset.y<lip.offset.y {lip=bumper;}
    }
    let d2=dot(shift,shift);
    if d2>.0676 {
        let distance=sqrt(d2);
        let unit=shift/distance;
        let decay=.16/(distance-.10);
        let factor=(.42-.16*decay)/distance;
        let radial=unit*(decay*decay-factor);
        slope=mat3x3f(factor*slope[0]+radial*dot(unit,slope[0]),
                      factor*slope[1]+radial*dot(unit,slope[1]),
                      factor*slope[2]+radial*dot(unit,slope[2]));
        shift*=factor;
    }
    let rebound=1.+obj.previous[1].w;
    let x=vec3f(1.,0.,0.)+slope[0]+lip.direction*(lip.gradient.x*rebound);
    let y=vec3f(0.,1.,0.)+slope[1]+lip.direction*(lip.gradient.y*rebound);
    let z=vec3f(0.,0.,1.)+slope[2]+lip.direction*(lip.gradient.z*rebound);
    return Deformed(rest+(shift+lip.offset*rebound),mat3x3f(x,y,z));
}
fn damage_shape(rest:vec3f,obj:Instance)->Deformed {
    if obj.wind.w==-1. {return wheel_shape(rest,obj.wind.xy,obj.wind.z,obj.previous_wind.xyz);}
    return metal_shape(rest,obj);
}
fn crushed_position(p:vec3f,obj:Instance) -> vec3f {
    let scale=axis_scale(obj.model);
    return damage_shape(p*scale,obj).point/scale;
}
struct BentFrame {
    point:vec3f, normal:vec3f, tangent:vec3f,
};
fn crushed_frame(v:Vertex,obj:Instance)->BentFrame {
    let scale=axis_scale(obj.model);
    let shape=damage_shape(v.pos*scale,obj);
    let j=shape.jacobian;
    // Jacobian of rest + displacement. Its cofactor transforms the normal.
    let n=mat3x3f(cross(j[1],j[2]),cross(j[2],j[0]),cross(j[0],j[1]))*(v.normal/scale);
    return BentFrame(shape.point/scale,n*scale,(j*(v.tangent.xyz*scale))/scale);
}

// Nested coverage. X is stripped paint, Y is steel exposed through the
// primer. Both channels can be accumulated with max in any hit order.
fn scuff(p:vec3f,mark:vec4f)->vec2f {
    let s=decode_press(mark.w);
    if is_scratch(mark.w) {
        let axes=stroke_axes(s,mark.w);
        let along=axes[0];
        let delta=p-mark.xyz;
        let rise=axes[1];
        let h=dot(delta,rise);
        let t=dot(delta,along);
        if abs(dot(delta,s.axis))>.235 || abs(h)>.087 || abs(t)>s.radius {return vec2f(0.);}
        // Fixed material-space grain prevents the paint from crawling as
        // successive contacts extend the sweep in either direction.
        let u=dot(p,along);
        let bow=noise(vec2f(2.4*u,mark.y*8.))-.5;
        let y=h+.012*bow;
        let feather=1.-smoothstep(.64,1.,abs(t)/s.radius);
        let edge=1.-smoothstep(.018,.082,abs(y));
        let fleck=noise(vec2f(u*74.,y*650.));
        let rough=noise(vec2f(u*14.,y*211.));
        let grooves=abs(vec4f(y)-vec4f(-.037,-.011,.003,.025)-.002*(rough-.5));
        let lines=1.-smoothstep(vec4f(.0007),vec4f(.0026,.005,.0039,.0027),grooves);
        let cut=max(max(lines.x,lines.y),max(lines.z,lines.w));
        let scratches=smoothstep(.28,.8,.7*rough+.4*fleck);
        let depth=feather*edge*sqrt(s.strength)*(.15+.70*scratches+.67*cut);
        return smoothstep(vec2f(.18,.72),vec2f(.61,1.08),vec2f(depth));
    }
    let d=(p-mark.xyz)*press_scale(s)/s.radius;
    let rr=dot(d,d);
    if rr>=.86 {return vec2f(0.);}
    let skin=select(1.,1.-smoothstep(.08,.26,mark.y-p.y),roof_load(mark.w));
    let cover=(1.-smoothstep(.035,.86,rr))*s.strength*skin;
    if cover<=.08 {return vec2f(0.);}
    // Match the crease projection. P is already deformed, but movement
    // along the incoming axis leaves both tangent coordinates unchanged.
    let basis=vec2f(dot(d,s.axis.yzx),dot(d,s.axis.zxy));
    let rot=fold_axis(mark);
    let uv=vec2f(dot(basis,rot),dot(basis,vec2f(-rot.y,rot.x)));
    let path=fold_tracks(uv);
    let mottling=noise(uv*vec2f(8.,11.));
    let chips=noise(uv*vec2f(47.,79.));
    let grain=noise(vec2f(uv.x*23.,(uv.y+.006*mottling)*174.));
    // Paint flakes at the stretched crest. A few interrupted lines cut
    // through both layers where the impacting object slides over it.
    let r=abs(path+(.024*(chips-.5)+.015*(mottling-.5)));
    let ridge=1.-smoothstep(.003,.042,min(r.x,r.y*1.6));
    let score=smoothstep(.69,.94,grain)*smoothstep(.36,.70,mottling);
    let chip=.46*mottling+.35*chips+.19*grain;
    let depth=cover*(.08+.64*smoothstep(.51,.81,chip)
                    +ridge*(.52+.66*chips)+.53*score);
    return smoothstep(vec2f(.20,.62),vec2f(.48,.91),vec2f(depth));
}
fn impact_local(obj:Instance,world:vec3f)->vec3f {
    let axes=mat3x3f(obj.model[0].xyz,obj.model[1].xyz,obj.model[2].xyz);
    return transpose(axes)*(world-obj.model[3].xyz)/axis_scale(obj.model);
}
fn abrasions(obj:Instance,local:vec3f)->vec2f {
    if obj.wind.w==-1. {
        let edge=obj.previous_wind.xy;
        let strength=length(edge);
        if strength<=0. {return vec2f(0.);}
        let d=local.yz/obj.wind.z-edge/strength*.62;
        let scrape=1.-smoothstep(.084,.30,length(d));
        let chip=noise(local.yz*155.);
        return vec2f(.75,.94)*(scrape*strength*smoothstep(.27,.69,chip));
    }
    var marks=scuff(local,obj.wind);
    let n=mark_count(obj);
    for(var i=1u;i<n;i++) {
        let mark=mark_at(obj,i);
        marks=max(marks,scuff(local,mark));
    }
    return marks;
}
