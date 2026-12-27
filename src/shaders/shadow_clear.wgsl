// Used only for partial updates of the shared depth layer. The viewport
// and scissor are both restricted to the invalid tile.
@vertex fn reset_tile(@builtin(vertex_index) i:u32)->@builtin(position) vec4f {
    let corner=vec2f(f32((i<<1u)&2u), f32(i&2u));
    return vec4f(2.*corner-1.,1.,1.);
}
