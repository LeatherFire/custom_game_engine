@group(1) @binding(0) var<storage,read_write> recorded:SampleList;
fn load3(v:array<f32,3>)->vec3f { return vec3f(v[0],v[1],v[2]); }

@compute @workgroup_size(64)
fn slide(@builtin(global_invocation_id) id:vec3u) {
    let i=id.x;
    if i>=renewal.end {return;}
    var key=recorded.entries[i].sample.key;
    if renewal.mode==1u {
        // Translate the existing integer cell, never re-quantize a rounded
        // fragment position. This preserves the thin-leaf flag and precision.
        let cell=unpack_cell(key)-renewal.shift;
        if key==EMPTY_SLOT || !in_volume(cell) || edited(cell) {
            recorded.entries[i].sample.key=EMPTY_SLOT;
            let hole=atomicAdd(&recorded.free_count,1u);
            recorded.entries[hole].free_index=i;
            return;
        }
        key=cell_index(vec3u(cell))|(key&0x80000000u);
        recorded.entries[i].sample.key=key;
    } else {
        if key==EMPTY_SLOT {return;}
        // New hits can already occupy old holes. Do not expose them before
        // validation. The raster pass still renders the complete missing area.
        if renewal.mode==2u && entering(unpack_cell(key)) {return;}
    }
    relight_slot(i,key);
}

// The common case has no free list updates, coordinate unpacking, or
// strip tests. Uploaded limits always refer to an acknowledged generation.
@compute @workgroup_size(64)
fn relight(@builtin(global_invocation_id) id:vec3u) {
    if id.x>=renewal.end {return;}
    let key=recorded.entries[id.x].sample.key;
    if key!=EMPTY_SLOT {relight_slot(id.x,key);}
}

fn relight_slot(i:u32,key:u32) {
    let s=recorded.entries[i].sample;
    light_sample(SurfaceSample(load3(s.world),key&0x7fffffffu,
        load3(s.normal),key>>31u,load3(s.diffuse),vec3f(0.)));
}
