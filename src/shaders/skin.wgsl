// Match the split streams in vertices.rs. Each invocation owns one vertex,
// including its previous position. No atomics or readback between views.
struct Influence {
    joints: vec4u,
    weights: vec4f,
}
@group(0) @binding(0) var<storage, read> source: array<f32>;
@group(0) @binding(1) var<storage, read> influences: array<Influence>;
@group(0) @binding(2) var<storage, read> palette: array<mat4x4f>;
@group(0) @binding(3) var<storage, read_write> output: array<f32>;

fn read3(i: u32) -> vec3f {
    return vec3f(source[i],source[i+1u],source[i+2u]);
}
fn safe_unit(v:vec3f, fallback:vec3f) -> vec3f {
    let len=dot(v,v);
    return select(fallback, v*inverseSqrt(max(len,1e-20)), len>1e-20);
}

@compute @workgroup_size(64)
fn skin(@builtin(global_invocation_id) invocation: vec3u) {
    let i = invocation.x;
    let n = arrayLength(&influences);
    if i >= n { return; }
    let v = influences[i];
    let m = palette[v.joints.x]*v.weights.x + palette[v.joints.y]*v.weights.y
          + palette[v.joints.z]*v.weights.z + palette[v.joints.w]*v.weights.w;
    let p = 3u*i;
    let b = 6u*n + 7u*i;
    let dst = 3u*n + 7u*i;
    let position = m*vec4f(read3(p),1.0);
    // Inverse transpose up to a positive scale. Preserve handedness under
    // reflected transforms and keep a finite frame on a collapsed joint.
    let x = m[0].xyz;
    let y = m[1].xyz;
    let z = m[2].xyz;
    let cof = mat3x3f(cross(y,z), cross(z,x), cross(x,y));
    let sign_det = select(1.0,-1.0,dot(x,cof[0]) < 0.0);
    let normal = safe_unit((cof * read3(b))*sign_det, read3(b));
    let tangent = safe_unit(mat3x3f(x,y,z) * read3(b+3u), read3(b+3u));
    for (var k=0u;k<3u;k++) {
        output[10u*n+p+k] = output[p+k];
        output[p+k] = position[k];
        output[dst+k] = normal[k];
        output[dst+3u+k] = tangent[k];
    }
    output[dst+6u] = source[b+6u]*sign_det;
}
