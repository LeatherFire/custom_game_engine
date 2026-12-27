// Run from the repository root. Each named model remains useful on its own.
import {mkdirSync,readFileSync,writeFileSync} from 'node:fs'
import {parseArgs} from 'node:util'
import {maps} from './maps.mjs'
import {views} from '../../game/night-camera.ts'
const {values,positionals:which}=parseArgs({allowPositionals:true,
  options:Object.fromEntries(['check','maps','models','graphics','sound','plain','layout'].map(key=>[key,{type:'boolean'}]))})
const {check}=values
const all=!values.maps&&!values.models&&!values.graphics&&!values.sound
const root=new URL('../../assets/night/',import.meta.url)
const names=which.length?which:undefined
function emit(key,bytes) {
  const path=new URL(key,root)
  if(check){
    if(!readFileSync(path).equals(bytes))throw Error('Regenerate '+key)
  } else {
    mkdirSync(new URL('./',path),{recursive:true})
    writeFileSync(path,bytes)
  }
}
if(all||values.maps) maps(emit,names)
if(all||values.graphics) (await import('./graphics.mjs')).graphics(emit,names)
if(all||values.sound) (await import('./sound.mjs')).sound(emit)
if(all||values.models) {
  const {geometry}=await import('./static.mjs')
  const {files,layout,objects,range}=geometry(!values.plain)
  if(values.layout) {
    mkdirSync('.tools/night',{recursive:true})
    writeFileSync('.tools/night/scene.json',JSON.stringify({layout,objects,range,views}))
  }
  let total=0,groups=0,length=0
  for(const key of names??Object.keys(files)) {
    const {mesh,finish}=files[key]
    const bytes=mesh.encode({explicit:true,finish})
    const n=mesh.batches.reduce((s,m)=>s+m.idx.length/3,0)
    const calls=mesh.batches.length
    total+=n;groups+=calls;length+=bytes.length
    emit(key+'.glb',bytes)
    console.log([key,n,calls,bytes.length].join('\t'))
  }
  console.log(['I02',total,groups,length].join('\t'))
}
if(all&&check&&!names)(await import('./inventory.mjs')).verify()
console.log(check?'I02 · files match':'I02 · generated')
