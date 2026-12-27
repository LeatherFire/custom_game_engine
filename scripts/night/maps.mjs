// Authored in texture space, with periodic fields shared by the PBR channels.
import {hash, noise, png, surfaceMaps} from '../mesh-kit.mjs'
import {clamp,tau} from '../interiors/geometry.mjs'
const {abs,sin,cos,floor,min,max,pow}=Math
const grey=x=>[x,x,x]
const band=(x,w)=>clamp(1-abs(x)/w)
const n=(x,y,f)=>noise(x,y,f)-.5
function brushed(u,v,t) {
  const w=noise(u,v,5,199), m=noise(u,v,14,93)
  const rub=clamp((w-.55)*4)
  return [grey(178+29*w+25*t+17*m),.27+.21*m-.105*rub+.053*t,1,
    .042*t+.055*w+.011*m]
}
function ash(u,v,t) {
  const edge=v+.045*n(u,v,4)+.008*n(u,v,13)
  const r=noise(u,edge,8,218),k=noise(u,edge,17,47)
  const line=pow(.5+.5*cos(tau*(22*edge+.42*noise(u,v,8))),8)
  return [grey(136+58*r+38*k+17*t-44*line),.313+.21*k+.04*t,0,.09*k+.078*r-.067*line+.023*t]
}
function wet(u,v,t) {
  // Random bead centres on a torus. Large drops leave a thinning, sinuous track.
  let bead=0, trail=0
  for(const [size,density] of [[13,.201],[49,.641],[147,.47]]) {
    const sx=size*u,sy=size*v
    for(let di=-1;di<=1;di++) {
      const ix=floor(sx)+di, i=(ix+size)%size
      const bend=size===13 ? .124*sin(sy*3.91+i*7)+.046*sin(sy*11.21+i):0
      for (let dj=-1;dj<=(size===13?4:1);dj++) {
        const iy=floor(sy)+dj,j=(iy+size)%size,seed=i*173+size
        if(hash(seed,j+67)>density)continue
        const r=.029+hash(seed,j+79)**3*(size===13?.084:.214)
        const x=sx-ix-hash(seed,j)+bend,y=sy-iy-hash(seed,j+7771)
        const h=max(0,1-(x*x+y*y*(size===13?.43:.83))/(r*r))
        bead=max(bead,Math.sqrt(h)*min(1,r*145/size))
        if(size===13&&y<0&&r>.074)trail=max(trail,band(x,r*.53)*clamp(1+y/4))
      }
    }
  }
  const cloud=noise(u,v,102,8)
  const patina=noise(u,v,23,14)
  const frost=clamp(.136+.116*cloud+.106*patina+.052*t-.16*trail-.158*bead)
  return [[228+10*patina,243+7*cloud,255],frost,0,.011*t+.239*bead+.04*trail+.019*cloud]
}
const textures={brush:[256,1.18,brushed],ash:[384,1.15,ash],rain:[1024,5.46,wet]}
export function maps(write,keys=Object.keys(textures)) {
  for(const key of keys) {
    const [s,h,f]=textures[key]
    for(const [channel,data] of Object.entries(surfaceMaps(s,h,f)))
      if(data) write('maps/'+key+'-'+channel+'.png',png(s,data))
  }
}
