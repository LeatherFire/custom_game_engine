@group(2) @binding(5) var probe_irradiance:texture_2d<f32>;
@group(2) @binding(6) var probe_moments:texture_2d<f32>;

fn field_weight(p:vec3f)->f32 {
    if frame.grid.w==0. {return 0.;}
    let q=(p-frame.grid.xyz)/frame.grid.w;
    let edge=min(q,vec3f(GRID)-1.-q);
    return smoothstep(0.,1.5,min(edge.x,min(edge.y,edge.z)));
}

// Trilinear interpolation with a normal bias and visibility estimates.
// Distance moments suppress samples on the opposite side of a wall.
fn probe_light(p:vec3f,n:vec3f)->vec4f {
    let dims=vec2f(textureDimensions(probe_irradiance));
    let receiver=(p-frame.grid.xyz)/frame.grid.w+n*.17;
    let base=clamp(floor(receiver),vec3f(0.),vec3f(GRID)-2.);
    let fraction=saturate(receiver-base);
    let lobe=4.+3.*oct_encode(n);
    var total=0.;
    var result=vec4f(0.);
    for(var i=0u;i<8u;i++){
        let corner=vec3u(i,i>>1u,i>>2u)&vec3u(1u);
        let index=vec3u(base)+corner;
        let delta=receiver-vec3f(index);
        let d=max(.001,length(delta));
        let direction=delta/d;
        let normal_weight=smoothstep(-.12,.55,-dot(n,direction)+.17/d);
        let w=mix(1.-fraction,fraction,vec3f(corner));
        let tile=vec2f(tile_origin(index));
        let moments=textureSampleLevel(probe_moments,linear_sampler,(tile+4.+3.*oct_encode(direction))/dims,0.);
        let variance=max(.0005,moments.y-moments.x*moments.x);
        let error=max(0.,d-moments.x-.04);
        let visibility=variance/(variance+error*error);
        // d times the mean inverse distance estimates how far the
        // receiver lies beyond the harmonic hit distance. Fade this
        // extra rejection for probes close to the receiver plane to
        // avoid self-occlusion within the same coarse directional lobe.
        let wall=1.-smoothstep(.99,1.16,d*moments.w)*smoothstep(.29,.49,.17-dot(n,delta));
        let weight=wall*w.x*w.y*w.z*normal_weight*visibility*visibility*visibility*moments.z;
        result+=weight*textureSampleLevel(probe_irradiance,linear_sampler,(tile+lobe)/dims,0.);
        total+=weight;
    }
    // A receiver under an object can have all eight neighbours inside or
    // behind solids. Treating that case as open sky makes a bright grid
    // appear in contact shadows. Fade to sheltered fill as support vanishes.
    let missing=.055*(1.-smoothstep(0.,.24,total));
    return (result+vec4f(0.,0.,0.,.37)*missing)/(total+missing);
}
