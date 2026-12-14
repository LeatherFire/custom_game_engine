// Materials and depth do not change when only the sun moves.
struct ReflectionGBuffer {
    @location(0) base:vec4f,
    @location(1) normal:vec4f,
    @location(2) emissive:vec4f,
    @location(3) coat:vec2f,
};
fn mirror_material(v:Raster, back:bool, clip_underwater:bool) -> ReflectionGBuffer {
    // Left-handed cube views invert the winding. A sample taken inside a
    // closed reflector should see its surroundings through its back faces.
    let base=base_color(v.uv,v.color);
    let dx=dpdx(v.uv);
    let dy=dpdy(v.uv);
    let curvature=normal_variance(v.normal);
    if (clip_underwater && v.world.y<frame.lake.y) || base.a<mat.pbr.z || (back && mat.pbr.w<.5) { discard; }
    let g=material(v,!back,base,dx,dy,curvature);
    return ReflectionGBuffer(g.base,g.normal,g.emissive,g.coat);
}
@fragment
fn reflection_geometry(v:Raster, @builtin(front_facing) back:bool) -> ReflectionGBuffer {
    return mirror_material(v,back,false);
}
@fragment
fn lake_geometry(v:Raster, @builtin(front_facing) back:bool) -> ReflectionGBuffer {
    return mirror_material(v,back,true);
}
