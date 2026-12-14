// Angular cone filter for rough reflections and sunlight over the solar disc.
@group(0) @binding(0) var source:texture_2d<f32>;
@group(0) @binding(1) var linear:sampler;
@group(0) @binding(2) var dest:texture_storage_2d<rgba16float,write>;
@compute @workgroup_size(8,8)
fn reduce(@builtin(global_invocation_id) id:vec3u){
    let size=textureDimensions(dest);
    if any(id.xy>=size) {return;}
    let uv=(vec2f(id.xy)+.5)/vec2f(size);
    textureStore(dest,vec2i(id.xy),textureSampleLevel(source,linear,uv,0.));
}
