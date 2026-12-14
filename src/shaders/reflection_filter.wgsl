// Each invocation filters a solid angle of the previous cube mip. Taps extend
// past face boundaries so that the six images act as one continuous sphere.
@group(0) @binding(0) var source: texture_cube<f32>;
@group(0) @binding(1) var linear: sampler;
@group(0) @binding(2) var result: texture_storage_2d_array<rgba16float, write>;

fn cube_ray(face:u32, uv:vec2f) -> vec3f {
    switch face {
        case 0u: {return vec3f(1.,-uv.y,-uv.x);}
        case 1u: {return vec3f(-1.,-uv.y,uv.x);}
        case 2u: {return vec3f(uv.x,1.,uv.y);}
        case 3u: {return vec3f(uv.x,-1.,-uv.y);}
        case 4u: {return vec3f(uv.x,-uv.y,1.);}
        default: {return vec3f(-uv.x,-uv.y,-1.);}
    }
}
@compute @workgroup_size(8,8)
fn blur(@builtin(global_invocation_id) id: vec3u) {
    let size = textureDimensions(result);
    if any(id.xy>=size) {return;}
    let width = f32(size.x);
    let dir = normalize(cube_ray(id.z,(2.*vec2f(id.xy)+1.)/width-1.));
    let axis = select(vec3f(0.,1.,0.),vec3f(1.,0.,0.),abs(dir.y)>.94);
    let right = normalize(cross(axis,dir));
    let up = cross(dir,right);
    var color = vec4f(0.);
    for (var i=0u;i<8u;i++) {
        let phi = (f32(i)+.5)*.78539816;
        let tap = dir + (cos(phi)*right + sin(phi)*up)*(.92/width);
        color += textureSampleLevel(source,linear,tap,0.);
    }
    textureStore(result,vec2i(id.xy),i32(id.z),color*.125);
}
