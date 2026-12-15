// The compositor is the boundary between wave sources and optics. Local
// interactions can be applied here before deriving normals and whitecaps.
@group(0) @binding(0) var<uniform> clock:vec4f;
@group(0) @binding(1) var<storage,read> field:array<vec4f>;
@group(0) @binding(2) var<storage,read_write> history:array<vec4f>;
@group(0) @binding(3) var dest:texture_storage_2d_array<rgba16float,write>;
fn offset(p:vec2u,layer:u32)->u32 {
    return (p.y&255u)*256u+(p.x&255u)+layer*65536u;
}
fn wave_at(p:vec2u,layer:u32)->vec3f {
    return field[offset(p,layer)].xyz;
}
@compute @workgroup_size(8,8)
fn compose(@builtin(global_invocation_id) id:vec3u) {
    let p=id.xy;
    let i=offset(p,id.z);
    let h=field[i];
    let k=128./OCEAN_WIDTH[id.z];
    let x=(wave_at(p+vec2u(1,0),id.z)-wave_at(p+vec2u(255,0),id.z))*k;
    let z=(wave_at(p+vec2u(0,1),id.z)-wave_at(p+vec2u(0,255),id.z))*k;
    let det=(1.+x.y)*(1.+z.z)-z.y*x.z;
    let gradient=clamp(vec2f((1.+z.z)*x.x-x.z*z.x,
                              (1.+x.y)*z.x-z.y*x.x)/max(.21,det),vec2f(-1.7),vec2f(1.7));
    // A narrow aerated front leaves a wider, fading trail. Keep one history
    // per periodic layer. Filtering after thresholding preserves coverage.
    let low=vec3f(.62,.57,.44)[id.z];
    let white=1.-smoothstep(low,low+.24,det);
    let old=history[i];
    let foam=max(white,old.w*exp(-clock.z*vec3f(1.25,1.76,2.8)[id.z]));
    history[i]=vec4f(h.xyz,foam);
    textureStore(dest,p,id.z+6u,old);
    textureStore(dest,p,id.z,h);
    textureStore(dest,p,id.z+3u,vec4f(gradient,dot(gradient,gradient),foam));
}
