// Each line is one 256-point inverse DFT. Pack two real transforms per
// complex pair. The spectrum already carries physical amplitudes in metres.
struct Mode { seed:vec2f, direction:vec2f }
struct SeaTime { seconds:f32, wind:f32, dt:f32, pad:f32 }
@group(0) @binding(0) var<uniform> clock:SeaTime;
@group(0) @binding(1) var<storage,read> modes:array<Mode>;
@group(0) @binding(2) var<storage,read_write> rows:array<vec4f>;
@group(0) @binding(3) var<storage,read_write> surface:array<vec4f>;
var<workgroup> line:array<vec4f,256>;
const TAU:f32=6.28318530718;

fn times_i(z:vec2f)->vec2f {return vec2f(-z.y,z.x);}
fn evolve(id:vec3u)->vec4f {
    let idx=id.z*65536u+id.y*256u+id.x;
    let m=modes[idx];
    let opposite=modes[id.z*65536u+((256u-id.y)&255u)*256u+((256u-id.x)&255u)];
    let mag=length(m.direction);
    let dir=m.direction/max(.0001,mag);
    let omega=sqrt(9.81*mag);
    let phase=clock.seconds*omega;
    let c=cos(phase);
    let s=sin(phase);
    let a=m.seed*c-times_i(m.seed)*s;
    let b=(opposite.seed*c-times_i(opposite.seed)*s)*vec2f(1.,-1.);
    let h=a+b;
    let strength=mix(vec3f(.83,.14,.05),vec3f(1.),clock.wind)[id.z];
    let chop=vec3f(1.32,1.16,.91)[id.z];
    let orbital=times_i(h)*chop;
    // Horizontal compression sharpens the crest. Also transform the exact
    // vertical derivative for velocity and fixed-step boundary interpolation.
    let dh=times_i(b-a)*omega;
    return strength*vec4f(h+times_i(orbital*dir.x),orbital*dir.y+times_i(dh));
}
fn inverse_line(lane:u32,even:vec4f,odd:vec4f) {
    let rev=reverseBits(lane)>>25u;
    line[rev]=even;
    line[rev+128u]=odd;
    workgroupBarrier();
    for(var span=1u;span<256u;span*=2u) {
        let j=lane&(span-1u);
        let base=2u*(lane-j)+j;
        let theta=3.14159265359*f32(j)/f32(span);
        let a=line[base];
        let b=line[base+span];
        let v=b*cos(theta)+vec4f(times_i(b.xy),times_i(b.zw))*sin(theta);
        line[base]=a+v;
        line[base+span]=a-v;
        workgroupBarrier();
    }
}
@compute @workgroup_size(128)
fn horizontal(@builtin(workgroup_id) group:vec3u,@builtin(local_invocation_index) lane:u32) {
    let p=vec3u(lane*2u,group.x,group.y);
    inverse_line(lane,evolve(p),evolve(p+vec3u(1,0,0)));
    let i=group.y*65536u+group.x*256u+lane;
    rows[i]=line[lane];
    rows[i+128u]=line[lane+128u];
}
@compute @workgroup_size(128)
fn vertical(@builtin(workgroup_id) group:vec3u,@builtin(local_invocation_index) lane:u32) {
    let base=group.y*65536u+group.x;
    let j=base+512u*lane;
    inverse_line(lane,rows[j],rows[j+256u]);
    let i=base+256u*lane;
    surface[i]=line[lane];
    surface[i+32768u]=line[lane+128u];
}
