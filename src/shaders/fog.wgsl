@group(0) @binding(1) var atlas:texture_depth_2d_array;
@group(0) @binding(2) var shadow_filter:sampler_comparison;
@group(0) @binding(3) var clouds:texture_2d<f32>;
@group(0) @binding(4) var linear_sampler:sampler;
@group(0) @binding(5) var volume:texture_storage_3d<rgba16float,write>;

fn sun_visible(p:vec3f)->f32 {
    var q=(frame.shadows[0]*vec4f(p,1.)).xyz;
    var level=0;
    if max(abs(q.x),abs(q.y))>.96 {
        q=(frame.shadows[1]*vec4f(p,1.)).xyz;
        level=1;
        if max(abs(q.x),abs(q.y))>.96 {
            q=(frame.shadows[2]*vec4f(p,1.)).xyz;
            level=2;
        }
    }
    if max(abs(q.x),abs(q.y))>1. || q.z<=0. || q.z>=1. {return 1.;}
    return textureSampleCompareLevel(atlas,shadow_filter,q.xy*vec2f(.5,-.5)+.5,level,q.z-.000018);
}

fn phase(mu:f32,g:f32)->f32 {
    let x=1.+g*g-2.*g*mu;
    return (1.-g*g)/(4.*PI*x*sqrt(x));
}

@compute @workgroup_size(8,8)
fn integrate_air(@builtin(global_invocation_id) id:vec3u) {
    let size=textureDimensions(volume);
    if any(id.xy>=size.xy) {return;}
    let uv=(vec2f(id.xy)+.5)/vec2f(size.xy);
    let h=frame.inv_clip*vec4f(uv*vec2f(2.,-2.)+vec2f(-1.,1.),.5,1.);
    let origin=frame.eye.xyz;
    let ray=normalize(h.xyz/h.w-origin);
    let sun=frame.sunlight.xyz;
    let mu=clamp(dot(ray,sun),-1.,1.);
    let day=smoothstep(.04,.45,sun.y);
    let sky=mix(vec3f(.054,.029,.021),vec3f(.028,.043,.072),day)
        *frame.sunlight.w*smoothstep(-.1,.11,sun.y);
    // Favor forward scattering. At side angles keep the short air path
    // in front of dark and highly polished objects clear.
    let alignment=smoothstep(.05,.86,mu);
    let canopy=smoothstep(.08,.65,frame.eye.w);
    // Diffuse skylight in the shaded air is cooler than the sun shafts.
    let undergrowth=sky*mix(vec3f(1.),vec3f(2.55,2.95,2.45),day);
    let sunlight=solar_flux(frame.sunlight)*(.78*phase(mu,.70)+.22*phase(mu,.23))
        *mix(.32,1.,alignment);
    let start=cloud_sun(origin);
    let end=cloud_sun(origin+ray*AIR_RANGE);
    let seed=fract(52.982*fract(dot(vec2f(id.xy),vec2f(.06711056,.00583715))));
    let jitter=fract(seed+frame.panorama.z*.618034);
    let steps=f32(size.z-1u);
    var color=vec3f(0.);
    var trans=1.;
    var prev=0.;
    textureStore(volume,vec3u(id.xy,0u),vec4f(0.,0.,0.,1.));
    for(var i=1u;i<size.z;i++){
        let t=layer_distance_m(f32(i)/steps);
        let len=t-prev;
        let mid=.5*(t+prev);
        let p=origin+ray*mid;
        let altitude=max(0.,p.y+frame.phase.w);
        let near=mix(.22,.78,alignment);
        let layer=exp(-.185*altitude);
        let woods=canopy*smoothstep(4.,13.,mid)*(1.-smoothstep(1.,4.,altitude));
        // An open stretch of water has no forest understory. Keep low
        // mist over the surface, without filling the basin with shafts.
        var density=(.0015+.009*layer)*mix(near,1.,smoothstep(1.,7.,mid))+.016*layer*woods;
        if frame.river.x==0. && any(frame.lake_axes!=vec4f(0.)) {
            density*=mix(.135,1.,smoothstep(.94,1.72,basin_radius(p)));
        }
        if abs(frame.sea.z)>1.5 {density*=.32;}
        let ds=1.-exp(-density*len);
        // Two stratified shadow tests per slab. Only occlusion is jittered,
        // so uniform illumination stays stable even before TAA resolves.
        let point=origin+ray*(prev+.5*len*jitter);
        var lit=0.;
        if frame.sunlight.w!=0. {
            lit=.5*(sun_visible(point)+sun_visible(point+ray*(.5*len)));
        }
        let beam=lit*mix(start,end,mid/AIR_RANGE);
        let scattered=mix(sky,undergrowth,woods)+sunlight*beam;
        color+=trans*ds*scattered;
        trans*=1.-ds;
        textureStore(volume,vec3u(id.xy,i),vec4f(color,trans));
        prev=t;
    }
}
