@group(2) @binding(11) var air_volume:texture_3d<f32>;

fn air_light(p:vec3f,pixel:vec2f,surface:vec3f)->vec4f {
    if frame.weather.z==0. {return simple_air(p,pixel,surface);}
    let path=p-frame.eye.xyz;
    let dist=length(path);
    let size=vec3f(textureDimensions(air_volume));
    // The environment sampler wraps horizontally. Keep the first and last
    // half texels inside the view instead of bleeding across opposite edges.
    let border=.5/size.xy;
    let xy=clamp(pixel*frame.viewport.xy,border,1.-border);
    let z=(.5+layer_fraction(dist)*(size.z-1.))/size.z;
    let air=textureSampleLevel(air_volume,linear_sampler,vec3f(xy,z),0.);
    let nearby=vec4f(air.a*surface+air.rgb,air.a);
    if dist<=18. {return nearby;}
    return mix(nearby,vec4f(background(path/dist),0.),smoothstep(18.,110.,dist));
}
