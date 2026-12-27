// March a curved layer above the camera. All physical distances here use km.
// The LUT contains premultiplied scattered light and remaining transmittance.
struct SkyUpdate {
    wind_eye: vec4f,
    sun: vec4f,
    tile: vec4u,
    extent: vec4u,
};
@group(0) @binding(0) var<uniform> update:SkyUpdate;
@group(0) @binding(1) var field:texture_3d<f32>;
@group(0) @binding(2) var wrap:sampler;
@group(0) @binding(3) var<storage,read_write> history:array<vec4u>;
const PI=3.14159265;
const BASE=1.35;
const DEPTH=1.75;
const RADIUS=6360.;
fn tex(p:vec3f)->vec4f {return textureSampleLevel(field,wrap,p,0.);}
fn layer_distance(y:f32,height:f32)->f32 {
    let b=RADIUS*y;
    let c=height*(2.*RADIUS+height);
    return c/(sqrt(b*b+c)+b);
}
fn cloud(p:vec3f,h:f32,fine:bool)->f32 {
    if h<=0. || h>=1. {return 0.;}
    let pos=p+vec3f(update.wind_eye.x+.12*h,0.,update.wind_eye.y);
    let weather=tex(vec3f(pos.xz/44.,.37)).r;
    let uv=pos*vec3f(.107,.128,.107)+vec3f(.38,.71,.24);
    let n=tex(uv);
    let cover=n.r+.57*(weather-.49)+.28*(n.g-.48);
    let profile=.19*(1.-smoothstep(0.,.14,h))+.32*smoothstep(.23,1.,h);
    let coarse=cover-profile-.555;
    if coarse<-.09 {return 0.;}
    let small=tex(uv*3.9+vec3f(.0,.0,update.wind_eye.w));
    var shape=coarse+.16*(small.g-.48)+.085*(small.r-.5);
    if fine && shape>-.036 && shape<.15 {
        shape+=.083*(tex(uv*13.1).b-.46);
    }
    return smoothstep(-.025,.175,shape)*smoothstep(.0,.09,h)*(1.-smoothstep(.76,1.,h));
}
fn sunlight_depth(p:vec3f,h:f32,sun:vec3f)->f32 {
    var optical=0.;
    var t=.0;
    var step=.085;
    for(var j=0;j<5;j++){
        let reach=t+.5*step;
        let altitude=h+sun.y*reach/DEPTH;
        if altitude>1. {break;}
        optical+=step*cloud(p+sun*reach,altitude,false);
        t+=step;
        step*=1.85;
    }
    return optical;
}
@compute @workgroup_size(8,8)
fn integrate(@builtin(global_invocation_id) id:vec3u){
    let pixel=id.xy*update.tile.xy+update.tile.zw;
    let size=update.extent.xy;
    if any(pixel>=size){return;}
    let uv=(vec2f(pixel)+.5)/vec2f(size);
    let az=(uv.x-.5)*(2.*PI);
    let u=1.-uv.y;
    let el=.5*PI*(.58*u/(1.58-u));
    let ray=vec3f(sin(az)*cos(el),sin(el),cos(az)*cos(el));
    let sun=update.sun.xyz;
    let start=layer_distance(ray.y,BASE);
    let end=min(83.,layer_distance(ray.y,BASE+DEPTH));
    let mu=clamp(dot(ray,sun),-1.,1.);
    let day=smoothstep(.015,.42,sun.y);
    let light=smoothstep(-.09,.025,sun.y);
    let warm=mix(vec3f(1.,.34,.115),vec3f(1.,.96,.9),day);
    let silver=.09/pow(max(.032,1.04-mu),1.12);
    let inscatter=(1.88+silver)*warm*light;
    let shade=mix(vec3f(.15,.084,.16),vec3f(.265,.37,.56),day)*(.17+.83*light);
    let base_step=(end-start)/clamp(27.+(end-start)*2.,30.,64.);
    let jitter=fract(52.982*fract(dot(vec2f(pixel),vec2f(.06711056,.00583715))));
    var t=start;
    var tr=1.;
    var scattered=vec3f(0.);
    for(var i=0;i<68;i++){
        if t>=end || tr<.012 {break;}
        let ds=min(base_step,end-t);
        let d=t+ds*(.31+.38*jitter);
        let height=d*ray.y+d*d*(1.-ray.y*ray.y)/(2.*RADIUS);
        let h=(height-BASE)/DEPTH;
        let p=vec3f(ray.x*d,height,ray.z*d);
        let rho=cloud(p,h,true);
        if rho>.0005 {
            // Attenuation is still needed even with zero solar power.
            let opacity=1.-exp(-rho*ds*6.9);
            if update.sun.w!=0. {
                let shadow=sunlight_depth(p,h,sun);
                let visibility=.72*exp(-5.7*shadow)+.28*exp(-1.18*shadow);
                let ambient=shade*(.61+.89*h);
                let lit=ambient+inscatter*visibility*(.86+.23*rho);
                scattered+=lit*(tr*opacity);
            }
            tr*=1.-opacity;
        }
        t+=ds;
    }
    let haze=exp(-.036*max(0.,start-2.))*smoothstep(.0,.024,ray.y);
    let result=vec4f(scattered*haze*update.sun.w,1.-haze*(1.-tr));
    let packed=vec2u(pack2x16float(result.xy),pack2x16float(result.zw));
    let address=pixel.y*size.x+pixel.x;
    let old=select(history[address].zw,packed,update.tile.x==1u);
    history[address]=vec4u(old,packed);
}
