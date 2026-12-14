@group(2) @binding(7) var clouds:texture_2d<f32>;
// Build a camera-independent surface cache. Project each triangle along all
// three axes, so hidden and back-facing geometry can also intercept rays.
@group(2) @binding(0) var<storage,read_write> surfaces:array<atomic<u32>>;
@group(2) @binding(1) var cascades:texture_depth_2d_array;
@group(2) @binding(2) var shadow_filter:sampler_comparison;
@group(2) @binding(3) var linear_sampler:sampler;
@group(2) @binding(4) var panorama:texture_2d<f32>;

struct Projection {
    @builtin(position) position:vec4f,
    @location(0) world:vec3f,
    @location(1) normal:vec3f,
    @location(2) uv:vec2f,
    @location(3) @interpolate(flat) instance:u32,
    @location(4) color:vec4f,
};
@vertex fn project_surface(v:Vertex,@builtin(instance_index) index:u32) -> Projection {
    let obj=objects[index/3u];
    let m=mat3x3f(obj.model[0].xyz,obj.model[1].xyz,obj.model[2].xyz);
    let inv=1./max(vec3f(dot(m[0],m[0]),dot(m[1],m[1]),dot(m[2],m[2])),vec3f(.000001));
    let n=normalize(m*(v.normal*inv));
    let p=(obj.model*vec4f(v.pos,1.)).xyz;
    let q=((p-frame.grid.xyz)*(10./frame.grid.w)+4.5)/vec3f(CELLS);
    let axis=index%3u;
    let uv=select(select(q.xy,q.yz,axis==1u),q.zx,axis==2u);
    return Projection(vec4f(uv*2.-1.,.5,1.),p,n,v.uv,index/3u,v.color);
}

@fragment fn cache_surface(v:Projection) -> @location(0) f32 {
    let base=base_color(v.uv,v.color);
    let dx=dpdx(v.uv);
    let dy=dpdy(v.uv);
    let cell=floor((v.world-frame.grid.xyz)*(10./frame.grid.w)+4.5);
    if any(cell<vec3f(0.)) || any(cell>=vec3f(CELLS)) || base.a<mat.pbr.z {discard;}
    // Avoid fetching maps for discarded texels and non-metallic plants.
    var metal=0.;
    if mat.pbr.x>0. {
        metal=textureSampleGrad(mr_tex,textures,v.uv,dx,dy).b*mat.pbr.x*objects[v.instance].params.x;
    }
    var emission=mat.emissive.rgb;
    if mat.emissive.w>0. {
        emission*=textureSampleGrad(emissive_tex,textures,v.uv,dx,dy).rgb;
    }
    let n=normalize(v.normal);
    let cos_l=dot(n,frame.sunlight.xyz);
    let thin=mat.pbr.w>.5 && mat.pbr.z>=0.;
    let nl=select(max(0.,cos_l),abs(cos_l)*.65,thin);
    let point=v.world+select(n,-n,thin && cos_l<0.)*.012;
    var q=(frame.shadows[0]*vec4f(point,1.)).xyz;
    var level=0;
    if max(abs(q.x),abs(q.y))>.96 {
        q=(frame.shadows[1]*vec4f(point,1.)).xyz;
        level=1;
    }
    let vis=textureSampleCompareLevel(cascades,shadow_filter,q.xy*vec2f(.5,-.5)+.5,level,q.z-.00003);
    let lit=solar_flux(frame.sunlight)*(nl*vis/PI)*cloud_sun(v.world);
    let sky_uv=vec2f(atan2(n.x,n.z+.0000001)/(2.*PI)+frame.panorama.x,.5-asin(clamp(n.y,-1.,1.))/PI);
    var fill=textureSampleLevel(panorama,linear_sampler,sky_uv,7.).rgb*(.43*smoothstep(-.10,.33,frame.sunlight.y)*frame.sunlight.w);
    if frame.panorama.w>0. {
        let incoming=probe_light(v.world,n);
        let weight=field_weight(v.world);
        fill=fill*mix(1.,incoming.a,weight)+.74*weight*incoming.rgb;
    }
    let outgoing=emission+base.rgb*objects[v.instance].tint.rgb*(1.-metal)*(lit+fill);
    // RGB uses a square-root encoding. Store the dominant face for back-hit
    // rejection, plus a brightness rank to resolve collisions deterministically.
    let a=abs(n);
    let axis=select(select(2u,1u,a.y>a.z),0u,a.x>=max(a.y,a.z));
    let face=select(1u+axis*2u+u32(n[axis]<0.),7u,thin);
    let rgb=pack4x8unorm(vec4f(sqrt(clamp(outgoing*.25,vec3f(0.),vec3f(1.))),0.));
    let rank=u32(31.*sqrt(saturate(dot(outgoing,vec3f(.21,.72,.07))*.5)));
    atomicMax(&surfaces[cell_index(vec3u(cell))],rgb|(face<<24u)|(rank<<27u));
    return 0.;
}
