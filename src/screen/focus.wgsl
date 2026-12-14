// Signed circle of confusion in pixels. Positive is in front of the
// focal plane. The temporal buffer stores sky as depth zero.
@group(0) @binding(0) var<uniform> view: View;
@group(0) @binding(1) var color_depth: texture_2d<f32>;
@group(0) @binding(2) var near_tiles: texture_2d<f32>;

fn coc(z: f32) -> f32 {
    let relative = select(0., view.lens.x / max(z, .001), z > 0.);
    return clamp((relative - 1.) * view.lens.y, -view.lens.z, view.lens.z);
}

// One texel per 16 x 16 source tile. Preserve even a thin silhouette.
@fragment fn near_bounds(pixel: Pixel) -> @location(0) vec4f {
    let top = vec2i(pixel.coord.xy) * 16;
    let last = vec2i(textureDimensions(color_depth)) - 1;
    var nearest = 1e6;
    for (var i = 0; i < 16; i++) {
        for (var j = 0; j < 16; j++) {
            let z = textureLoad(color_depth, min(top + vec2i(j,i), last), 0).a;
            nearest = min(nearest, select(1e6, z, z > 0.));
        }
    }
    return vec4f(max(0., coc(nearest)), 0., 0., 1.);
}

fn foreground_extent(at: vec2i) -> f32 {
    let tile = at / 16;
    let last = vec2i(textureDimensions(near_tiles)) - 1;
    var largest = 0.;
    for (var y = -1; y <= 1; y++) {
        for (var x = -1; x <= 1; x++) {
            let src = clamp(tile + vec2i(x,y), vec2i(0), last);
            let d = vec2f(at - clamp(at, src * 16, src * 16 + 15));
            let r = textureLoad(near_tiles, src, 0).r;
            if dot(d,d) <= r*r {largest = max(largest, r);}
        }
    }
    return largest;
}

// Gather a disk in linear HDR, retaining separate near coverage. A sharp
// foreground edge cannot supply color to a defocused background pixel.
@fragment fn focus(pixel: Pixel) -> @location(0) vec4f {
    let at = vec2i(pixel.coord.xy);
    let center = textureLoad(color_depth, at, 0);
    let signed_r = coc(center.a);
    let blur = abs(signed_r);
    let radius = max(blur, foreground_extent(at));
    if radius < .72 {return center;}
    let last = vec2i(textureDimensions(color_depth)) - 1;
    let rotate = mat2x2f(vec2f(-.7373689, .6754903), vec2f(-.6754903, -.7373689));
    var dir = vec2f(1.,0.);
    var near = vec4f(0.);
    var far = vec4f(0.);
    let taps = select(32, 72, radius > 5.);
    let area = radius * radius / f32(taps);
    for (var i = 0; i < taps; i++) {
        let dist = sqrt((f32(i)+.5)*area);
        let pos = at + vec2i(round(dir*dist));
        dir = rotate*dir;
        let sample = textureLoad(color_depth, clamp(pos,vec2i(0),last),0);
        let r = coc(sample.a);
        let c = vec4f(sample.rgb,1.);
        let coverage = saturate(r - dist + .5) * smoothstep(.45, 1.3, r);
        near += c * (coverage * area / max(1.,r*r));
        let behind = saturate(max(-r, signed_r) - dist + .5);
        let visible = (1.-smoothstep(.0,1.,r)) * behind * saturate(blur - dist + .5);
        far += c * visible;
    }
    let distant = far.rgb / max(.0001, far.a);
    let background = mix(center.rgb, distant, smoothstep(.72,1.55,blur)*min(1.,far.a));
    let foreground = near.rgb / max(.0001,near.a);
    return vec4f(mix(background, foreground, saturate(near.a)), center.a);
}
