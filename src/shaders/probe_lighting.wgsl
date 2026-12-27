@group(2) @binding(7) var clouds:texture_2d<f32>;
@group(2) @binding(0) var<storage,read_write> surfaces:array<atomic<u32>>;
@group(2) @binding(1) var cascades:texture_depth_2d_array;
@group(2) @binding(2) var shadow_filter:sampler_comparison;
@group(2) @binding(3) var linear_sampler:sampler;
@group(2) @binding(4) var panorama:texture_2d<f32>;

// Only camera- and light-independent inputs survive a relight. Keep full
// precision, including the world position used by the shadow filters.
struct SurfaceSample {
    world:vec3f, cell:u32,
    normal:vec3f, thin:u32,
    diffuse:vec3f,
    emission:vec3f,
};
// Scalar arrays avoid vec3 padding in storage. Cell indices fit in 22
// bits, so the high bit can carry the two-sided foliage flag. Emissive
// materials always take the live raster path, retaining the original precision.
struct StoredSample {
    world:array<f32,3>,
    normal:array<f32,3>,
    diffuse:array<f32,3>,
    key:u32,
};

// Competing fragments in the same voxel may swap rank as the sun moves.
// Both fresh and retained samples use this exact lighting and reduction.
fn light_sample(sample:SurfaceSample) {
    let n=sample.normal;
    // 1 = symmetric cutout, 2 = transmitted light on the opposite side.
    // Only the live pass can produce 2. The stored one-bit flag is unchanged.
    let thin=sample.thin==1u;
    let cos_l=dot(n,frame.sunlight.xyz);
    let nl=select(max(0.,cos_l),abs(cos_l)*.65,thin);
    var lit=vec3f(0.);
    if frame.sunlight.w!=0. {
        let point=sample.world+select(n,-n,thin && cos_l<0.)*.012;
        var q=(frame.shadows[0]*vec4f(point,1.)).xyz;
        var level=0;
        if max(abs(q.x),abs(q.y))>.96 {
            q=(frame.shadows[1]*vec4f(point,1.)).xyz;
            level=1;
        }
        let vis=textureSampleCompareLevel(cascades,shadow_filter,q.xy*vec2f(.5,-.5)+.5,level,q.z-.00003);
        lit=solar_flux(frame.sunlight)*(nl*vis/PI)*cloud_sun(sample.world);
    }
    let light_count=local_lights.count.x;
    for(var li=0u;li<light_count;li++){
        let source=local_lights.items[li];
        var hit=eval_local_light(source,sample.world);
        if all(hit.radiance==vec3f(0.)) {continue;}
        let c_l=dot(n,hit.dir);
        let l_nl=select(max(0.,c_l),abs(c_l)*.65,thin);
        if l_nl<=0. {continue;}
        if source.cone_pad.y>0. {
            hit.radiance*=local_visibility(source,sample.world,n,hit.dir,cascades,shadow_filter);
        }
        lit+=hit.radiance*(l_nl/PI);
    }
    let sky_uv=vec2f(atan2(n.x,n.z+.0000001)/(2.*PI)+frame.panorama.x,.5-asin(clamp(n.y,-1.,1.))/PI);
    var fill=textureSampleLevel(panorama,linear_sampler,sky_uv,7.).rgb*(.43*smoothstep(-.10,.33,frame.sunlight.y)*frame.sunlight.w);
    if frame.panorama.w>0. {
        let weight=field_weight(sample.world);
        if weight>0. {
            let incoming=probe_light(sample.world,n);
            fill=fill*mix(1.,incoming.a,weight)+.74*weight*incoming.rgb;
        }
    }
    let outgoing=sample.emission+sample.diffuse*(lit+fill);
    // RGB uses a square-root encoding. Store the dominant face for back-hit
    // rejection, plus a brightness rank to resolve collisions deterministically.
    let a=abs(n);
    let axis=select(select(2u,1u,a.y>a.z),0u,a.x>=max(a.y,a.z));
    let outgoing_normal=select(n,-n,sample.thin==2u);
    let face=select(1u+axis*2u+u32(outgoing_normal[axis]<0.),7u,thin);
    let rgb=pack4x8unorm(vec4f(sqrt(clamp(outgoing*.25,vec3f(0.),vec3f(1.))),0.));
    let rank=u32(31.*sqrt(saturate(dot(outgoing,vec3f(.21,.72,.07))*.5)));
    atomicMax(&surfaces[sample.cell],rgb|(face<<24u)|(rank<<27u));
}

// Free indices are independent of the payload at the same slot. One compute
// pass writes all free indices before the raster pass consumes any of them.
struct Slot {
    sample:StoredSample,
    free_index:u32,
};
struct SampleList {
    added:atomic<u32>,
    overflow:atomic<u32>,
    free_count:atomic<u32>,
    reserved_word:u32,
    entries:array<Slot>,
};
struct Renewal {
    shift:vec3i, end:u32,
    lo:vec3i, mode:u32, // 0 full or steady, 1 slide, 2 awaiting receipt
    hi:vec3i, padding:u32,
};
@group(2) @binding(8) var<uniform> renewal:Renewal;
const EMPTY_SLOT=0xffffffffu;
fn unpack_cell(key:u32)->vec3i {
    let i=key&0x7fffffffu;
    return vec3i(vec3u(i%CELLS.x,(i/CELLS.x)%CELLS.y,i/(CELLS.x*CELLS.y)));
}
fn in_volume(cell:vec3i)->bool {
    return all(cell>=vec3i(0)) && all(cell<vec3i(CELLS));
}
fn edited(cell:vec3i)->bool {
    return all(cell>=renewal.lo) && all(cell<renewal.hi);
}
// Both predicates use half-open integer cell boxes. A diagonal move takes
// the union of the entering slabs, never projecting their corner twice.
fn entering(cell:vec3i)->bool {
    return !in_volume(cell+renewal.shift) || edited(cell);
}
