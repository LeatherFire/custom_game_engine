// Permanent, part-local impact marks. Rigid parts share the two unused bend
// vectors. The negative tag cannot be emitted by a plant or a rigid default.
// Packing is defined in physics/vehicle/damage/dents.rs.
// Only the intact shadow, material and live GI pipelines override this.
override USE_DENTS: bool = true;

struct Stamp {
    axis:vec3f, radius:f32, strength:f32,
};
fn decode_press(w:f32) -> Stamp {
    let word=u32(-w)&4095u;
    var axis=vec3f(0.);
    axis[(word>>1u)&3u]=select(1.,-1.,(word&1u)!=0u);
    return Stamp(axis, f32(word>>3u)*.01, fract(-w)/.875);
}
fn is_scratch(w:f32)->bool { return (u32(-w)&4096u)!=0u; }
fn roof_load(w:f32)->bool { return (u32(-w)&8192u)!=0u; }
fn axis_scale(m:mat4x4f) -> vec3f {
    return max(vec3f(1e-5),vec3f(length(m[0].xyz),length(m[1].xyz),length(m[2].xyz)));
}
struct Crease {
    offset:vec3f, gradient:vec3f, direction:vec3f,
};
// Two slanted folds in a broad depression. Both displacement and its slope
// reach zero at the rim. All seams and submeshes use the same rest positions.
fn crease(p:vec3f,mark:vec4f) -> Crease {
    let s=decode_press(mark.w);
    if is_scratch(mark.w) {
        // One shallow channel follows the rail, with a compact quadratic
        // falloff through the skin. Keep the opposite door untouched.
        let along=select(vec3f(0.,0.,1.),vec3f(1.,0.,0.),s.axis.z!=0.);
        let rise=abs(cross(s.axis,along));
        let delta=p-mark.xyz;
        let scale=along/(s.radius+.032)+rise/(.054+.087*s.strength)+abs(s.axis)/.26;
        let d=delta*scale;
        let rim=1.-dot(d,d);
        if rim<=0. { return Crease(); }
        let a=.035*s.strength*s.strength;
        return Crease(s.axis*(rim*rim*a),-4.*rim*a*d*scale,s.axis);
    }
    let d=(p-mark.xyz)/s.radius;
    let rim=1.-dot(d,d);
    if rim<=0. { return Crease(); }
    let side=s.axis.yzx;
    let up=s.axis.zxy;
    let a=side+.39*up;
    let b=up-.21*side;
    let stripe=vec2f(dot(d,a)-.12,dot(d,b)+.13);
    let sharp=vec2f(12.,9.);
    let x=stripe*sharp;
    let ridge=1./(1.+x*x);
    let weight=vec2f(-.115,.079);
    // Fold a broad roof inwards. The same analytic slope defines its
    // shading, silhouette and shadow. No extra geometry pass.
    let depth=.25+dot(weight,ridge);
    let slope=-2.*x*sharp*weight*ridge*ridge;
    let f=rim*rim*s.strength;
    let grad=(a*slope.x+b*slope.y)*f-4.*d*(rim*s.strength*depth);
    if roof_load(mark.w) {
        // The footprint may span the entire roof. Limit penetration
        // independently so instruments below the header stay seated.
        // Include the derivative of the vertical mask in the normal.
        let drop=mark.y-p.y;
        let t=clamp((drop-.055)/.275,0.,1.);
        let shell=1.-t*t*(3.-2.*t);
        let rise=6.*t*(1.-t)/.275;
        let span=min(s.radius,.53);
        let delta=depth*f*span;
        let slope3=grad*(shell*span/s.radius)+vec3f(0.,rise*delta,0.);
        return Crease(s.axis*(delta*shell),slope3,s.axis);
    }
    return Crease(s.axis*(depth*f*s.radius),grad,s.axis);
}
// A loose bumper stays attached at the fenders. Weight only the shallow,
// lower end band in the hit frame. Smooth ramps keep the joint continuous
// across painted trim, grille, fasteners and separate draw calls.
fn loose_lip(rest:vec3f, mark:vec4f) -> Crease {
    let s=decode_press(mark.w);
    if is_scratch(mark.w) || s.axis.z==0. || s.strength<=.48 || s.radius<.60 { return Crease(); }
    let d=rest-mark.xyz;
    let width=clamp(s.radius*.93,.65,1.45);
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
    let a=loose_lip(rest,obj.wind);
    if obj.previous_wind.w<0. {
        let b=loose_lip(rest,obj.previous_wind);
        if b.offset.y<a.offset.y { return b; }
    }
    return a;
}
// Mounted wheels use -1, distinct from all body presses (at most -32).
// wind.xy is the compressed patch vector in the rotating wheel frame,
// wind.z the unloaded radius. previous_wind.xy stores a fixed rim buckle
// and previous_wind.z the section width. Only the patch follows the road.
struct WheelShape {
    point:vec3f, jacobian:mat3x3f,
};
fn wheel_shape(p:vec3f,contact_vec:vec2f,radius:f32,rim:vec3f)->WheelShape {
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
    return WheelShape(pos,jac);
}
fn crushed_position(p:vec3f,obj:Instance) -> vec3f {
    let scale=axis_scale(obj.model);
    let rest=p*scale;
    if obj.wind.w==-1. {return wheel_shape(rest,obj.wind.xy,obj.wind.z,obj.previous_wind.xyz).point/scale;}
    var shift=crease(rest,obj.wind).offset;
    if obj.previous_wind.w<0. {shift+=crease(rest,obj.previous_wind).offset;}
    shift+=lip_motion(rest,obj).offset*(1.+obj.previous[1].w);
    return p+shift/scale;
}
struct BentFrame {
    point:vec3f, normal:vec3f, tangent:vec3f,
};
fn crushed_frame(v:Vertex,obj:Instance)->BentFrame {
    let scale=axis_scale(obj.model);
    let rest=v.pos*scale;
    if obj.wind.w==-1. {
        let wheel=wheel_shape(rest,obj.wind.xy,obj.wind.z,obj.previous_wind.xyz);
        let j=wheel.jacobian;
        let n=mat3x3f(cross(j[1],j[2]),cross(j[2],j[0]),cross(j[0],j[1]))*(v.normal/scale);
        return BentFrame(wheel.point/scale,n*scale,(j*(v.tangent.xyz*scale))/scale);
    }
    let a=crease(rest,obj.wind);
    var b=Crease();
    if obj.previous_wind.w<0. {b=crease(rest,obj.previous_wind);}
    let lip=lip_motion(rest,obj);
    let rebound=1.+obj.previous[1].w;
    // Jacobian of rest + displacement. Its cofactor transforms the normal.
    let x=vec3f(1.,0.,0.)+a.direction*a.gradient.x+b.direction*b.gradient.x+lip.direction*(lip.gradient.x*rebound);
    let y=vec3f(0.,1.,0.)+a.direction*a.gradient.y+b.direction*b.gradient.y+lip.direction*(lip.gradient.y*rebound);
    let z=vec3f(0.,0.,1.)+a.direction*a.gradient.z+b.direction*b.gradient.z+lip.direction*(lip.gradient.z*rebound);
    let n=mat3x3f(cross(y,z),cross(z,x),cross(x,y))*(v.normal/scale);
    let t=mat3x3f(x,y,z)*(v.tangent.xyz*scale);
    return BentFrame(v.pos+(a.offset+b.offset+lip.offset*rebound)/scale,n*scale,t/scale);
}

// Scraped primer, exposed metal and parallel score lines. Coordinates come
// from the moving part, not the screen, world origin or an artist UV set.
fn scuff(p:vec3f,mark:vec4f)->vec2f {
    let s=decode_press(mark.w);
    if is_scratch(mark.w) {
        let along=select(vec3f(0.,0.,1.),vec3f(1.,0.,0.),s.axis.z!=0.);
        let delta=p-mark.xyz;
        let rise=abs(cross(s.axis,along));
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
        let depth=feather*edge*sqrt(s.strength);
        let bare=saturate(cut*(.81+.55*scratches)+.94*scratches);
        return vec2f(depth*(.19+.81*bare),depth*cut*smoothstep(.29,.81,fleck));
    }
    let d=(p-mark.xyz)/s.radius;
    let rr=dot(d,d);
    if rr>1. {return vec2f(0.);}
    // Project in the local contact plane. A single diagonal projection
    // would stretch a paint chip over the entire side of the car.
    var uv=vec2f(dot(d,vec3f(.94,.27,-.48)),dot(d,vec3f(.21,-.63,.86)));
    if s.axis.x!=0. {uv=d.zy+vec2f(.14,-.16)*d.yz;}
    if roof_load(mark.w) {uv=d.xz;}
    let mottling=noise(uv*vec2f(8.,12.));
    let chip=noise(uv*vec2f(66.,91.));
    let flakes=noise(uv*vec2f(172.,205.));
    let stroke=noise(vec2f(uv.x*29.,(uv.y+.002*mottling)*245.));
    let wear=select(1.,.76,s.axis.x!=0.);
    let skin=1.-smoothstep(.08,.26,mark.y-p.y);
    let cover=(1.-smoothstep(.03,.86,rr))*s.strength*select(wear,.51*skin,roof_load(mark.w));
    let cut=.41*mottling+.32*chip+.27*flakes;
    // Broken, irregular islands of missing paint. Only a few long scores
    // catch the light; leave sound paint on the folds between them.
    let worn=smoothstep(.62,.76,cut+.19*cover);
    let scrape=smoothstep(.79,.97,stroke+.06*chip)*smoothstep(.22,.61,mottling);
    return vec2f(cover*saturate(.27+worn*1.55+scrape), cover*(.67*scrape+.23*worn*flakes));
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
    if obj.previous_wind.w<0. { marks=max(marks,scuff(local,obj.previous_wind)); }
    return marks;
}
