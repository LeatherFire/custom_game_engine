@group(2) @binding(8) var room: texture_cube<f32>;
@group(2) @binding(9) var room_plane: texture_cube<f32>;
@group(2) @binding(10) var nearest_plane: sampler;

// Start with a continuous projection onto a room-sized sphere, clipped by
// the floor. A sharp reflection can refine that estimate using the actual
// plane equation. On rough surfaces the footprint spans many planes.
fn local_specular(p:vec3f, d:vec3f, r:f32, fallback:vec3f)->vec3f {
    if frame.reflection.w==0. || r>=.62 {return fallback;}
    let origin=p-frame.reflection.xyz;
    let dist=length(origin);
    if dist>=12. {return fallback;}
    let lateral=origin-d*dot(origin,d);
    let extent=max(5.6,1.35*dist);
    let travel=sqrt(max(.01,extent*extent-dot(lateral,lateral)))-dot(origin,d);
    var path=travel;
    if d.y<-.0001 && frame.ground.w> -9000. && p.y>frame.ground.w+.001 {
        path=min(travel,(frame.ground.w-p.y)/d.y);
    }
    let projected=origin+d*path;
    let distance2=dot(projected,projected);
    if distance2<1e-8 {return fallback;}
    let estimate=projected*inverseSqrt(distance2);
    var dir=estimate;
    // A short ray, e.g. down to the stone under a brass rim, sees only a
    // small patch of the captured surface. Convert its cone to cube space.
    var footprint=path*inverseSqrt(distance2);
    let sharp=1.-smoothstep(.075,.235,r);
    if sharp>0. {
        for(var i=0;i<2;i++){
            let plane=textureSampleLevel(room_plane,nearest_plane,dir,0.);
            let denom=dot(plane.xyz,d);
            if abs(denom)<.005 {break;}
            let t=(plane.w-dot(origin,plane.xyz))/denom;
            if t<=.025 || t>90. {break;}
            let point=origin+t*d;
            let span=max(length(point),.001);
            let corrected=point/span;
            // A large angular jump usually means the sample belongs to a
            // foreground edge rather than to the surface behind that edge.
            let valid=smoothstep(.82,.98,dot(corrected,estimate));
            dir=normalize(mix(estimate,corrected,sharp*valid));
            footprint=mix(path*inverseSqrt(distance2),t/span,sharp*valid);
        }
    }
    let lod=log2(1.+.71*f32(textureDimensions(room).x)*r*r*clamp(footprint,.22,1.15));
    let sample=textureSampleLevel(room,linear_sampler,dir,lod);
    let weight=(1.-smoothstep(4.,12.,dist))*(1.-smoothstep(.30,.62,r));
    return fallback*(1.-sample.a*weight)+sample.rgb*weight;
}
