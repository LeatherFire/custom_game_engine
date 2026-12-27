// Materials and depth do not change when only the sun moves.
struct ReflectionGBuffer {
    @location(0) base:vec4f,
    @location(1) normal:vec4f,
    @location(2) emissive:vec4f,
    @location(3) coat:vec2f,
};
@vertex
fn mirror_vertex(v:Vertex,@builtin(instance_index) index:u32,@builtin(vertex_index) id:u32) -> Raster {
    return rigid_vertex(v,index,objects[index],id);
}
// The local cube stores unbent surfaces (including the current skinned
// positions). Only the planar mirror needs the live wind deformation.
@vertex
fn cube_vertex(v:Vertex,@builtin(instance_index) index:u32,@builtin(vertex_index) id:u32) -> Raster {
    var obj=objects[index];
    obj.tint.w=0.;
    return rigid_vertex(v,index,obj,id);
}
fn reflection_channels(g:GBuffer) -> ReflectionGBuffer {
    return ReflectionGBuffer(g.base,g.normal,g.emissive,g.coat);
}
fn mirror_material(v:Raster, back:bool, clip_underwater:bool) -> ReflectionGBuffer {
    // Left-handed cube views invert the winding. A sample taken inside a
    // closed reflector should see its surroundings through its back faces.
    let base=base_color(v.uv,v.color);
    let dx=dpdx(v.uv);
    let dy=dpdy(v.uv);
    let curvature=normal_variance(v.normal);
    if (clip_underwater && v.world.y<frame.lake.y) || base.a<mat.pbr.z || (back && mat.pbr.w<.5) { discard; }
    return reflection_channels(material(v,!back,base,dx,dy,curvature));
}
@fragment
fn reflection_geometry(v:Raster, @builtin(front_facing) back:bool) -> ReflectionGBuffer {
    return mirror_material(v,back,false);
}
// No alpha test for opaque materials. A one-sided pipeline culls original
// back faces during rasterization. Double-sided parts keep both normals.
@fragment
fn reflection_opaque(v:Raster, @builtin(front_facing) back:bool) -> ReflectionGBuffer {
    let base=base_color(v.uv,v.color);
    return reflection_channels(material(v,!back,base,dpdx(v.uv),dpdy(v.uv),normal_variance(v.normal)));
}
@fragment
fn reflection_single(v:Raster) -> ReflectionGBuffer {
    let base=base_color(v.uv,v.color);
    return reflection_channels(material(v,true,base,dpdx(v.uv),dpdy(v.uv),normal_variance(v.normal)));
}
@fragment
fn reflection_leaf(v:Raster, @builtin(front_facing) back:bool) -> ReflectionGBuffer {
    return reflection_channels(leaf_material(v,!back,false));
}
@fragment
fn lake_geometry(v:Raster, @builtin(front_facing) back:bool) -> ReflectionGBuffer {
    return mirror_material(v,back,true);
}
@fragment
fn lake_single(v:Raster) -> ReflectionGBuffer {
    // The rasterizer has already culled the original back faces.
    return mirror_material(v,false,true);
}
@fragment
fn lake_leaf(v:Raster, @builtin(front_facing) back:bool) -> ReflectionGBuffer {
    return reflection_channels(leaf_material(v,!back,true));
}
