// Only the tips are cutouts. Every crown grows from a solid taper with
// boughs placed on a spiral. The same branches are seen from every camera.
import {unit,clamp,add,tau} from '../interiors/geometry.mjs'
import {hash,noise,png} from '../mesh-kit.mjs'
const {hypot,floor,ceil,abs,cos,sin,sqrt,min,max,PI}=Math

// 2 x 2 atlas, root at the bottom centre of each cell. Albedo and coverage
// stay together for mip generation, including around the fine outer needles.
export function needles(){
  const n=1024,d=n/2,rgba=new Uint8ClampedArray(n*n*4)
  for(let seed=0;seed<4;seed++){
    const X=seed%2*d,Y=floor(seed/2)*d
    const broad=seed>=2
    const bark=[75,59,41]
    const tones=[[55,73,58],[77,87,58],[80,98,63],[96,102,59]]
    const color=(r,t)=>tones[seed].map((v,k)=>v*r+[17,15,7][k]*t)
    const H=(i,j)=>hash(i*37+seed*4731,j)
    for(let y=Y;y<Y+d;y++)for(let x=X;x<X+d;x++)rgba.set([...tones[seed],0],4*(x+n*y))
    function stroke(x,y,u,v,r,w,rgb){
      const steps=max(1,ceil(hypot(u-x,v-y)*1.23))
      for(let i=0;i<=steps;i++){
        const t=i/steps,cx=x+(u-x)*t,cy=y+(v-y)*t,g=r+(w-r)*t
        for(let a=max(11,floor(cx-g));a<=cx+g && a<d-11;a++)
          for(let b=max(11,floor(cy-g));b<=cy+g && b<d-11;b++){
            if((a-cx)**2+(b-cy)**2>g*g)continue
            const ix=4*(a+X+(b+Y)*n)
            rgba[ix]=rgb[0];rgba[ix+1]=rgb[1];rgba[ix+2]=rgb[2];rgba[ix+3]=255
          }
      }
    }
    function twig(x,y,u,v,key,r){
      const light=.73+.34*H(key,53)+.24*(1-y/d)
      stroke(x,y,u,v,broad?2:3.2,1,color(light*.64,0))
      const a=Math.atan2(v-y,u-x)
      for(let k=0;k<26;k++){
        const t=.062+.938*H(k,key+97),p=x+(u-x)*t,q=y+(v-y)*t
        const scale=(.57+.67*H(k,key))*r*(1-.25*t)
        const l=14*scale
        const angle=a+(H(key,k)*.8+.22)*(k%2?1:-1)
        const dx=l*cos(angle),dy=l*sin(angle)
        const rgb=color(light*(.49+.56*t+.36*H(k,key+427)),t*H(k,key+489))
        if(broad){
          // Asymmetric leaf blade with a lighter midrib.
          stroke(p,q,p+dx*.43,q+dy*.43,1.4,4.9*scale,rgb)
          stroke(p+dx*.43,q+dy*.43,p+dx,q+dy,4.9*scale,.68,rgb)
          stroke(p,q,p+dx*.8,q+dy*.8,.87,.53,color(light,.43))
        }else{
          stroke(p,q,p+dx,q+dy,1.8*scale,.7,rgb)
          stroke(p+dx*.47,q+dy*.47,p+dx*1.21-.3*dy,q+dy*1.21+.3*dx,1.19*scale,.52,rgb)
        }
      }
    }
    // A curving central leader, uneven lateral buds and exposed woody base.
    const main=t=>[256+sin(t*4.3)*13*(seed%2?1:-1),499-414*t]
    stroke(...main(0),...main(.18),6,4,bark)
    const shoots=broad?19:23
    for(let i=0;i<shoots;i++){
      const t=.108+.876*i/shoots
      const [x,y]=main(t)
      stroke(x,y,...main(t+.032),4-2*t,3.8-2*t,bark)
      const side=i%2===0?-1:1
      const ratio=broad?.27+.71*sqrt(max(0,1-((t-.53)/.5)**2)):1.04-.62*t
      const len=(89+H(i,7)*129)*ratio
      const angle=.23+H(i,67)*.53
      const dx=len*cos(angle)*side,dy=-len*sin(angle)
      const u=x+dx,v=y+dy
      stroke(x,y,u,v,3.37,1.06,bark)
      for(let j=0;j<8;j++){
        const s=.04+.93*j/8
        const l=(26+44*H(i+11,j))*(1-.46*s)
        const theta=angle+(j%2?1:-1)*(.59+.45*H(i+19,j))
        const p=x+dx*s,q=y+dy*s
        twig(p,q,p+l*side*cos(theta),q-l*sin(theta),i*19+j,.85+.29*H(i,j))
      }
      twig(u-.22*dx,v-.22*dy,u+.14*dx,v+.14*dy,i*19+13,1)
    }
    twig(...main(.91),253,36,816,1.18)
  }
  return png(n,rgba)
}

// Two 240 m straights meet arcs of 38 m centre-line radius. Raise the wooded area only outside the verge.
const distance=(x,z)=>hypot(x,max(0,abs(z)-120))
const smooth=t=>clamp(t)**2*(3-2*clamp(t))
function lift(x,z){
  const r=distance(x,z)
  const gap=64.7-14.5*smooth((abs(z)-106)/17)
  const edge=smooth((r-gap)/11)*(1-smooth((r-103)/28))
  const rough=1-abs(noise(x/256,z/256,19)*2-1)
  const swale=noise(x/256,z/256,5)
  return edge*(.29+1.25*rough+swale*(3.2+5.4*smooth((r-66)/23)))
}

function shoulder({patch}){
  const strips=[]
  for(const sign of [-1,1]){
    function at(x,z){
      return [x,lift(x,z)-.105,z]
    }
    const opts={
      uv:(u,v,[x,,z])=>[x*.24,z*.24],
      tint:(u,v,[x,,z])=>{
        const value=noise(x/100,z/100,21)*.35+noise(x/100,z/100,6)*.48+.16
        return [value*.92,value,value*.84]
      },
      flip:sign<0,
    }
    const straight=(u,v)=>at(sign*(48+84*v),240*u-120)
    const turn=(u,v)=>{
      const a=PI*u,r=48+84*v
      return at(r*cos(a),sign*(120+sin(a)*r))
    }
    for(const surface of [straight,turn])patch('mulch',116,30,surface,opts)
    strips.push({straight,turn})
  }
  // Place stems against the same two triangles as the mesh. Sampling the
  // continuous noise here leaves some roots suspended on steep banks.
  return (x,z)=>{
    const r=distance(x,z)
    if(r<=48 || r>=132)return -.045
    const curve=abs(z)>120
    const section=strips[Number((curve?z:x)>0)]
    const surface=curve?section.turn:section.straight
    const u=116*(curve?Math.atan2(abs(z)-120,x)/PI:z/240+.5)
    const v=30*(r-48)/84
    const i=min(115,floor(u)),j=min(29,floor(v)),s=u-i,t=v-j
    const height=(a,b)=>surface((i+a)/116,(j+b)/30)[1]
    const y=s+t<=1?height(0,0)*(1-s-t)+s*height(1,0)+t*height(0,1):
      height(1,1)*(s+t-1)+(1-s)*height(0,1)+(1-t)*height(1,0)
    return max(-.045,y)
  }
}

function spray(g,p,a,reach,rise,width,tilt,tone,cell,folded=false){
  const x=cos(a),z=sin(a)
  const t=sin(tilt),c=cos(tilt)
  g.patch('foliage',folded?2:1,1,(u,v)=>{
    const side=(2*u-1)*width
    const radial=reach*v
    const r=folded?.48*width*abs(2*u-1):0
    return [p[0]+x*radial+z*c*side,p[1]+rise*v+t*side-r,p[2]+z*radial-x*c*side]
  },{
    uv:(u,v)=>[(cell%2+u)*.5,(floor(cell/2)+1-v)*.5],
    tint:(_,v)=>tone.map(k=>k*(.32+.68*v)),
    normal:(u,v)=>{
      const s=(u-.5)*1.14,h=.32+.49*v
      return unit([x*h+z*s,.67-t*s,z*h-x*s])
    }
  })
}

function plant(g,i,x,y,z,high){
  const H=(a,b=65)=>hash(i*777+a,b)
  const deciduous=H(0)<.255
  const species=Number(deciduous)*2+Number(H(11)<.31)
  const h=4+(deciduous?8.6:13.54)*H(12)**1.18
  const width=h*(deciduous?.207+.134*H(3):.105+.071*H(3))
  const lean=(H(1)-.5)*h*.104
  const bow=(H(2)-.5)*h*.087
  const root=u=>[x+lean*u,y+u*h,z+bow*u]
  const apex=deciduous?.855:.977
  const bark=h*(.007+H(4)*.004)+(deciduous?.071:.026)
  g.patch('bark',high?7:4,high?2:1,(u,v)=>{
    const a=u*tau,d=bark*(1.3-1.21*v)*(.84+.27*H(Math.round(u*7)%7))
    return add(root(v*apex),[d*cos(a),-.36*(1-v),-d*sin(a)])
  },{uv:(u,v)=>[u,v*h/3],tint:(u,v)=>.35+.23*H(Math.round(u*9))+.32*v})
  const count=high?(deciduous?52:73):(deciduous?26:36)
  const base=deciduous?.31+.16*H(19):.095+.21*H(19)
  const pigment=[.62+H(47)*.26,.66+H(42)*.22,.59+H(43)*.24]
  for(let j=0;j<count;j++){
    const t=(j+H(j,59)*.8)/count
    const a=H(5)*tau+2.39996*j+H(j,16)*.42
    const y=base+(.97-base)*t
    const radius=deciduous?sqrt(1-(1.72*t-.78)**2):min(1,1.56*(1-t))**.648
    const reach=(.64+.61*H(j,71))*(.083+.98*radius)*width
    const rise=deciduous?h*(.051+.185*H(j,47)-.059*t):
      h*(.091*H(j,43)+.126*t-.113)
    const spread=deciduous?width*(.52+.28*H(j,42)-.16*t):
      width*(.51+.48*H(j,28))*min(1,(1-t)*1.77)**.5
    const tilt=(H(j,81)-.5)*(deciduous?2.49:2.19)
    const shade=(.62+.36*t)*(.68+H(j,17)*.39)
    const p=root(deciduous?y*.858:y)
    const edge=high && (deciduous || j%3!==0)
    if(deciduous && high){
      // Different woody forks break up the cylindrical silhouette.
      const f=j%5
      const phase=f*tau/5+H(14)*tau
      const off=u=>[width*.465*u*cos(phase),h*.093*u,width*.465*u*sin(phase)]
      if(j<5){
        const low=root(base*.73)
        const end=add(root(.835),off(1))
        const mid=add(root(.53),off(.61))
        g.tube('bark',[low,mid,end],v=>bark*(.53-.44*v),{sides:4,tint:.71})
      }
      spray(g,add(p,off(.12+.83*t)),a,.87*reach,rise,spread*.86,tilt,pigment.map(k=>k*shade),species,edge)
    }else{
      spray(g,p,a,reach,rise,spread,tilt,pigment.map(k=>k*shade),species,edge)
    }
  }
}

export function forest(g){
  const ground=shoulder(g)
  const sites=[]
  for(let i=0;i<1434;i++){
    const a=hash(i,37)*tau,r=.68+.48*hash(i,13)
    let x=123*r*cos(a),z=235*r*sin(a)
    if(i<110){
      x=38+(i%2===0?-1:1)*(32+hash(i,13)*14)
      z=hash(i,71)*284-142
    }else if(i>=680 && i<935){
      x=(i%2?1:-1)*(65.74+24*hash(i,47))
      z=hash(i+81,12)*321-160
    }else if(i>=935 && i<1110){
      x=(i%2?1:-1)*(3+hash(i,97)*10.5)
      z=hash(i+41,19)*247-123
    }else if(i>=1110){
      const phi=PI*hash(i,139)
      const d=53.1+21*hash(i,91)
      x=cos(phi)*d
      z=(i%2?1:-1)*(120+sin(phi)*d)
    }
    if(i<935 && abs(x)<65 && abs(z)<176)continue
    if(sites.some(([a,b])=>(x-a)**2+(z-b)**2<2.77))continue
    sites.push([x,z])
    const dist=distance(x,z)
    const high=dist<64 || (dist<79 && hash(i,33)>.61)
    plant(g,i,x,ground(x,z),z,high)
    if(!high)continue
    // Pockets of shorter plants along the outer embankment.
    for(let k=0;k<4;k++){
      const dx=x+hash(i,k)*7-3.5,dz=z+hash(i+21,k)*7-3.5
      const foot=ground(dx,dz)-.129
      const h=.39+hash(i+2,k)**1.5*1.25
      const cell=2+Number(hash(i+7,k)<.24)
      for(let j=0;j<6;j++){
        const a=j*2.39996+2.17*i
        const tint=.51+.28*hash(i,j)
        spray(g,[dx,foot,dz],a,h*(.39+.66*hash(i+k,j)),h*(.32+.86*hash(i,j+k)),h*.54,
          1.32*hash(j,i)-.66,[tint,.96*tint,.78*tint],cell)
      }
    }
  }
}
