@group(0) @binding(0) var source_level:texture_2d_array<f32>;
@group(0) @binding(1) var next_level:texture_storage_2d_array<rgba16float,write>;
@compute @workgroup_size(8,8)
fn reduce_map(@builtin(global_invocation_id) id:vec3u) {
    if any(id.xy>=textureDimensions(next_level)){return;}
    let p=id.xy*2u;
    let a=textureLoad(source_level,p,id.z,0)+textureLoad(source_level,p+vec2u(1,0),id.z,0);
    let b=textureLoad(source_level,p+vec2u(0,1),id.z,0)+textureLoad(source_level,p+vec2u(1,1),id.z,0);
    textureStore(next_level,id.xy,id.z,.25*(a+b));
}
