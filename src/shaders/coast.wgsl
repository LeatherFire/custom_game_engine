@group(0) @binding(2) var<storage,read> sea_cells:array<SeaCell>;

// Filter the same wet front for terrain, refraction and reflected geometry.
// Dry columns have a bed elevation but no free surface.
fn shore_sample(ij:vec2u)->vec3f {
    let c=sea_cells[sea_index(ij)];
    return vec3f(c.shore.x+c.flow.x,c.shore.y,c.flow.x);
}
fn shore_at(p:vec2f)->vec3f {
    if abs(frame.sea.z)>1.5 {return vec3f(0.,0.,1.);}
    let g=sea_grid(p-frame.lake.xz);
    if any(g<vec2f(0.)) || any(g>vec2f(384.,240.)) { return vec3f(0.,0.,1.); }
    let i=min(vec2u(g),vec2u(383,239));
    let d=g-vec2f(i);
    return mix(mix(shore_sample(i),shore_sample(i+vec2u(1,0)),d.x),
               mix(shore_sample(i+vec2u(0,1)),shore_sample(i+vec2u(1,1)),d.x),d.y);
}
fn surface_height(p:vec2f)->f32 {
    if frame.sea.z<=0. {return water_level(p);}
    let shore=shore_at(p);
    return frame.lake.y+select(-1.,shore.x,shore.z>.001);
}
