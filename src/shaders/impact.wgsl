// Instance centres and billboard axes are already in homogeneous clip space.
struct Sprite { center: vec4f, axes: vec4f, data: vec4f };
@group(0) @binding(0) var<storage, read> instances:array<Sprite>;
@group(0) @binding(1) var scene_depth:texture_depth_2d;
struct Varying {
    @builtin(position) position:vec4f,
    @location(0) uv:vec2f,
    @location(1) @interpolate(flat) data:vec4f,
    @location(2) @interpolate(flat) metres:f32
};
@vertex fn vertex(@builtin(vertex_index) i:u32,@builtin(instance_index) j:u32)->Varying {
    let p=instances[j];
    let uv=array<vec2f,6>(vec2f(-1,-1),vec2f(1,-1),vec2f(-1,1),vec2f(-1,1),vec2f(1,-1),vec2f(1,1))[i];
    let pos=p.center.xy+p.axes.xy*uv.x+p.axes.zw*uv.y;
    return Varying(vec4f(pos,p.center.zw),uv,p.data,p.center.w);
}

fn hash2(x:vec2f)->f32 {
    let v=fract(x.xyx*vec3f(.1031,.103,.0973));
    let p=v+dot(v,v.yzx+33.33);
    return fract((p.x+p.y)*p.z);
}
fn turbulence(q:vec2f)->f32 {
    let a=floor(q);
    let f=fract(q);
    let t=f*f*(3.-2.*f);
    return mix(mix(hash2(a),hash2(a+vec2f(1,0)),t.x),
               mix(hash2(a+vec2f(0,1)),hash2(a+1.),t.x),t.y);
}
@fragment fn plume(v:Varying)->@location(0) vec4f {
    let r=dot(v.uv,v.uv);
    if r>=1. {discard;}
    let age=v.data.x;
    let seed=v.data.y;
    let kind=v.data.z;
    let radius=v.data.w;
    // Reverse-Z, matching renderer::perspective. Fade through the visible
    // front of the volume, never over the silhouette of a closer object.
    let z=textureLoad(scene_depth,vec2i(v.position.xy),0);
    let distance=25./(.05+499.95*z);
    let h=min(radius*.53,1.15);
    let fade=smoothstep(-h,h,distance-v.metres)*(1.-smoothstep(.67,1.,age));
    if fade<=0. {discard;}
    if kind>2.5 {
        return vec4f(vec3f(30.,8.,.63)*fade*pow(1.-r,2.)*(1.-age),0.);
    }
    if kind>1.5 {
        return vec4f(vec3f(18.,5.2,1.45)*fade*pow(1.-r,5.)*pow(1.-age,2.),0.);
    }
    let a=seed*6.283185+(seed-.5)*age*2.;
    let uv=mat2x2f(cos(a),sin(a),-sin(a),cos(a))*v.uv;
    let p=uv*3.3+vec2f(37.*seed,11.*seed-age*1.25);
    let n=turbulence(p);
    let flow=vec2f(n-.5,turbulence(p.yx+4.2)-.5);
    let q=p*2.18+flow*1.7-age*.72;
    let value=.48*n+.28*turbulence(q)+.16*turbulence(q.yx*2.38+age)+.08*turbulence(q*5.23);
    let density=max(0.,1.-r+1.25*(value-.66));
    if kind>.5 {
        let heat=saturate((value*.9+.55*(1.-r))*(1.-age*.8));
        let flame=mix(vec3f(1.2,.035,.008),vec3f(9.,1.18,.042),smoothstep(0.,.72,heat))
                 +vec3f(16.,9.,1.65)*smoothstep(.5,1.,heat);
        let alpha=fade*smoothstep(.01,.61,density)*smoothstep(.0,.36,heat)*(1.-smoothstep(.56,1.,r));
        return vec4f(flame*alpha,alpha*.91);
    }
    let scattering=mix(vec3f(.008,.009,.013),vec3f(.19,.177,.16),
                    saturate(value*.5+.22*v.uv.y+.46*age));
    let alpha=fade*smoothstep(.05,.76,density)*(1.-smoothstep(.56,1.,r))*.62;
    return vec4f(scattering*alpha,alpha);
}
