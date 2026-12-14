// A repeatable, tileable 3D volume. No CPU random source or image assets.
@group(0) @binding(0) var field: texture_storage_3d<rgba8unorm,write>;
fn scramble(x:u32)->u32 {
    var v=x;
    v=(v^(v>>16u))*0x7feb352du;
    v=(v^(v>>15u))*0x846ca68bu;
    return v^(v>>16u);
}
fn random(cell:vec3i, period:i32)->vec3f {
    let q=vec3u((cell+vec3i(period))%vec3i(period));
    let v=scramble(q.x+q.y*8191u+q.z*65537u);
    return vec3f(vec3u(v,v>>10u,v>>20u)&vec3u(1023u))/1023.;
}
fn value(p:vec3f,period:i32)->f32 {
    let x=p*f32(period);
    let a=vec3i(floor(x));
    let f=fract(x);
    let s=f*f*(3.-2.*f);
    var sum=0.;
    for(var i=0u;i<8u;i++){
        let bit=vec3u(i,i>>1u,i>>2u)&vec3u(1u);
        let w=mix(1.-s,s,vec3f(bit));
        sum+=w.x*w.y*w.z*random(a+vec3i(bit),period).x;
    }
    return sum;
}
fn cells(p:vec3f,period:i32)->f32 {
    let x=p*f32(period);
    let a=vec3i(floor(x));
    let f=fract(x);
    var d=1.;
    for(var k=-1;k<=1;k++){
        for(var j=-1;j<=1;j++){
            for(var i=-1;i<=1;i++){
                let step=vec3i(i,j,k);
                let delta=random(a+step,period)+vec3f(step)-f;
                d=min(d,dot(delta,delta));
            }
        }
    }
    return 1.-sqrt(d);
}
@compute @workgroup_size(4,4,4)
fn bake(@builtin(global_invocation_id) id:vec3u) {
    let p=(vec3f(id)+.5)/vec3f(textureDimensions(field));
    let v4=value(p,4);
    let v8=value(p,8);
    let v16=value(p,16);
    let v32=value(p,32);
    let w8=cells(p,8);
    let w16=cells(p,16);
    let w32=cells(p,32);
    let base=.51*v4+.265*v8+.145*v16+.08*v32;
    let billow=.52*w8+.31*w16+.17*w32;
    textureStore(field,vec3i(id),vec4f(base,billow,.6*w16+.4*w32,v4));
}
