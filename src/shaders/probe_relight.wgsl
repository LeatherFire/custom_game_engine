// The capture pass has completed. Read the validated counts as ordinary
// integers so the compute threads need no atomic access to the header.
struct SampleList {
    count:u32,
    overflow:u32,
    entries:array<StoredSample>,
};
@group(1) @binding(0) var<storage,read_write> recorded:SampleList;

fn load3(v:array<f32,3>)->vec3f { return vec3f(v[0],v[1],v[2]); }

@compute @workgroup_size(64)
fn relight(@builtin(global_invocation_id) id:vec3u) {
    if id.x>=recorded.count {return;}
    let s=recorded.entries[id.x];
    light_sample(SurfaceSample(load3(s.world),s.key&0x7fffffffu,
        load3(s.normal),s.key>>31u,load3(s.diffuse),load3(s.emission)));
}
