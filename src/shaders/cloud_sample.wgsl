
fn cloud_light(d:vec3f,level:f32)->vec4f {
    let angle=atan2(d.x,d.z+.0000001)/(2.*PI)+.5;
    let elevation=asin(clamp(d.y,0.,1.))*2./PI;
    let uv=vec2f(angle,1.-1.58*elevation/(.58+elevation));
    return textureSampleLevel(clouds,linear_sampler,uv,level);
}

// Project transmission for a point in the scene onto the apparent middle
// of the layer. Average over the solar disc and keep some diffuse fill.
fn cloud_sun(p:vec3f)->f32 {
    if frame.weather.w==0. {return 1.;}
    let s=frame.sunlight.xyz;
    let delta=p-vec3f(frame.weather.x,-frame.phase.w,frame.weather.y);
    let ray=normalize(s+delta*(max(0.,s.y)/1750.));
    let transmission=cloud_light(ray,1.8).a;
    return mix(.28,1.,transmission);
}
