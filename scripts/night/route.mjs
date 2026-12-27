// Shared, deterministic user input for Metal, WebGPU and the JS tests.
// All pointer coordinates are normalized to a 16:9 canvas. Only the CPU
// test injects known model ids. Both GPU players perform actual ray picks.
import {views} from '../../game/night-camera.ts'
const dot=(a,b)=>a.reduce((t,x,i)=>t+x*b[i],0)
const sub=(a,b)=>a.map((x,i)=>x-b[i])
const unit=a=>a.map(x=>x/Math.hypot(...a))
export function project(point,{position:eye,target,fov}=views[0]) {
  const f=unit(sub(target,eye)),r=unit([-f[2],0,f[0]])
  const u=[-r[2]*f[1],r[2]*f[0]-r[0]*f[2],r[0]*f[1]]
  const a=sub(point,eye),s=2*Math.tan(fov*Math.PI/360)*dot(a,f)
  return [.5+dot(a,r)/s*9/16,.5-dot(a,u)/s]
}
const hit=(name,part,point,steps=18)=>({name,part,steps,click:project(point)})
const walk=(name,keys,steps)=>({name,keys,steps})
const tap=(name,part,steps=52)=>({name,part,steps,click:[.488,.521]})
const yaw=Math.atan2(2.399,-2.652)
const pitch=Math.atan2(-.102,Math.hypot(2.399,2.652))
export const route=[
  {name:'steady',steps:1},
  hit('hold','online',[2.39,1.407,.174]),
  hit('online','hold',[2.39,1.407,.174]),
  hit('stop','grille',[.918,2.85,-2.605]),
  hit('spin','grille',[.918,2.85,-2.605]),
  hit('night','bed',[.776,.586,-1.526],32),
  hit('lit','remote',[-1.677,.512,1.994],32),
  hit('radio','radio',[-1.679,.552,.642]),
  hit('turn','sentinel',[2.541,1.321,1.648],59),
  hit('pass','pass',[-1.397,.485,1.416]),
  hit('sit','chair',[-.825,.786,-1.632]),
  {name:'stand',steps:132,x:(Math.PI-yaw)/.0041,y:pitch/.0041,keys:1},
  {name:'hall',steps:160,x:-Math.PI/2/.0041,keys:1},
  walk('pad',2,11),
  tap('open','hatch'),
  walk('arrival',1,129),
  walk('back',4,129),
  // The open panel has slid behind the wall. Use the lit wall reader.
  {name:'close',part:'ready',steps:52,click:project([6.535,1.315,3.948],
    {position:[4.078,1.462,2.764],target:[5.078,1.462,2.764],fov:63})},
  walk('blocked',1,106),
]
export const columns=['name','steps','x','y','wheel','axis','keys','u','v']
export function fields({name,steps,x=0,y=0,wheel=0,axis=0,keys=0,click=[-1,-1]}){
  return [name,steps,x,y,wheel,axis,keys,...click].map(v=>typeof v==='number'?Math.fround(v):v)
}
export const tsv=()=>[columns,...route.map(fields)].map(row=>row.join('\t')+'\n').join('')
