// B01 · Audit the index ranges actually produced by the Rust simplifier.
// node scripts/check-static-contact.mjs .tools/b01/stone.bin
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {footprints} from '../game/footprints.ts'
import river, {gridX,gridZ,level,rocks,stoneY} from '../game/river.ts'
import {xs,zs} from '../game/valley-field.ts'
import {collectValley} from './check-valley-contact.mjs'
import {readNodes} from './footprint.mjs'
import {gridSurface,inspectParts} from './ground-check.mjs'

// Rust walks these four flat roots with a stack. They share a single material
// buffer, in reverse GLB scene order. Level zero must match that buffer exactly.
function levels(file) {
  const nodes=readNodes('stone')
  assert.equal(nodes.length,4)
  const offsets=[]
  let count=0
  for(let i=nodes.length-1;i>=0;i--) {
    offsets[i]=count
    count+=nodes[i].vertices.length
  }
  let pos=0
  const word=()=>{
    const value=file.readUInt32LE(pos)
    pos+=4
    return value
  }
  const steps=word()
  assert.equal(steps,5,'Expected full geometry and four LOD ranges')
  const result=[]
  for(let step=0;step<steps;step++) {
    const parts=nodes.map(({vertices})=>({vertices,indices:[]}))
    const length=word()
    assert(length>0 && length%3===0 && pos+4*length<=file.length,'Invalid index count')
    for(let k=0;k<length;k+=3) {
      const a=word(), b=word(), c=word()
      const i=offsets.findIndex(base=>base<=a)
      const part=parts[i], base=offsets[i], end=base+part.vertices.length
      assert(a<end && b>=base && b<end && c>=base && c<end,'Out-of-bounds or cross-stone triangle')
      assert(a!==b && b!==c && c!==a,'Collapsed triangle')
      part.indices.push(a-base,b-base,c-base)
    }
    for(const [i,{indices,vertices}] of parts.entries()) {
      if(!step) assert.deepEqual(indices,nodes[i].indices,'Level zero does not match the stone GLB')
      else assert(indices.length && indices.length<=result[step-1].parts[i].indices.length)
      // Coincident UV seam vertices may represent the same sample. Check
      // positions at the precision used by the footprint generator.
      const key=p=>p.map(x=>Number(x.toFixed(6))).join(',')
      const used=new Set([...new Set(indices)].map(j=>key(vertices[j])))
      const {points,topPoint}=footprints.stone[i]
      assert.equal(points.length,12)
      for(const sample of [...points,topPoint])
        assert(used.has(key(sample)), 'Missing anchor in level '+step+' stone '+(i+1))
    }
    result.push({parts,triangles:length/3})
  }
  assert.equal(pos,file.length,'Unexpected trailing indices')
  assert(result.at(-1).triangles<result[0].triangles,'No reduced stone range exercised')
  return result
}

function audit(scene,variants,placements,ground,water) {
  let original
  for(const [step,{parts,triangles}] of variants.entries()) {
    const inspect=inspectParts(parts,ground,water)
    const rows=[]
    for(const item of placements) {
      const [x,y,z]=item.position.map(Math.fround), size=Math.fround(item.size)
      const c=Math.cos(Math.fround(item.yaw))*size, s=Math.sin(Math.fround(item.yaw))*size
      for(const [i,contact] of inspect(item).entries()) {
        const {points}=footprints.stone[i]
        const support=points.filter(([u,h,v])=>y+h*size<ground(x+c*u+s*v,z-s*u+c*v)).length
        rows.push({...contact,support})
      }
    }
    original??=rows
    const min=f=>Math.min(...rows.map(f))
    const delta=field=>Math.max(...rows.map((r,i)=>Math.abs(r[field]-original[i][field])))
    const crossings=rows.filter(r=>r.crossing).length
    const submerged=rows.filter(r=>r.aboveWater<=0).length
    const measures=[min(r=>-r.minGap), min(r=>r.maxGap), min(r=>r.exposure),
      delta('minGap'),delta('maxGap')].map(v=>v.toFixed(6))
    console.log([scene,step,triangles,placements.length,rows.length,crossings,
      min(r=>r.support),submerged,...measures].join('\t'))
    assert.equal(crossings,rows.length,'Lost ground contact')
    assert(min(r=>r.support)>=6 && min(r=>-r.minGap)>=.01,'Insufficient support')
    assert(min(r=>r.exposure)>=(scene==='valley' ? .2 : .1),'Insufficient clearance')
    assert(rows.every((r,i)=>(r.aboveWater>0)===(original[i].aboveWater>0)),
      'Stone crossed the nominal water level')
  }
}

const variants=levels(readFileSync(process.argv[2]??'.tools/b01/stone.bin'))
const valley=collectValley().stone
assert.equal(valley.length,65)
const obstacles=[]
river({sun(){},camera(){},model(name,item){
  if(name==='assets/nature/stone.glb' && obstacles.length<rocks.length) obstacles.push(item)
}})
assert.deepEqual(obstacles,rocks.map(([x,z,size,yaw])=>({position:[x,stoneY(z,size),z],size,yaw})))
assert.equal(obstacles.length,20)
console.log('scene\tlevel\ttriangles_per_cluster\tclusters\tstones\tcrossings\tmin_support_of_12\tsubmerged\tmin_embed_m\tmin_clearance_m\tmin_exposure\tmax_embed_delta_m\tmax_clearance_delta_m')
audit('valley',variants,valley,gridSurface('valley',xs,zs))
audit('river',variants,obstacles,gridSurface('riverbed',gridX,gridZ),level)
