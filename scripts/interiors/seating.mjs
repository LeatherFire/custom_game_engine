// Upholstery at human scale. Cushions deform around the seam, with
// separate piping following the same section as the filled volume.
import {hash} from '../mesh-kit.mjs'
import {throwBlanket} from './objects.mjs'
import {add,mul,rx,ry,rz,compose,tau,clamp} from './geometry.mjs'
const {min,max,abs,sin,cos,exp,pow,PI}=Math

function pad(g,key,p,size,{round=6,side=0,seam=key,seed=0,trim=.0032,steps=14,tile=.43}={}) {
  const half=mul(size,.5)
  const warp=t=>sin((t-.5)*2.8)/sin(1.4)
  function point(d) {
    const shape=pow(abs(d[0])**round+abs(d[1])**round+abs(d[2])**round,-1/round)
    let [x,y,z]=mul(d,shape)
    // Gather the cloth just in from the two seams. Slightly irregular
    // spacing and depth vary the folds between otherwise matching pads.
    const wave=.67*sin(25*x+5*y+seed)+.35*sin(32*x-7*z+seed)+sin(22*z-4*y)
    const pinch=exp(-((abs(y)-.56)**2)/.0016)
    const fold=clamp((max(abs(x),abs(z))-.65)*3)*.009*wave
    const ease=1-.009*pinch
    y*=1+fold-.045*side*(1-x*x)*(1-z*z)
    z*=ease+.006*sin(tau*x-4*y+seed)
    x*=ease+.004*cos(6*z+4*y)
    return add(p,[x*half[0],y*half[1],z*half[2]])
  }
  for(let a=0;a<3;a++) for(const sign of [-1,1]) {
    const b=(a+1)%3,c=(a+2)%3
    function coord(u,v) {
      const d=[0,0,0]
      d[a]=sign
      d[b]=sign*warp(u)
      d[c]=warp(v)
      return point(d)
    }
    g.patch(key,steps,steps,coord,{
      uv:(u,v,q)=>[(q[b]+.25*q[a])/tile,(q[c]-.24*q[a])/tile],
      tint:(u,v,q)=>.84+.16*clamp(1.1+(q[1]-p[1])/half[1]),
    })
  }
  if(trim) for(const sign of [-1,1]) {
    const path=[]
    for(let i=0;i<=120;i++) {
      const a=tau*i/120,x=sin(a),z=cos(a)
      const f=1/max(abs(x),abs(z))
      path.push(point([x*f,.555*sign,z*f]))
    }
    g.tube(seam,path,trim,{sides:6})
  }
}

// Filled square cushions use a sewn perimeter, soft centre and pinched
// corners. Both sides meet at z=0, even when turned to face another chair.
export function pillow(g,key,p,width,height,turn,seed) {
  g.group(p,turn,()=>{
    const phase=hash(seed,62)*tau
    const f=t=>sin((t-.5)*PI)
    const at=(x,y,sign)=>{
      const u=1-x*x,v=1-y*y
      const a=sin(28*x+3*y+phase)+.37*sin(65*x+6*y-3*phase)
      const b=sin(34*y-2*x-phase)+.43*sin(53*y+2*x+phase)
      const depth=.128*pow(max(0,u*v),.41)*(1+.085*a*exp(-3*v)+.093*b*exp(-4*u))
      const tuck=exp(-((x-.27)**2+(y-.04)**2)/.067)
      return [width*.5*x*(.936+.064*y*y+.017*sin(4*y+phase)),
        height*.5*y*(.97+.06*x*x+.021*sin(3*x-phase))+.008*x,
        sign*depth*(1-.1*tuck)+.033*sin(3*x+phase)*y*y+.036*x*x-.021*y]
    }
    for(const sign of [1,-1]) g.patch(key,40,32,(u,v)=>at(f(u)*sign,f(v),sign),{
      uv:(u,v)=>[.68*f(u),.63*f(v)],
      tint:(u,v)=>.75+.25*clamp((v-.15)*3),
    })
    const path=[]
    for(let i=0;i<4;i++) for(let j=0;j<36;j++) {
      const q=2*j/36-1
      const [x,y]=[[-1,q],[q,1],[1,-q],[-q,-1]][i]
      path.push(at(x,y,1))
    }
    g.tube(key,[...path,path[0]],.004,{sides:7})
  })
}

export function sofa(g) {
  const {box,group,drum}=g
  for(const x of [-1.48,0,1.48]) for(const z of [-.39,.39])
    drum('smoked',[x,.053,z],.064,.106,.006,{segments:18})
  box('walnut',[0,.114,0],[3.25,.111,.94],.028)
  box('ecru',[0,.216,0],[3.38,.195,1.034],.074)
  box('ecru',[0,.519,-.429],[3.365,.54,.222],.105)
  for(const s of [-1,1]) {
    pad(g,'ecru',[s*1.524,.422,.04],[.357,.529,1.018],{round:5.7,trim:.0038,steps:14})
    pad(g,'ecru',[s*.666,.38,.109],[1.346,.248,.898],{round:8,side:1,seed:2*s,steps:20})
    group([s*.668,.668,-.26],rx(-.182),()=>{
      pad(g,'ecru',[0,0,0],[1.36,.596,.322],{round:5.4,steps:19,seed:7*s})
    })
  }
  throwBlanket(g)
  pillow(g,'moss',[-1.063,.746,.055],.51,.54,compose(ry(.27),compose(rx(-.28),rz(-.1))),7)
  pillow(g,'saffron',[-.834,.641,.227],.446,.338,compose(ry(.21),compose(rx(-.43),rz(-.13))),3)
  pillow(g,'flax',[1.112,.721,.05],.5,.475,compose(ry(-.4),compose(rx(-.32),rz(.13))),4)
  pillow(g,'paprika',[.864,.676,.185],.396,.393,compose(ry(-.33),compose(rx(-.34),rz(.19))),1)
}

// Curved bentwood lounge chair. Two sets of legs carry a continuous
// wrap-around rail. The backrest and seat share the same timber pitch.
export function lounge(g,key,wood) {
  const {group,box,rod,tube}=g
  for(const s of [-1,1]) {
    rod(wood,[s*.343,.022,.331],[s*.319,.578,.232],.026,{end:.038,segments:16})
    rod(wood,[s*.352,.022,-.315],[s*.269,.659,-.244],.025,{end:.034,segments:16})
    for(const z of [.331,-.315]) g.drum('brass',[s*(z>0?.343:.352),.016,z],.0265,.032,.003,{segments:18})
    rod(wood,[s*.316,.31,.26],[s*.319,.277,-.267],.032)
  }
  group([0,.293,0],rx(-.086),()=>{
    box(wood,[0,0,0],[.704,.075,.671],.037)
    pad(g,key,[0,.107,.018],[.668,.164,.657],{round:6.5,trim:.0027})
  })
  group([0,.59,-.293],rx(-.235),()=>{
    pad(g,key,[0,.085,0],[.64,.529,.164],{round:5.4,trim:.0027})
    for(const y of [-.02,.184]) box(wood,[0,y,-.092],[.642,.081,.041],.019)
  })
  const curve=u=>{
    const t=u*PI*1.305-.1525*PI
    return [.362*cos(t),.625+.067*sin(t)-.026*cos(2*t),.029-.427*sin(t)]
  }
  const rail=Array.from({length:81},(_,i)=>curve(i/80))
  tube(wood,rail,.035,{sides:16})
  for(const i of [0,80]) g.ball(wood,rail[i],[.07,.07,.07],{segments:16,rings:9})
  for(const end of [0,1]) {
    const path=Array.from({length:26},(_,i)=>curve(min(1,abs(end-.205*i/25))))
    tube(key,path,.037,{sides:20})
    for(const pt of [path[0],path.at(-1)]) g.ball(key,pt,[.074,.074,.074],{segments:18,rings:10})
  }
}
