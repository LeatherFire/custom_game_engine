import {parseArgs} from 'node:util'
import {aim,camera,project} from '../scenes/create.mjs'
import {driving} from '../vehicles/bindings.mjs'
import {racer} from '../vehicles/create.mjs'
import {bodyAssets} from '../vehicles/breakaway.mjs'

export function pier(){
  const view=camera([3.16,1.43,8.74],[-.58,2.22,-2.01],43)
  Object.assign(view.camera,{natural:true,style:{preset:'line',contour:93,tones:7}})
  const nodes=[
    {id:'vela',name:'Vela GT',vehicle:racer(false),transform:{position:[-.35,.62024,0],rotation:[0,2.98,0]}},
    view,{id:'sun',sun:{intensity:1.29},transform:{rotation:aim([-.57,-1.32,-.62])}},
    ...Object.entries({row:'Dükkânlar / Shops',greens:'Palmiyeler / Palms',furniture:'Sokak / Street'}).map(([id,name])=>({id,name}))
  ]
  const add=(id,part,position=[0,0,0],angle=0,parent,boxSize,scale=[1,1,1])=>
    nodes.push({id,parent,mesh:{model:'assets/pier/'+part+'.glb'},
      transform:{position,rotation:[0,angle,0],scale},...(boxSize?{body:{boxSize}}:{})})
  // The visible asphalt is y=0. Use a thin, single box beneath the artwork
  // so the raised kerbs never turn the entire road into a ramp.
  add('lane','avenue')
  nodes.push({id:'base',mesh:'box',transform:{position:[0,-.18,0],scale:[10.8,.352,130]},body:{}})
  add('harbour','jetty')
  add('tram','terminus',[0,0,53],Math.PI)
  add('power','catenary',[0,0,0],0,'furniture')
  add('signal','crossing',[-5.81,0,.1],0,'furniture')
  add('light','crossing',[5.81,0,-13.47],Math.PI,'furniture')
  for(const s of [-1,1]){
    const side=s===1?'east':'west'
    const guard=(id,position,scale)=>nodes.push({id:side+'-'+id,parent:'furniture',mesh:'box',material:{color:'#ddd5c5'},transform:{position,scale},body:{}})
    guard('kerb',[s*5.49,.03,0],[.22,.22,130])
    guard('shops',[s*11.6,1.45,0],[6.1,2.91,130])
    add(side+'-end','buffer',[0,0,s*44],s===1?Math.PI:0,'furniture')
    guard('end-base',[0,.35,s*44],[10.27,.69,.32])
    for(let i=0;i<10;i++){
      const part=['kora','umi','pier'][(i+(s===1?3:2))%3]
      add(side+'-'+part+'-'+i,part,[s*8.45,.12,39.18-8.88*i],-s*Math.PI/2,'row')
    }
    for(let i=0;i<8;i++){
      const h=.88+.16*Math.cos(s+4*i)
      add(side+'-palm-'+i,'palm',[s*6.38,.132,42.2-10.3*i+s*2],s*i,'greens',null,[h,h,h])
    }
    for(let i=0;i<4;i++)nodes.push({id:side+'-cone-'+i,parent:'furniture',transform:{position:[s*(4.12-i*.13),0,3.5-i*1.17]},mesh:{model:'assets/vehicles/cone.glb'}})
  }
  return {schema:1,fog:false,nodes}
}

export function createPier(dir,language='ts',title='Rıhtım 07',id){
  const main=pier()
  const v=main.nodes[0].vehicle
  const paths=new Set([v.chassis,v.wheelModel,...v.panels.map(p=>p.model),...v.wheels.flatMap(w=>[w.upright,...w.links.map(l=>l.model)]),
    ...Object.values(v.audio).filter(s=>typeof s==='string'),...main.nodes.map(n=>n.mesh?.model).filter(Boolean)])
  return project(dir,language,title,{main},[...paths].map(path=>[path,'licenses/'+path.split('/')[1]+'.md']),
    ['vehicles','pier'].map(key=>['assets/'+key+'/LICENSE.md','licenses/'+key+'.md']),'scripts/pier/game',id,
    'Kamera → Görsel stil. Sürüş için WASD, kamera için C, başa dönmek için R. Bu kısa caddede iki uçta durdurucu var.\n\n'+
    'Camera → Visual style. Drive with WASD, switch views with C and reset with R. Barriers close both ends of this short block.',driving(),bodyAssets('coupe'))
}
if(import.meta.main){
  const {positionals,values}=parseArgs({allowPositionals:true,options:{lang:{type:'string',default:'ts'}}})
  if(positionals.length!==1)throw Error('npm run pier:demo -- DIR [--lang ts|rust]')
  console.log(createPier(positionals[0],values.lang))
}
