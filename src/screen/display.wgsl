@group(0) @binding(0) var<uniform> view: View;
@group(0) @binding(1) var image: texture_2d<f32>;
@group(0) @binding(2) var bilinear: sampler;
@group(0) @binding(3) var<storage, read> exposure: f32;
@group(0) @binding(4) var bloom_near: texture_2d<f32>;
@group(0) @binding(5) var bloom_mid: texture_2d<f32>;
@group(0) @binding(6) var bloom_far: texture_2d<f32>;

// Analytic approximation of Troy Sobotka's AgX, in linear sRGB.
// AgX coefficients adapted from Three.js tonemapping_pars_fragment.glsl.js.
// https://github.com/mrdoob/three.js/blob/dev/src/renderers/shaders/ShaderChunk/tonemapping_pars_fragment.glsl.js
// The MIT License
// Copyright © 2010-2026 three.js authors
// Permission is hereby granted, free of charge, to any person obtaining a copy
// of this software and associated documentation files (the "Software"), to deal
// in the Software without restriction, including without limitation the rights
// to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
// copies of the Software, and to permit persons to whom the Software is
// furnished to do so, subject to the following conditions:
// The above copyright notice and this permission notice shall be included in
// all copies or substantial portions of the Software.
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
// IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
// FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
// AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
// LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
// OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN
// THE SOFTWARE.
fn agx(color: vec3f) -> vec3f {
    const TO_2020 = mat3x3f(
        vec3f(0.6274, 0.0691, 0.0164), vec3f(0.3293, 0.9195, 0.0880), vec3f(0.0433, 0.0113, 0.8956));
    const TO_709 = mat3x3f(
        vec3f(1.6605, -0.1246, -0.0182), vec3f(-0.5876, 1.1329, -0.1006), vec3f(-0.0728, -0.0083, 1.1187));
    const INSET = mat3x3f(
        vec3f(0.856627, 0.137319, 0.111898), vec3f(0.095121, 0.761242, 0.076799), vec3f(0.048252, 0.101439, 0.811302));
    const OUTSET = mat3x3f(
        vec3f(1.127101, -0.141330, -0.141330), vec3f(-0.110607, 1.157824, -0.110607), vec3f(-0.016494, -0.016494, 1.251936));
    let ev = log2(max(vec3f(1e-7), INSET * TO_2020 * color));
    let x = saturate((ev + 12.47393) / 16.5);
    let y = (((((15.5 * x - 40.14) * x + 31.96) * x - 6.868) * x + 0.4298) * x + 0.1191) * x - 0.00232;
    let punch = (y - 0.48) * 1.22 + 0.48;
    var grade = mix(vec3f(luminance(punch)), punch, 1.20);
    // AgX base response keeps the toe and shoulder intact. The original
    // contrast expansion clips their ends and is still the default.
    if view.grade.y > 0. {
        grade = y;
    }
    return saturate(TO_709 * pow(max(OUTSET * grade, vec3f(0)), vec3f(2.2)));
}

// Tone the final linear colour in a perceptual domain. Use the same five
// image samples as sharpening. Resolve geometric silhouettes with curvature
// of relative depth so a sloping road doesn't turn black near the horizon.
fn depth_jump(z:f32, a:f32,b:f32)->f32 {
    let edge=(a==0.)!=(z==0.) || (b==0.)!=(z==0.);
    let error=abs((a-z)+(b-z))/max(0.12,z);
    return select(smoothstep(0.014,0.11,error),1.,edge);
}

fn ink_finish(linear:vec3f, at:vec2i, uv:vec2f, z:f32, depths:vec4f, center:vec3f, blur:vec3f)->vec3f {
    let ink=view.palette[0].xyz;
    let shadow=view.palette[1].xyz;
    let paper=view.palette[2].xyz;
    let sky=view.palette[3].xyz;
    let printing=view.style.x==2.;
    let srgb=sqrt(max(linear,vec3f(0.)));
    let y=luminance(srgb);
    let scale=view.style.z-1.;
    let level=y*scale;
    let tone=(floor(level)+smoothstep(.40,.60,fract(level)))/scale;
    let tint=mix(shadow,paper,smoothstep(.29,.94,tone));
    let chroma=(srgb-y)*1.34;
    let lit=vec3f(.09+.82*tone+.09*y)+chroma;
    let tint_weight=.36-.18*max(max(abs(chroma.x),abs(chroma.y)),abs(chroma.z));
    var color=mix(lit,tint,tint_weight);
    color=mix(ink,color,smoothstep(.0,.34,y));

    // Preserve real cloud variation, replacing the daylight cast with a
    // warm gradient chosen by the scene author.
    if z==0.{
        color=mix(sky,paper,saturate(.17+.76*uv.y+1.9*(y-.74)));
    }
    if printing{
        // Finite cells in output pixel coordinates. No random temporal
        // phase. Fixed 3.6px dot pitch resists moire on distant meshes.
        let coord=vec2f(at)+.5;
        let dot_uv=vec2f(dot(coord,vec2f(.866,.5)),dot(coord,vec2f(-.5,.866)))/3.6;
        let d=length(fract(dot_uv)-.5);
        let radius=clamp((.92-y)*.54,0.,.51);
        let film=(1.-smoothstep(radius-.11,radius+.11,d))*smoothstep(0.,.17,radius);
        let duotone=mix(ink,mix(shadow,paper,smoothstep(.25,.95,tone)),smoothstep(0.,.38,y));
        let printed=mix(color,duotone,select(.55,.17,z==0.));
        color=mix(printed,ink,film*.55);
    }
    let silhouette=max(depth_jump(z,depths.x,depths.z),depth_jump(z,depths.y,depths.w));
    let dark_edge=luminance(blur-center)/(0.06+luminance(center+blur));
    let pen=max(silhouette,smoothstep(.085,.42,dark_edge));
    let stroke=mix(color,ink,pen*view.style.y);
    return saturate(stroke)*saturate(stroke);
}

@fragment
fn display(pixel: Pixel) -> @location(0) vec4f {
    let glow = textureSampleLevel(bloom_near, bilinear, pixel.uv, 0).rgb * 0.4
        + textureSampleLevel(bloom_mid, bilinear, pixel.uv, 0).rgb * 0.35
        + textureSampleLevel(bloom_far, bilinear, pixel.uv, 0).rgb * 0.25;
    let size=vec2i(textureDimensions(image));
    let at=source_pixel(pixel,size);
    let c0=textureLoad(image,at,0);
    let a=textureLoad(image,max(at-vec2i(1,0),vec2i(0)),0);
    let b=textureLoad(image,max(at-vec2i(0,1),vec2i(0)),0);
    let u=textureLoad(image,min(at+vec2i(1,0),size-1),0);
    let v=textureLoad(image,min(at+vec2i(0,1),size-1),0);
    let center=c0.rgb;
    let blur=.25*(a.rgb+b.rgb+u.rgb+v.rgb);
    // Recover high frequencies lost during temporal resampling.
    let natural=view.grade.y>0.;
    let hdr=center+clamp((center-blur)*select(.62,.31,natural),-.14*center,.14*center);
    let radial=pixel.uv-.5;
    let lens=1.-select(.56,.31,natural)*dot(radial,radial);
    var c = agx(hdr * lens * (exposure * view.grade.x) + 0.055 * glow);
    if view.style.x>0. {
        c=ink_finish(c,at,pixel.uv,c0.a,vec4f(a.a,b.a,u.a,v.a),center,blur);
    }
    if (view.options.z > 0.0) {
        c = select(1.055 * pow(c, vec3f(1.0/2.4)) - 0.055, c * 12.92, c <= vec3f(0.0031308));
    }
    return vec4f(c, 1.0);
}
