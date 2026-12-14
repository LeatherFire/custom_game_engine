// Materials and depth do not change when only the sun moves.
struct ReflectionGBuffer {
    @location(0) base:vec4f,
    @location(1) normal:vec4f,
    @location(2) emissive:vec4f,
    @location(3) coat:vec2f,
};
@fragment
fn reflection_geometry(v:Raster, @builtin(front_facing) back:bool) -> ReflectionGBuffer {
    // Left-handed cube views invert the winding. A sample taken inside a
    // closed reflector should see its surroundings through its back faces.
    let base=base_color(v.uv,v.color);
    let dx=dpdx(v.uv);
    let dy=dpdy(v.uv);
    let curvature=normal_variance(v.normal);
    if base.a<mat.pbr.z || (back && mat.pbr.w<.5) { discard; }
    let g=material(v,!back,base,dx,dy,curvature);
    return ReflectionGBuffer(g.base,g.normal,g.emissive,g.coat);
}
