// The capture is a material buffer in tree space. No sky, weather,
// camera exposure or sun lighting is stored in it.
struct TreeMaps {
    @location(0) color: vec4f,
    @location(1) basis: vec4f,
    @location(2) surface: vec4f,
};
fn tree_axes(yaw:f32, pitch:f32) -> mat3x3f {
    let right=vec3f(cos(yaw),0.,-sin(yaw));
    let toward=vec3f(sin(yaw)*cos(pitch),sin(pitch),cos(yaw)*cos(pitch));
    return mat3x3f(right,cross(toward,right),toward);
}

// One instance per tile. The padded model bounds keep triangles wholly
// inside each viewport, including the two inclined rings.
@vertex fn bake_vertex(v:Vertex,@builtin(instance_index) id:u32) -> Raster {
    let tiles=frame.grid.xy;
    let tile=vec2f(f32(id%u32(tiles.x)),f32(id/u32(tiles.x)));
    let axes=tree_axes(tile.x*2.*PI/tiles.x,(tile.y-1.)*frame.grid.z);
    let bounds=frame.viewport;
    let q=(transpose(axes)*(v.pos-vec3f(0.,bounds.w,0.)))/bounds.xyz;
    let p=(tile+.5+q.xy*vec2f(.5,-.5))/tiles;
    var o:Raster;
    o.pos=vec4f(p*vec2f(2.,-2.)+vec2f(-1.,1.),.5+.5*q.z,1.);
    o.normal=v.normal;
    o.uv=v.uv;
    o.tangent=v.tangent;
    o.color=v.color;
    o.world=v.pos;
    o.instance=0u;
    return o;
}
@fragment fn bake_tree(v:Raster,@builtin(front_facing) front:bool) -> TreeMaps {
    let base=base_color(v.uv,v.color);
    let dx=dpdx(v.uv);
    let dy=dpdy(v.uv);
    let variance=normal_variance(v.normal);
    if base.a<mat.pbr.z {discard;}
    let g=material(v,front,base,dx,dy,variance);
    return TreeMaps(vec4f(g.base.rgb,1.),vec4f(.5+.5*g.normal.xyz,g.normal.w),
        vec4f(v.pos.z,g.emissive.a,g.coat.y,g.base.a));
}

// All channels are zero in uncovered texels. Filtering the premultiplied
// maps avoids dark fringes. Each mip still has whole, even-sized tiles.
fn tree_sample(uv:vec2f,lod:f32) -> TreeMaps {
    return TreeMaps(textureSampleLevel(base_tex,textures,uv,lod),
        textureSampleLevel(mr_tex,textures,uv,lod),
        textureSampleLevel(normal_tex,textures,uv,lod));
}
@fragment fn tree_mip(@builtin(position) pos:vec4f) -> TreeMaps {
    return tree_sample(pos.xy*2./vec2f(textureDimensions(base_tex)),0.);
}

struct TreeRaster {
    @builtin(position) pos:vec4f,
    @location(0) uv:vec2f,
    @location(1) world:vec3f,
    @location(2) previous:vec3f,
    @location(3) @interpolate(flat) tile:vec2f,
    @location(4) @interpolate(flat) toward:vec3f,
    @location(5) @interpolate(flat) instance:u32,
};

// The strip bends around its rooted centre line. Rebuild previous positions
// from the same rest points to avoid velocities from changes in view index.
@vertex fn tree_vertex(@builtin(vertex_index) id:u32,@builtin(instance_index) index:u32) -> TreeRaster {
    let obj=objects[index];
    let bounds=mat.color;
    let grid=mat.emissive;
    let root=vec3f(0.,bounds.w,0.);
    let basis=mat3x3f(obj.model[0].xyz,obj.model[1].xyz,obj.model[2].xyz);
    let eye=frame.eye.xyz-(obj.model*vec4f(root,1.)).xyz;
    let toward=normalize(transpose(basis)*eye);
    let yaw=atan2(toward.x,toward.z);
    let pitch=asin(clamp(toward.y,-1.,1.));
    let axes=tree_axes(yaw,pitch);
    let corner=array<u32,6>(0u,1u,2u,2u,1u,3u)[id%6u];
    let uv=vec2f(f32(corner&1u),f32(id/6u+(corner>>1u))/grid.w);
    let q=(uv*2.-1.)*vec2f(bounds.x,-bounds.y);
    let stem=root+axes[1]*q.y;
    let width=axes[0]*q.x;
    let p=wind_position(stem,obj.tint.w,obj.wind)+width;
    var o:TreeRaster;
    o.world=(obj.model*vec4f(p,1.)).xyz;
    o.previous=wind_position(stem,obj.tint.w,obj.previous_wind)+width;
    o.pos=frame.clip*vec4f(o.world,1.);
    o.uv=uv;
    o.tile=vec2f(fract(yaw/(2.*PI))*grid.x,1.+clamp(pitch/grid.z,-1.,1.));
    o.toward=toward;
    o.instance=index;
    return o;
}

// Complementary, temporally fixed screen-door masks. All parts of one
// tree share the same seed and compare against the same pixel centre.
fn use_card(pixel:vec2f, params:vec4f)->bool {
    let t=fract(52.982*fract(dot(floor(pixel),vec2f(.06711056,.00583715))+params.w));
    return t < -params.z;
}
@fragment fn tree_transition(v:Raster,@builtin(front_facing) front:bool)->GBuffer {
    let dx=dpdx(v.uv);
    let dy=dpdy(v.uv);
    let variance=normal_variance(v.normal);
    if use_card(v.pos.xy,objects[v.instance].params) {discard;}
    let base=textureSampleGrad(base_tex,textures,v.uv,dx,dy)*mat.color*v.color;
    if base.a<mat.pbr.z {discard;}
    return material(v,front,base,dx,dy,variance);
}

fn blend_tree(a:TreeMaps,b:TreeMaps,t:f32)->TreeMaps {
    return TreeMaps(mix(a.color,b.color,t),mix(a.basis,b.basis,t),mix(a.surface,b.surface,t));
}
struct TreeOutput {
    @location(0) base:vec4f,
    @location(1) normal:vec4f,
    @location(2) emissive:vec4f,
    @location(3) velocity:vec2f,
    @location(4) coat:vec2f,
    @builtin(frag_depth) depth:f32,
};
@fragment fn tree_surface(v:TreeRaster)->TreeOutput {
    let obj=objects[v.instance];
    let tiles=mat.emissive.xy;
    let size=vec2f(textureDimensions(base_tex))/tiles;
    let span=max(length(dpdx(v.uv)*size),length(dpdy(v.uv)*size));
    let lod=clamp(log2(max(1.,span))-1.15,0.,f32(textureNumLevels(base_tex)-1u));
    if !use_card(v.pos.xy,obj.params) {discard;}
    // Clamp the coarsest bilinear footprint to its own tile. Azimuth
    // wraps through zero, elevation blends between adjacent rings.
    let pad=.5*exp2(ceil(lod))/size;
    let uv=clamp(v.uv,pad,1.-pad);
    let a=floor(v.tile);
    let b=vec2f(select(a.x+1.,0.,a.x+1.>=tiles.x),min(a.y+1.,tiles.y-1.));
    let f=smoothstep(vec2f(0.),vec2f(1.),fract(v.tile));
    let row0=blend_tree(tree_sample((a+uv)/tiles,lod),
        tree_sample((vec2f(b.x,a.y)+uv)/tiles,lod),f.x);
    let row1=blend_tree(tree_sample((vec2f(a.x,b.y)+uv)/tiles,lod),
        tree_sample((b+uv)/tiles,lod),f.x);
    let maps=blend_tree(row0,row1,f.y);
    let alpha=maps.color.a;
    if alpha < .36 {discard;}
    let aux=maps.surface/alpha;
    let basis=mat3x3f(obj.model[0].xyz,obj.model[1].xyz,obj.model[2].xyz);
    let local_z=(aux.x*2.-1.)*mat.color.z;
    let offset=v.toward*local_z;
    // Place depth on the eye ray, not on the support plane. The deferred
    // pass reconstructs positions for the live lighting, fog and shadows.
    let ray=frame.eye.xyz-v.world;
    let shift=ray*(dot(ray,basis*offset)/dot(ray,ray));
    let p=v.world+shift;
    // Reproject the same point along the ray. Adding the parallel capture
    // offset to the previous point would move a completely static tree.
    let local_shift=transpose(basis)*shift/dot(basis[0],basis[0]);
    let projected=frame.clip*vec4f(p,1.);
    let prev=frame.previous_clip*obj.previous*vec4f(v.previous+local_shift,1.);
    let n=maps.basis.xyz*2./alpha-1.;
    let thin=aux.z>=.5;
    var g:TreeOutput;
    g.depth=saturate(projected.z/projected.w);
    g.base=vec4f(maps.color.rgb/alpha*obj.tint.rgb,aux.w*obj.params.x);
    g.normal=vec4f(normalize(select(basis*n,ray,dot(n,n)<.0001)),
        clamp(maps.basis.w/alpha*obj.params.y,select(.048,.62,thin),1.));
    g.emissive=vec4f(0.,0.,0.,aux.y);
    g.coat=vec2f(0.,select(0.,1.,thin));
    g.velocity=v.pos.xy*frame.viewport.xy-(prev.xy/max(prev.w,.001)*vec2f(.5,-.5)+.5);
    return g;
}
