// One workgroup owns a complete probe. Threads first trace rays, then
// convolve them into directional irradiance and directional distance moments.
struct Update {
    phase:u32,
    stride:u32,
    offset:u32,
    blend:f32,
};
struct History {
    light:vec4f,
    moments:vec4f,
};
@group(0) @binding(0) var<uniform> update:Update;
@group(0) @binding(1) var<storage,read> cells:array<u32>;
@group(0) @binding(2) var<storage,read_write> accumulated:array<History>;
@group(0) @binding(3) var energy:texture_storage_2d<rgba16float,write>;
@group(0) @binding(4) var distance_map:texture_storage_2d<rgba16float,write>;
var<workgroup> rays:array<vec4f,64>;
var<workgroup> flux:array<vec4f,64>;

fn hash32(val:u32)->u32 {
    var h=val;
    h=(h^(h>>16u))*0x7feb352du;
    h=(h^(h>>15u))*0x846ca68bu;
    return h^(h>>16u);
}

struct Hit {
    value:vec4f,
    distance:f32,
};
// DDA distances are in units of probe spacing. Stop at the first surface.
// A negative distance identifies a probe inside a closed solid.
fn march(start:vec3u,d:vec3f)->Hit {
    var cell=vec3i(start);
    let dir=select(vec3i(-1),vec3i(1),d>=vec3f(0.));
    let delta=.1/max(abs(d),vec3f(.000001));
    var t=delta*.5;
    if cells[cell_index(start)]!=0u {return Hit(vec4f(0.),-.01);}
    for(var i=0;i<RAY_LIMIT;i++){
        let next=min(t.x,min(t.y,t.z));
        let advance=t<=vec3f(next);
        cell+=select(vec3i(0),dir,advance);
        if any(vec3u(cell)>=CELLS) {break;}
        t+=select(vec3f(0.),delta,advance);
        let packed=cells[cell_index(vec3u(cell))];
        if packed==0u {continue;}
        let face=((packed>>24u)&7u)-1u;
        if face<6u {
            let alignment=d[face/2u]*select(1.,-1.,(face&1u)==1u);
            if alignment>.12 {return Hit(vec4f(0.),-next);}
        }
        let rgb=unpack4x8unorm(packed).rgb;
        return Hit(vec4f(4.*rgb*rgb,0.),next);
    }
    // Alpha is the fraction of the hemisphere open to environment lighting.
    return Hit(vec4f(0.,0.,0.,1.),10.);
}
@compute @workgroup_size(8,8)
fn trace(@builtin(workgroup_id) group:vec3u,@builtin(local_invocation_index) i:u32,
         @builtin(local_invocation_id) tid:vec3u) {
    let id=vec3u(group.x*update.stride+update.offset,group.yz);
    let center=id*10u+4u;
    let seed=hash32(cell_index(center)+update.phase*0x9e3779b9u);
    let fu=f32(seed&65535u)/65536.;
    let fv=f32(seed>>16u)/65536.;
    let y=1.-(f32(i)+fu)/32.;
    let phi=6.283185307*(fract(f32(i)*.618033989)+fv);
    let r=sqrt(max(0.,1.-y*y));
    let dir=vec3f(cos(phi)*r,y,sin(phi)*r);
    let hit=march(center,dir);
    rays[i]=vec4f(dir,hit.distance);
    flux[i]=hit.value;
    workgroupBarrier();
    let n=oct_direction(tid.xy);
    var light=vec4f(0.);
    var total=0.;
    var moments=vec2f(0.);
    var amount=0.;
    var inverse_distance=0.;
    var backs=0.;
    for(var j=0u;j<64u;j++){
        let ray=rays[j];
        let weight=max(0.,dot(ray.xyz,n));
        light+=weight*flux[j];
        total+=weight;
        let w2=weight*weight;
        let w4=w2*w2;
        let w8=w4*w4;
        let w16=w8*w8;
        let dist=min(1.8,abs(ray.w));
        moments+=w16*vec2f(dist,dist*dist);
        amount+=w16;
        // Distant misses dominate ordinary moments near a thin divider.
        // Store mean reciprocal distance in the unused atlas channel.
        // Limit near hits to just over two voxels so one grazing ray
        // immediately beside a surface cannot mask the whole lobe.
        inverse_distance+=w16/max(.21,dist);
        backs+=select(0.,1.,ray.w<0.);
    }
    let at=tile_origin(id)+tid.xy;
    let address=at.x+at.y*GRID.x*GRID.y*TILE;
    let previous=accumulated[address];
    let valid=1.-smoothstep(16.,29.,backs);
    let next_light=mix(previous.light,light/max(total,.001),update.blend);
    let norm=max(amount,.00001);
    let sample=vec4f(moments/norm,valid,inverse_distance/norm);
    let next_moments=mix(previous.moments,sample,update.blend);
    accumulated[address]=History(next_light,next_moments);
    textureStore(energy,at,next_light);
    textureStore(distance_map,at,next_moments);
}
