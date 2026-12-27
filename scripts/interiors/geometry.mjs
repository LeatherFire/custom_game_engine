// Metres, Y up. A local frame lets the same turned or bent part sit on any axis.
import { hash, meshFile } from '../mesh-kit.mjs'
import { makeSurface } from './surfaces.mjs'

const {abs, min, max, hypot, sin, cos, PI} = Math
export const tau = 2*PI
export const X = [1,0,0], Y = [0,1,0], Z = [0,0,1]
export const add = ([a,b,c],[x,y,z]) => [a+x,b+y,c+z]
export const sub = ([a,b,c],[x,y,z]) => [a-x,b-y,c-z]
export const mul = ([x,y,z],s) => [x*s,y*s,z*s]
export const dot = ([a,b,c],[x,y,z]) => a*x+b*y+c*z
export const cross = ([a,b,c],[x,y,z]) => [b*z-c*y,c*x-a*z,a*y-b*x]
export const unit = v => mul(v,1/hypot(...v))
export const lerp = (a,b,t) => add(a,mul(sub(b,a),t))
export const clamp = (t,a=0,b=1) => min(b,max(a,t))
export const rx = r => [X,[0,cos(r),sin(r)],[0,-sin(r),cos(r)]]
export const ry = r => [[cos(r),0,-sin(r)],Y,[sin(r),0,cos(r)]]
export const rz = r => [[cos(r),sin(r),0],[-sin(r),cos(r),0],Z]
export const apply = ([a,b,c],[x,y,z]) => add(add(mul(a,x),mul(b,y)),mul(c,z))
export const compose = (a,b) => b.map(v=>apply(a,v))
export const identity = [X,Y,Z]
const origin = [0,0,0]

export function axis(y) {
  y=unit(y)
  const x=unit(cross(y,abs(y[2])<.94 ? Z : X))
  return [x,y,cross(x,y)]
}

// Geometry batches share their glTF material. The tint, when present, is
// linear COLOR_0. A single material can cover many different book bindings.
export function builder(name,surface=makeSurface) {
  const file=meshFile('Luma • '+name)
  file.doc.nodes[0].name=name
  const library=new Map()
  let centre=origin, basis=identity
  const at = v => add(centre,apply(basis,v))
  function group(p,rotation,draw) {
    const old=centre, frame=basis
    centre=at(p)
    basis=compose(basis,rotation)
    try {draw()} finally {centre=old; basis=frame}
  }
  function material(key) {
    if(!library.has(key)) library.set(key,surface(file,key))
    return library.get(key)
  }
  function vertex(m,p,n,uv,tint) {
    if(!p.every(Number.isFinite)||!n.every(Number.isFinite)||!uv.every(Number.isFinite))
      throw Error('Invalid surface in '+name+' · '+file.doc.materials[m.material].name+' at '+p)
    if(tint!==undefined&&!m.tint) m.tint=Array(m.p.length/3*4).fill(255)
    if(m.tint) {
      const color=tint??1
      for(let a=0;a<3;a++) m.tint.push(Math.round(255*clamp(color[a]??color)))
      m.tint.push(255)
    }
    m.p.push(...at(p))
    m.n.push(...apply(basis,n))
    m.uv.push(...uv)
  }
  // u x v points outward. For analytic patches without supplied normals,
  // finite differences at the very same parameters keep the join smooth.
  function patch(key,w,h,position,opts={}) {
    const m=material(key), base=m.p.length/3
    const {normal,uv,tint,flip=false}=opts
    if(m.charts) m.charts.push({base,w,h})
    function triangle(a,b,c) {
      if(flip) m.idx.push(a,c,b)
      else m.idx.push(a,b,c)
    }
    for(let j=0;j<=h;j++) for(let i=0;i<=w;i++) {
      const u=i/w,v=j/h,t=.00001
      const p=position(u,v)
      const n=normal?normal(u,v,p):unit(cross(
        sub(position(min(1,u+t),v),position(max(0,u-t),v)),
        sub(position(u,min(1,v+t)),position(u,max(0,v-t)))))
      vertex(m,p,flip?mul(n,-1):n,uv?uv(u,v,p):[u,v],typeof tint==='function'?tint(u,v,p):tint)
      if(i<w && j<h) {
        const a=base+i+(w+1)*j,b=a+w+1
        if(!(j===0&&opts.pole0)) triangle(a,a+1,b)
        if(!(j===h-1&&opts.pole1)) triangle(a+1,b+1,b)
      }
    }
  }

  // A subdivided bevel rounds both the edges and the eight corners. The
  // long axis of a board follows its grain even on vertical furniture legs.
  function box(key,p,size,r=0,opts={}) {
    const half=mul(size,.5)
    if(min(...half)<=0) throw Error('Empty box: '+key)
    r=clamp(r,0,min(...half)*.999)
    const core=half.map(s=>s-r)
    const steps=opts.steps??(r>=.022?3:1)
    const coords=half.map(s=>{
      if(!r) return [-s,s]
      const edge=Array.from({length:steps+1},(_,i)=>s-r*i/steps)
      return [...edge.map(t=>-t),...edge.reverse()]
    })
    const seed=material(key).p.length
    const [start,end]=opts.offset??[hash(seed,36),hash(seed,91)]
    const scale=opts.tile??material(key).tile
    const grain=opts.grain??size.indexOf(max(...size))
    for(let a=0;a<3;a++) for(const sign of [-1,1]) {
      const b=(a+1)%3,c=(a+2)%3
      const nb=coords[b].length-1,nc=coords[c].length-1
      const outer=(u,v)=>{
        const d=[0,0,0]
        d[a]=sign*half[a]
        d[b]=sign*coords[b][Math.round(u*nb)]
        d[c]=coords[c][Math.round(v*nc)]
        return d
      }
      const flat=d=>d.map((x,i)=>clamp(x,-core[i],core[i]))
      const normal=(u,v)=>{
        if(!r) return mul(identity[a],sign)
        const q=outer(u,v)
        return unit(sub(q,flat(q)))
      }
      patch(key,nb,nc,(u,v)=>{
        const d=outer(u,v)
        return add(p,r?add(flat(d),mul(normal(u,v),r)):d)
      },{normal,uv:(u,v,q)=>{
        const d=sub(q,p)
        const s=grain===c?c:b,t=grain===c?b:c
        if(opts.fit&&a===1) return [d[0]/size[0]+.5,.5-d[2]/size[2]]
        return opts.fit?[d[b]/size[b]+.5,.5-d[c]/size[c]]:
          [start+d[s]/scale,end+d[t]/scale]
      },tint:opts.tint})
    }
  }

  // Profile order follows the outside from the lower pole towards the top.
  // A return along the inside gives a hollow vessel with a real inner wall.
  function lathe(key,p,profile,opts={}) {
    const {segments=40,smooth=false,tint}=opts
    const scale=opts.tile??material(key).tile
    let v0=0
    const repeats=opts.repeat??tau*max(...profile.map(([r])=>r))/scale
    const tangent=(i,k)=>sub([...profile[k],0],[...profile[i],0])
    for(let i=1;i<profile.length;i++) {
      const [a,b]=profile[i-1],[c,d]=profile[i]
      const delta=hypot(c-a,d-b)
      if(delta<1e-7||(!a&&!c)) continue
      const ring=(u,v)=>[sin(u*tau),0,cos(u*tau)]
      patch(key,segments,1,(u,v)=>add(p,add(mul(ring(u),v?c:a),mul(Y,v?d:b))),{
        normal:(u,v)=>{
          const j=i-1+v
          const [dr,dy]=smooth?tangent(max(0,j-1),min(profile.length-1,j+1)):[c-a,d-b]
          return unit(add(mul(ring(u),dy),mul(Y,-dr)))
        },
        uv:(u,v,q)=>abs(d-b)<1e-8?[(q[0]-p[0])/scale+.5,(q[2]-p[2])/scale+.5]:
          [u*repeats,(v0+delta*v)/scale],
        pole0:!a,pole1:!c,tint
      })
      v0+=delta
    }
  }
  function drum(key,p,r,h,bevel=0,opts={}) {
    const t=h/2,b=clamp(bevel,0,min(r,t)*.98)
    const profile=b?[[0,-t],[r-b,-t],[r-b*.293,-t+b*.293],[r,-t+b],
      [r,t-b],[r-b*.293,t-b*.293],[r-b,t],[0,t]]:
      [[0,-t],[r,-t],[r,t],[0,t]]
    lathe(key,p,profile,opts)
  }
  function rod(key,a,b,r,opts={}) {
    const d=sub(b,a),h=hypot(...d)
    if(h<1e-7) throw Error('Empty rod: '+key)
    group(a,axis(d),()=>lathe(key,origin,[[0,0],[r,0],[opts.end??r,h],[0,h]],{segments:12,...opts}))
  }
  // Parallel transport avoids the sudden twist of independent Frenet frames.
  function tube(key,path,r,opts={}) {
    const {sides=9,tint}=opts, len=path.length-1
    const frames=[],arcs=[0]
    for(let j=0;j<=len;j++) {
      const d=unit(sub(path[min(len,j+1)],path[max(0,j-1)]))
      const last=frames.at(-1)
      const n=last?unit(cross(last[1],d)):axis(d)[0]
      frames.push([n,cross(d,n)])
      if(j) arcs.push(arcs[j-1]+hypot(...sub(path[j],path[j-1])))
    }
    const normal=(u,v)=>{
      const [n,b]=frames[Math.round(v*len)]
      return add(mul(n,cos(u*tau)),mul(b,sin(u*tau)))
    }
    patch(key,sides,len,(u,v)=>add(path[Math.round(v*len)],
      mul(normal(u,v),typeof r==='function'?r(v):r)),{
      normal,uv:(u,v)=>[u,arcs[Math.round(v*len)]/material(key).tile],tint,
    })
  }
  function ball(key,p,size,opts={}) {
    const {segments=24,rings=14,tint}=opts
    const radii=mul(size,.5)
    const sample=(u,v)=>[sin(tau*u)*sin(PI*v),-cos(PI*v),cos(tau*u)*sin(PI*v)]
    patch(key,segments,rings,(u,v)=>add(p,sample(u,v).map((a,i)=>a*radii[i])),{
      normal:(u,v)=>unit(sample(u,v).map((a,i)=>a/radii[i])),
      tint,pole0:true,pole1:true,
    })
  }
  return {group,material,box,patch,drum,rod,tube,ball,lathe,file}
}
