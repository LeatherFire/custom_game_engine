// Report the dimensions of the source meshes and the instantiated assemblies.
// These are authoring counts. They include no shadows, LOD decisions or passes.
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {join} from 'node:path'
import {sha} from '../diagnostics/compile.mjs'
import {engine} from '../projects/project.mjs'
import {checkFit} from './atelier.mjs'

function geometry(bytes){
  assert.equal(bytes.readUInt32LE(0),0x46546c67)
  assert.equal(bytes.readUInt32LE(8),bytes.length)
  const doc=JSON.parse(bytes.toString('utf8',20,20+bytes.readUInt32LE(12)))
  const primitives=doc.meshes.flatMap(m=>m.primitives)
  let triangles=0
  for(const p of primitives){
    assert.equal(p.mode??4,4)
    assert.ok(p.attributes.NORMAL!=null && p.attributes.POSITION!=null)
    const count=doc.accessors[p.indices].count
    assert(count>0 && count%3===0)
    triangles+=count/3
  }
  assert(doc.images?.every(i=>i.bufferView!=null && !i.uri)!==false)
  assert(doc.buffers.every(b=>!b.uri))
  return {sha256:sha(bytes),bytes:bytes.length,triangles,materials:doc.materials.length}
}

export function inventory(document,root=engine,review=(v,id)=>checkFit(v,id==='kora'),generated=new Map()){
  const files={},cars={}
  for(const node of document.nodes){
    const v=node.vehicle
    if(!v)continue
    const fit=review(v,node.id)
    const cluster=v.instruments
    const instances=[v.chassis,...(v.panels??[]).flatMap(p=>[p.model,p.upperModel]),
      cluster?.steeringWheel?.model,cluster?.speedometer?.model,cluster?.selector?.model].filter(Boolean)
    for(const w of v.wheels){
      instances.push(w.model??v.wheelModel,w.upright,...w.links.map(l=>l.model))
    }
    const distinct=[...new Set(instances)]
    for(const file of distinct) files[file]??=geometry(generated.get(file)??readFileSync(join(root,file)))
    cars[node.id]={fit,instances:instances.length,files:distinct.length,
      links:v.wheels.reduce((n,w)=>n+w.links.length,0),
      triangles:instances.reduce((n,file)=>n+files[file].triangles,0),
      bytes:distinct.reduce((n,file)=>n+files[file].bytes,0)}
  }
  return {schema:1,cars,files}
}
