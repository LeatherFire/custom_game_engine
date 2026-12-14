// Orthographic AO map only. One group covers 32 x 32 texels. Each
// invocation reads sixteen depth samples, with adjacent lanes contiguous.
@group(0) @binding(0) var<storage,read_write> tiles:array<vec2f>;
@group(0) @binding(1) var layer:texture_depth_2d;
var<workgroup> nearest:atomic<u32>;
var<workgroup> farthest:atomic<u32>;

@compute @workgroup_size(8,8)
fn reduce_depth(@builtin(workgroup_id) group:vec3u, @builtin(local_invocation_id) id:vec3u) {
    let start=group.xy*32u+id.xy;
    var lo=1.;
    var hi=0.;
    for(var j=0u;j<4u;j++){
        for(var k=0u;k<4u;k++){
            let z=abs(textureLoad(layer,start+vec2u(k,j)*8u,0));
            lo=min(lo,z);
            hi=max(hi,z);
        }
    }
    // Positive float bits sort in the same order as depth. Use the
    // complement for the minimum since workgroup variables start at zero.
    atomicMax(&nearest,~bitcast<u32>(lo));
    atomicMax(&farthest,bitcast<u32>(hi));
    workgroupBarrier();
    if all(id.xy==vec2u(0u)) {
        tiles[group.x+64u*group.y]=vec2f(bitcast<f32>(~atomicLoad(&nearest)),bitcast<f32>(atomicLoad(&farthest)));
    }
}

// Separate dispatch and bind group. The largest floor disk covers at most
// .56 * 2048/16 = 71.68 texels (3 rings), the first two at most 18.56 (1).
// The sky footprint, including normal offset and bilinear neighbours, is
// at most (2.45 + .25) * 2048/48 + 1 = 116.2 texels (4 rings).
@group(0) @binding(1) var<storage,read_write> spans:array<vec4f>;
@compute @workgroup_size(8,8)
fn expand_bounds(@builtin(global_invocation_id) id:vec3u){
    var sky=vec2f(1.,0.);
    var outer=1.;
    var inner=1.;
    for(var y=-4;y<=4;y++){
        for(var x=-4;x<=4;x++){
            let t=clamp(vec2i(id.xy)+vec2i(x,y),vec2i(0),vec2i(63));
            let bounds=tiles[t.x+t.y*64];
            sky=vec2f(min(sky.x,bounds.x),max(sky.y,bounds.y));
            let distance=max(abs(x),abs(y));
            if distance<=3 {outer=min(outer,bounds.x);}
            if distance<=1 {inner=min(inner,bounds.x);}
        }
    }
    spans[id.x+64u*id.y]=vec4f(outer,inner,sky);
}
