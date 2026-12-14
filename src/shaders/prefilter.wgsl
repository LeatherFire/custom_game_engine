// Six GGX roughness levels and a final cosine-weighted diffuse hemisphere.
@group(0) @binding(0) var source: texture_2d<f32>;
@group(0) @binding(1) var linear: sampler;
const PI=3.14159265359;
struct Out {
    @builtin(position) position:vec4f,
    @location(0) uv:vec2f,
    @location(1) @interpolate(flat) level:u32,
}
@vertex fn vertex(@builtin(vertex_index) i:u32,@builtin(instance_index) mip:u32)->Out{
    let uv=vec2f(f32((i<<1u)&2u),f32(i&2u));
    return Out(vec4f(uv*vec2f(2.,-2.)+vec2f(-1.,1.),0.,1.),uv,mip);
}
@fragment fn filter_env(input:Out)->@location(0) vec4f{
    let uv=input.uv;
    let mip=input.level;
    if mip==0u {return textureSampleLevel(source,linear,uv,0.);}
    let lon=2.*PI*(uv.x-.5);
    let lat=PI*(.5-uv.y);
    let n=vec3f(sin(lon)*cos(lat),sin(lat),cos(lon)*cos(lat));
    let tangent=vec3f(cos(lon),0.,-sin(lon));
    let bitangent=cross(n,tangent);
    let rough=pow(f32(mip)/6.,1.45);
    let a2=pow(rough,4.);
    let samples=min(512u,8u<<mip);
    var sum=vec3f(0.);
    var weight=0.;
    for(var j=0u;j<samples;j++){
        let v=(f32(j)+.5)/f32(samples);
        let phi=6.2831853*f32(reverseBits(j))/4294967296.;
        let z=select(sqrt((1.-v)/(1.+(a2-1.)*v)),sqrt(1.-v),mip==7u);
        let h=z*n+sqrt(max(0.,1.-z*z))*(tangent*cos(phi)+bitangent*sin(phi));
        let l=select(2.*z*h-n,h,mip==7u);
        let k=select(max(dot(n,l),0.),1.,mip==7u);
        let coord=vec2f(.5+atan2(l.x,l.z+.0000001)/(2.*PI),.5-asin(clamp(l.y,-1.,1.))/PI);
        sum+=textureSampleLevel(source,linear,coord,0.).rgb*k;
        weight+=k;
    }
    return vec4f(sum/max(weight,.001),1.);
}
