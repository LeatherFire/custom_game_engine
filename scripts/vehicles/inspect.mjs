// Offline inspection of the exact files the project will receive.
// Same Khronos tool as Q03. Neither validator goes into the game bundle.
import assert from 'node:assert/strict'
import {execFileSync} from 'node:child_process'
import {readFileSync,readdirSync} from 'node:fs'
import {join,relative,basename,dirname} from 'node:path'
import {ensureValidator} from '../interiors/inspect.mjs'
import {validate} from '../models/validation.mjs'
import {sha} from '../diagnostics/compile.mjs'
import {engine} from '../projects/project.mjs'

import {bodyAssets} from './breakaway.mjs'
const dir='assets/vehicles'
const binary=join(engine,'target/release/examples/model_check')

function materialFrames(data){
  const end=20+data.readUInt32LE(12)
  const doc=JSON.parse(data.toString('utf8',20,end))
  const start=end+8
  const vectors=(id,stride)=>{
    const a=doc.accessors[id]
    const v=doc.bufferViews[a.bufferView]
    assert.equal(a.componentType,5126)
    assert.equal(v.byteStride??stride*4,stride*4)
    return new Float32Array(data.buffer,data.byteOffset+start+(v.byteOffset??0)+(a.byteOffset??0),a.count*stride)
  }
  let normals=0,thick=0,frames=0
  for(const p of doc.meshes.flatMap(m=>m.primitives)){
    const material=doc.materials[p.material]
    if(material.extensions?.KHR_materials_volume?.thicknessFactor>0){
      assert(!material.doubleSided)
      thick++
    }
    if(!material.normalTexture)continue
    assert(p.attributes.NORMAL!=null && p.attributes.TANGENT!=null)
    const normal=vectors(p.attributes.NORMAL,3)
    const tangent=vectors(p.attributes.TANGENT,4)
    assert.equal(normal.length*4,tangent.length*3)
    normals++
    for(let i=0,k=0;i<tangent.length;i+=4,k+=3){
      assert(Math.abs(tangent[i+3])===1)
      assert(Math.abs(Math.hypot(tangent[i],tangent[i+1],tangent[i+2])-1)<.0005)
      assert(Math.abs(normal[k]*tangent[i]+normal[k+1]*tangent[i+1]+normal[k+2]*tangent[i+2])<.001)
      frames++
    }
  }
  return {normals,frames,thick}
}

export async function audit(root, folder=dir){
  assert.equal(process.cwd(),engine)
  ensureValidator()
  execFileSync('cargo',['build','--locked','--release','--example','model_check'],{cwd:engine,stdio:'inherit'})
  const generated=folder===dir && root!==engine ? bodyAssets() : new Map()
  const files={}
  const paths=readdirSync(join(root,folder)).filter(p=>p.endsWith('.glb')).sort()
  // The racing circuit and the flat grid share a source directory. Check
  // the exact subset distributed by this project, including unreferenced extras.
  if(root!==engine){
    const {assets}=JSON.parse(readFileSync(join(root,'Game.json')))
    const declared=assets.map(a=>a.path).filter(p=>dirname(p)===folder && p.endsWith('.glb'))
    assert.deepEqual(paths,declared.map(p=>basename(p)).sort())
  }
  for(const name of paths){
    const path=join(root,folder,name)
    const checked=await validate(path)
    const status=JSON.parse(execFileSync(binary,[relative(root,path)],{cwd:root,encoding:'utf8'}))
    const {warnings,errors,infos,hints}=checked
    assert.equal(warnings+errors,0,name+' '+JSON.stringify(checked.messages.slice(0,2)))
    assert.equal(status.status,'ok',name+' '+JSON.stringify(status.issues))
    const bytes=readFileSync(path)
    assert(bytes.equals(generated.get(join(folder,name))??readFileSync(join(folder,name))),name+' differs from the source asset')
    files[name]={sha256:sha(bytes),bytes:bytes.length,luma:status.status,errors,warnings,infos,hints,...materialFrames(bytes)}
  }
  console.log(folder,'·',paths.length,'GLBs · Khronos and Luma')
  return {schema:1,validator:'2.0.0-dev.3.10',files}
}

if(import.meta.main)console.log(JSON.stringify(await audit(engine),null,2))
