// Each staggered ray has two radiance samples. Resolve all of them at the
// newest time shared by the entire sky instead of displaying 16 wind phases.
struct Blend { weights:array<vec4f,4> };
@group(0) @binding(0) var<uniform> blend:Blend;
@group(0) @binding(1) var<storage, read> history:array<vec4u>;
@group(0) @binding(2) var dest:texture_storage_2d<rgba16float,write>;
@compute @workgroup_size(8,8)
fn resolve(@builtin(global_invocation_id) id:vec3u) {
    let size=textureDimensions(dest);
    if any(id.xy>=size) {return;}
    let sample=history[id.y*size.x+id.x];
    let old=vec4f(unpack2x16float(sample.x),unpack2x16float(sample.y));
    let now=vec4f(unpack2x16float(sample.z),unpack2x16float(sample.w));
    let weight=blend.weights[id.y%4u][id.x%4u];
    textureStore(dest,vec2i(id.xy),mix(old,now,weight));
}
