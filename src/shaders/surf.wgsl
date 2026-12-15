// Depth-integrated shallow water. A 12.5 cm cell advances by 1/120 s.
// Evaluate both sides of each face above their common sill. The pressure
// correction keeps still water still across sloping ground and dry steps.
@group(0) @binding(0) var<uniform> step_info:vec4f;
@group(0) @binding(1) var<storage,read> src:array<SeaCell>;
@group(0) @binding(2) var<storage,read_write> dst:array<SeaCell>;

@group(0) @binding(3) var incident:texture_2d_array<f32>;
@group(0) @binding(4) var repeat_wave:sampler;
struct WaterColumn {
    h:f32, vel:vec2f, bed:f32, foam:f32,
}
fn column(k:u32)->WaterColumn {
    let q=src[k].flow;
    return WaterColumn(q.x,q.yz/max(.008,q.x),src[k].shore.x,q.w);
}
// Rusanov numerical flux of water and horizontal momentum. Transport foam
// as a concentration riding the *same* mass flux, never through a dry sill.
fn transfer(a:WaterColumn,b:WaterColumn,n:vec2f)->vec4f {
    let sill=max(a.bed,b.bed);
    let l=max(0.,a.h+(a.bed-sill));
    let r=max(0.,b.h+(b.bed-sill));
    let u=dot(a.vel,n);
    let v=dot(b.vel,n);
    let speed=max(abs(u)+sqrt(9.81*l),abs(v)+sqrt(9.81*r));
    let flux_l=.5*l*(u+speed);
    let flux_r=.5*r*(v-speed);
    let mass=flux_l+flux_r;
    let pressure=2.4525*(r*r-l*l);
    return vec4f(mass,flux_l*a.vel+flux_r*b.vel+n*pressure,
                 mass*select(b.foam,a.foam,mass>0.));
}
@compute @workgroup_size(8,8)
fn advance_surf(@builtin(global_invocation_id) id:vec3u) {
    if id.x>=385u || id.y>=241u {return;}
    let k=sea_index(id.xy);
    let p=sea_point(id.xy);
    let a=column(k);
    if a.bed>1.15 {
        dst[k]=SeaCell(vec4f(0.),vec4f(a.bed,0.,0.,a.bed),vec4f(0.,0.,0.,1.));
        return;
    }
    let l=column(k-min(id.x,1u));
    let r=column(k+min(384u-id.x,1u));
    let b=column(k-min(id.y,1u)*385u);
    let f=column(k+min(240u-id.y,1u)*385u);
    let outflow=transfer(a,l,vec2f(-1.,0.))+transfer(a,r,vec2f(1.,0.))
        +transfer(a,b,vec2f(0.,-1.))+transfer(a,f,vec2f(0.,1.));
    let q=vec4f(src[k].flow.xyz,a.h*a.foam)-outflow*(8./120.);
    var h=max(0.,q.x);
    var v=q.yz/max(h,.006);
    let init=step_info.z>0.;
    // Relax the seaward and lateral edges to prescribed incident waves.
    // A smooth seed fills the whole patch on the first tick only.
    let apron=max(1.-smoothstep(-17.9,-12.,p.y),smoothstep(19.,23.95,abs(p.x)));
    if init || apron>0. {
        let band=textureSampleLevel(incident,repeat_wave,ocean_uv(p,0u),0,0.);
        // Interpolate back from the frame's exact long-wave phase. The last
        // fixed step and the first row of the outer mesh agree exactly.
        let w=incident_height(p,step_info.x,step_info.y,band.x+step_info.w*band.w);
        let drive=select(apron*(.12+.88*apron),1.,init);
        h=mix(h,max(0.,w-a.bed),drive);
        v=mix(v,vec2f(.19,.982)*w*sqrt(9.81/max(.24,-a.bed)),drive);
    }
    h=clamp(h,0.,max(0.,1.1-a.bed));
    // Bound the local Courant number and dissipate velocity in very thin films.
    v*=min(1.,2.72/max(.001,length(v)))/(1.+(.00022+.00025*length(v))/max(h,.015));
    if h<.0012 {h=0.;v=vec2f(0.);}
    let eta=a.bed+h;
    let wet=smoothstep(.001,.016,h);
    let soaking=max(src[k].shore.y*.99924,wet);
    let vx=vec2f(r.vel.x-l.vel.x,f.vel.y-b.vel.y);
    let compress=max(0.,-4.*(vx.x+vx.y));
    let rapid=length(v)/sqrt(9.81*max(.035,h));
    let impact=smoothstep(.48,2.9,compress);
    let crest=wet*saturate(impact*.9+smoothstep(.56,1.2,rapid)*.6)
                   *(1.-smoothstep(.66,1.47,h));
    let breaker=max(crest,src[k].shore.z*.982)*wet;
    let born=select(0.,.36*smoothstep(-.72,-.14,a.bed),init);
    let froth=clamp(max(born,q.w/max(.006,q.x))*.993+breaker*.026,0.,1.)*wet;
    // Ballistic takeoff from a breaking front. Keep the origin and velocity
    // stable until the trajectory is over, including on a retreating front.
    var spray=src[k].launch;
    spray.w+=1./120.;
    let seed=fract(f32((k*19391u) ^ (k>>3u))*.0000109);
    if spray.w>.48 && breaker>.49+.36*seed && compress>.81 && h>.034 {
        spray=vec4f(eta,v*.8,0.);
    }
    let old_y=select(src[k].shore.w,a.bed+a.h,step_info.z!=0.);
    dst[k]=SeaCell(vec4f(h,v*h,froth),vec4f(a.bed,soaking,breaker,select(old_y,eta,init)),spray);
}
