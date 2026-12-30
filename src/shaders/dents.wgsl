// Permanent, part-local impact marks. Rigid parts share the two unused bend
// vectors. The negative tag cannot be emitted by a plant or a rigid default.
// Packing is defined in physics/vehicle/damage/dents.rs.
struct Stamp {
    axis:vec3f, radius:f32, strength:f32,
};
fn decode_press(w:f32) -> Stamp {
    let word=u32(-w);
    var axis=vec3f(0.);
    axis[(word>>1u)&3u]=select(1.,-1.,(word&1u)!=0u);
    return Stamp(axis, f32(word>>3u)*.01, fract(-w)/.875);
}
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
    let depth=.25+dot(weight,ridge);
    let slope=-2.*x*sharp*weight*ridge*ridge;
    let f=rim*rim*s.strength;
    let grad=(a*slope.x+b*slope.y)*f-4.*d*(rim*s.strength*depth);
    return Crease(s.axis*(depth*f*s.radius),grad,s.axis);
}
fn crushed_position(p:vec3f,obj:Instance) -> vec3f {
    let scale=axis_scale(obj.model);
    let rest=p*scale;
    var shift=crease(rest,obj.wind).offset;
    if obj.previous_wind.w<0. {shift+=crease(rest,obj.previous_wind).offset;}
    return p+shift/scale;
}
struct BentFrame {
    point:vec3f, normal:vec3f, tangent:vec3f,
};
fn crushed_frame(v:Vertex,obj:Instance)->BentFrame {
    let scale=axis_scale(obj.model);
    let rest=v.pos*scale;
    let a=crease(rest,obj.wind);
    var b=Crease();
    if obj.previous_wind.w<0. {b=crease(rest,obj.previous_wind);}
    // Jacobian of rest + displacement. Its cofactor transforms the normal.
    let x=vec3f(1.,0.,0.)+a.direction*a.gradient.x+b.direction*b.gradient.x;
    let y=vec3f(0.,1.,0.)+a.direction*a.gradient.y+b.direction*b.gradient.y;
    let z=vec3f(0.,0.,1.)+a.direction*a.gradient.z+b.direction*b.gradient.z;
    let n=mat3x3f(cross(y,z),cross(z,x),cross(x,y))*(v.normal/scale);
    let t=mat3x3f(x,y,z)*(v.tangent.xyz*scale);
    return BentFrame(v.pos+(a.offset+b.offset)/scale,n*scale,t/scale);
}

// Scraped primer, exposed metal and parallel score lines. Coordinates come
// from the moving part, not the screen, world origin or an artist UV set.
fn scuff(p:vec3f,mark:vec4f)->vec2f {
    let s=decode_press(mark.w);
    let d=(p-mark.xyz)/s.radius;
    let rr=dot(d,d);
    if rr>1. {return vec2f(0.);}
    let uv=vec2f(dot(d,vec3f(.94,.27,-.48)),dot(d,vec3f(.21,-.63,.86)));
    let mottling=noise(uv*vec2f(8.,12.));
    let chip=noise(uv*vec2f(66.,91.));
    let flakes=noise(uv*vec2f(172.,205.));
    let stroke=noise(vec2f(uv.x*29.,(uv.y+.002*mottling)*245.));
    let cover=(1.-smoothstep(.03,.86,rr))*s.strength;
    let cut=.41*mottling+.32*chip+.27*flakes;
    // Broken, irregular islands of missing paint. Only a few long scores
    // catch the light; leave sound paint on the folds between them.
    let worn=smoothstep(.62,.76,cut+.19*cover);
    let scrape=smoothstep(.79,.97,stroke+.06*chip)*smoothstep(.22,.61,mottling);
    return vec2f(cover*saturate(.27+worn*1.55+scrape), cover*(.67*scrape+.23*worn*flakes));
}
fn abrasions(obj:Instance,world:vec3f)->vec2f {
    let axes=mat3x3f(obj.model[0].xyz,obj.model[1].xyz,obj.model[2].xyz);
    let local=transpose(axes)*(world-obj.model[3].xyz)/axis_scale(obj.model);
    var marks=scuff(local,obj.wind);
    if obj.previous_wind.w<0. { marks=max(marks,scuff(local,obj.previous_wind)); }
    return marks;
}
