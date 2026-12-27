// One additional array layer holds 4 x 4 physical depth tiles. Matrices
// work relative to the light, including at a rebased world origin.
fn local_visibility(light:LocalLight,p:vec3f,n:vec3f,to_light:vec3f,
                    maps:texture_depth_2d_array,cmp:sampler_comparison)->f32 {
    let rel=p-light.pos_inv_range.xyz;
    var face=0u;
    if light.color_kind.w<.5 {
        let a=abs(rel);
        if a.x>=max(a.y,a.z) {
            face=select(0u,1u,rel.x<0.);
        } else if a.y>=a.z {
            face=select(2u,3u,rel.y<0.);
        } else {
            face=select(4u,5u,rel.z<0.);
        }
    }
    let entry=local_lights.shadow_clip[u32(light.cone_pad.y)-1u+face];
    let clip=entry.matrix*vec4f(rel,1.);
    if clip.w<=0. || clip.z<=0. || clip.z>clip.w {return 1.;}

    // Match the projected texel footprint. The same side of each cutout
    // receives the bias in both direct lighting and the irradiance cache.
    let facing=dot(n,to_light);
    let normal=select(-n,n,facing>=0.);
    let slope=sqrt(max(0.,1.-facing*facing));
    let pitch=clip.w*min(.025,light.cone_pad.z);
    let shifted=rel+pitch*(normal*(.15+.85*slope)+to_light*.28);
    let q=entry.matrix*vec4f(shifted,1.);
    if q.z<=0. || q.w<=0. {return 1.;}
    let tile=entry.tile;
    let texel=tile.w;
    let edge=vec2f(tile.z-3.*texel);
    let uv=tile.xy+clamp((q.xy/q.w)*vec2f(tile.z,-tile.z),-edge,edge);

    // Bilinear PCF with separable [1, 2, 3, 2, 1] weights. At a fractional
    // position the six weights on an axis sum to nine. Combine adjacent
    // pairs in one linear comparison per pair. A four-texel projection
    // overlap keeps the entire footprint inside its tile at a cube seam.
    let f=fract(uv/texel-.5);
    let w0=3.-2.*f;
    let w2=1.+2.*f;
    let a=-2.+(2.-f)/w0;
    let b=(2.+f)*.2;
    let c=2.+f/w2;
    let delta=uv-f*texel;
    let x=delta.x+texel*vec3f(a.x,b.x,c.x);
    let y=delta.y+texel*vec3f(a.y,b.y,c.y);
    let wx=vec3f(w0.x,5.,w2.x);
    let wy=vec3f(w0.y,5.,w2.y);
    // Extend the receiver slope correction from the near sun map to a
    // perspective projection. Here depth = A + B / w and 1 / w is affine
    // over the projected plane. Limit extrapolation at glancing angles.
    let lens=light.cone_pad.z*tile.z/texel;
    let plane=(entry.matrix*vec4f(normal,0.)).xy*vec2f(lens,-lens);
    let gradient=plane*(-entry.matrix[3].z*min(.025,light.cone_pad.z)/
                         max(-dot(normal,shifted),.16*q.w));
    let zx=q.z/q.w+gradient.x*(vec3f(a.x,b.x,c.x)-f.x);
    let zy=gradient.y*(vec3f(a.y,b.y,c.y)-f.y);
    var shadow=0.;
    for(var i=0u; i<3u; i++) {
        let depth=zx+zy[i];
        let taps=vec3f(textureSampleCompareLevel(maps,cmp,vec2f(x.x,y[i]),4,depth.x),
                       textureSampleCompareLevel(maps,cmp,vec2f(x.y,y[i]),4,depth.y),
                       textureSampleCompareLevel(maps,cmp,vec2f(x.z,y[i]),4,depth.z));
        shadow+=wy[i]*dot(wx,taps);
    }
    return shadow/81.;
}
