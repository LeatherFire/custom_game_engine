// Capture all three projections, including hidden and back-facing surfaces.
struct SampleList {
    count:atomic<u32>,
    overflow:atomic<u32>,
    entries:array<StoredSample>,
};
fn store3(v:vec3f)->array<f32,3> { return array<f32,3>(v.x,v.y,v.z); }
@group(3) @binding(0) var<storage,read_write> recorded:SampleList;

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

fn surface_input(v:Projection) -> SurfaceSample {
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
    let thin=mat.pbr.w>.5 && mat.pbr.z>=0.;
    let diffuse=base.rgb*objects[v.instance].tint.rgb*(1.-metal);
    return SurfaceSample(v.world,cell_index(vec3u(cell)),n,u32(thin),diffuse,emission);
}

@fragment fn cache_surface(v:Projection) -> @location(0) f32 {
    light_sample(surface_input(v));
    return 0.;
}

@fragment fn record_surface(v:Projection) -> @location(0) f32 {
    let sample=surface_input(v);
    let capacity=arrayLength(&recorded.entries);
    let index=atomicAdd(&recorded.count,1u);
    if index<capacity {
        recorded.entries[index]=StoredSample(store3(sample.world),store3(sample.normal),
            store3(sample.diffuse),store3(sample.emission),sample.cell|(sample.thin<<31u));
    } else if index==capacity {
        atomicStore(&recorded.overflow,1u);
    }
    // The current frame always gets full lighting, even on overflow.
    light_sample(sample);
    return 0.;
}
