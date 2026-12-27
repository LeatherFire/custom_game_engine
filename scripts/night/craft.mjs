// Millimetre-scale details. Signs and sheets face +Z, with +Y up.
import {add,sub,mul,unit,lerp,clamp,rx,ry,rz,identity,tau} from '../interiors/geometry.mjs'
import {hash} from '../mesh-kit.mjs'
export * from '../interiors/geometry.mjs'
export {hash}
const {sin,cos,PI,hypot,min,max}=Math
export const O=[0,0,0]
export const halves=[-1,1]
export const times=(n,f)=>Array.from({length:n},(_,i)=>f(i,i/(n-1)))
export const pol=(r,a,z=0)=>[r*cos(a),r*sin(a),z]
export function arc(x,y,r,a,b,z,n=16) {
  return times(n,(_,t)=>add([x,y,z],pol(r,a+(b-a)*t)))
}
export function curve(pts,n=7) {
  const path=[]
  for(let i=0;i<pts.length-1;i++){
    const a=pts[max(0,i-1)],b=pts[i],c=pts[i+1],d=pts[min(pts.length-1,i+2)]
    for(let j=0;j<n;j++){
      const t=j/n
      path.push(b.map((v,k)=>v+.5*t*(c[k]-a[k]+t*(2*a[k]-5*v+4*c[k]-d[k]+t*(3*v-3*c[k]+d[k]-a[k])))))
    }
  }
  path.push(pts.at(-1))
  return path
}
export const cable=(g,key,pts,r=.006,sides=8,n=7)=>g.tube(key,curve(pts,n),r,{sides})
export function elbow(g,key,pts,r=.033,radius=.16) {
  // Quadratic fillets with straight runs and no cusps at the joints.
  const path=[pts[0]]
  for(let i=1;i+1<pts.length;i++) {
    const p=pts[i],a=sub(pts[i-1],p),b=sub(pts[i+1],p)
    const w=min(radius,hypot(...a)*.475,hypot(...b)*.475)
    const start=add(p,mul(unit(a),w)),end=add(p,mul(unit(b),w))
    for(let j=0;j<=9;j++){
      const t=j/9
      path.push(lerp(lerp(start,p,t),lerp(p,end,t),t))
    }
  }
  path.push(pts.at(-1))
  g.tube(key,path,r,{sides:14})
}
export function ring(g,key,p,inside,outside,depth,bevel=.002,segs=80) {
  const a=inside,b=outside,d=depth/2,r=min(d*.68,(b-a)*.34,bevel)
  g.group(p,rx(PI/2),()=>g.lathe(key,O,[[a,-d],[b,-d],[b,d-r],[b-r,d],[a+r,d],[a,d-r],[a,-d]],{segments:segs}))
}
export function screw(g,p,r=.009,key='raw') {
  const [x,y,z]=p
  g.rod(key,[x,y,z-.001],[x,y,z+.003],r,{segments:8,end:r*.84})
  g.rod('dark',[x,y,z+.003],[x,y,z+.0036],r*.44,{segments:6})
}
export function corners(g,[x,y,z],w,h,r=.007,key='raw'){
  for(const a of halves)for(const b of halves)screw(g,[x+a*w/2,y+b*h/2,z],r,key)
}
export function face(g,key,[x,y,z],w,h,{tint,uv=[0,0,1,1]}={}) {
  g.patch(key,1,1,(u,v)=>[x+(u-.5)*w,y+(v-.5)*h,z],{
    uv:(u,v)=>[uv[0]+uv[2]*u,uv[1]+uv[3]*(1-v)],tint,
  })
}
export function vent(g,p,w,h,n=8) {
  g.group(p,identity,()=>{
    g.box('rubber',O,[w+.021,h+.02,.018],.007)
    g.box('black',[0,0,.009],[w,h,.009])
    times(n,(i,t)=>g.group([0,(t-.5)*(h-h/n),.014],rx(.51),()=>{
      g.box('enamel',O,[w-.006,h/n*.59,.018])
      g.box('raw',[0,.25*h/n,.009],[w-.009,.002,.002])
    }))
  })
}
export function leaf(g,b,a,rise,reach,width,fall,k){
  const pose=(u,v)=>{
    const mid=sin(PI*v),f=(2*u-1),l=reach*v
    const x=f*width*powSafe(mid,.71)*(1.08-.14*v)
    const y=rise*(v+.24*mid)-fall*v*v+width*mid*(-.29*f*f+.21*f*sin(k+v*4)+.026*cos(15*v+3*f))
    return add(b,[cos(a)*l-sin(a)*x,y,sin(a)*l+cos(a)*x])
  }
  g.patch('leaf',8,16,(u,v)=>pose(u,.013+v*.982),{uv:(u,v)=>[u,v],tint:(u,v)=>{
    const t=.33+.38*v+.32*hash(k,4)+.048*cos(60*v-12*Math.abs(u-.5))
    return [t*(.67+.34*v),t,t*.77]
  }})
  g.tube('ribs',times(9,(_,t)=>add(pose(.5,t*.87),[0,.0014,0])),v=>width*.018*(1.04-v),{sides:4})
}
const powSafe=(t,e)=>max(0,t)**e
