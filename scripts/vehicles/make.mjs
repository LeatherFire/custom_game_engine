import assert from 'node:assert/strict'
import {mkdirSync,readFileSync,writeFileSync} from 'node:fs'
import {tribune,tower,banner} from './paddock.mjs'
import {checker} from './checker.mjs'
import {model} from './materials.mjs'
import {writeAudio} from './audio.mjs'
import {checkKora,checkVela} from './atelier.mjs'
import {flag,mast,meshFence,surfacing,bend,ramp,rail,barrier,cone,grid,bump,gantry,workshop,distance,marker,field,hills} from './circuit.mjs'

const assets={asphalt:surfacing,gravel:g=>surfacing(g,'gravel'),wet:g=>surfacing(g,'wet'),
  flag,mast,tribune,tower,banner,'fence':meshFence,bend,ramp,rail,barrier,cone,grid,bump,gantry,workshop,marker,field,hills,
  'brake-100':g=>distance(g,'100'),'brake-50':g=>distance(g,'50'),
  'sign-wet':g=>distance(g,'WET','line'),'sign-jump':g=>distance(g,'JUMP','line'),
  'sign-pit':g=>distance(g,'PIT','line')}
const check=process.argv.includes('--check')
const dir=new URL('../../assets/vehicles/',import.meta.url)
if(!check)mkdirSync(dir,{recursive:true})
checkKora()
checkVela()
writeAudio("assets/vehicles/audio",check)
for(const name of [...Object.keys(assets),'checker']){
  const data=name==='checker'?checker():model(name,assets[name])
  const path=new URL(name+'.glb',dir)
  if(check)assert(data.equals(readFileSync(path)),name+' is out of date')
  else writeFileSync(path,data)
  const doc=JSON.parse(data.toString('utf8',20,20+data.readUInt32LE(12)))
  const tris=doc.meshes.flatMap(m=>m.primitives).reduce((sum,p)=>sum+doc.accessors[p.indices].count/3,0)
  console.log([name,tris+' triangles',data.length+' B'].join(' · '))
}
