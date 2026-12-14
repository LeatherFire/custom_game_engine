// Layout shared by the surface rasterizer, ray pass and both lighting paths.
// The first probe sits at the centre of cell 4 in each 10-voxel block.
const GRID = vec3u(20, 10, 20);
const CELLS = GRID * 10u;
const RAY_LIMIT = 100;
const TILE = 8u;

fn cell_index(cell:vec3u) -> u32 {
    return cell.x + CELLS.x * (cell.y + CELLS.y * cell.z);
}
fn tile_origin(probe:vec3u) -> vec2u {
    return vec2u(probe.x + GRID.x * probe.y, probe.z) * TILE;
}
fn oct_sign(v:vec2f) -> vec2f {
    return select(vec2f(-1.),vec2f(1.),v>=vec2f(0.));
}
fn oct_encode(v:vec3f) -> vec2f {
    let q=v/max(.000001,dot(abs(v),vec3f(1.)));
    return select(q.xy,(1.-abs(q.yx))*oct_sign(q.xy),q.z<0.);
}
// One mirrored texel at each edge supports seamless bilinear interpolation.
fn oct_direction(pixel:vec2u) -> vec3f {
    var p=vec2f(pixel);
    if p.x==0. || p.x==7. {p=vec2f(clamp(p.x,1.,6.),7.-p.y);}
    if p.y==0. || p.y==7. {p=vec2f(7.-p.x,clamp(p.y,1.,6.));}
    let f=(p-3.5)/3.;
    let z=1.-abs(f.x)-abs(f.y);
    return normalize(vec3f(select(f,(1.-abs(f.yx))*oct_sign(f),z<0.),z));
}
