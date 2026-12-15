// Offline A02 contact test. Check the geometry shipped to both renderers,
// independently of the placement samples and the smooth terrain function.
import assert from 'node:assert/strict'
import {execFileSync} from 'node:child_process'
import river, {gridX, gridZ, level, rocks, stoneY} from '../game/river.ts'
import {gridSurface,inspectModel} from './ground-check.mjs'

if(import.meta.main) {
  execFileSync(process.execPath,['scripts/river-land.mjs','--check'],{stdio:'inherit'})
  const ground=gridSurface('riverbed',gridX,gridZ)
  const stoneContacts=inspectModel('stone',ground,level)
  const placements=[]
  river({camera(){},sun(){},model(path,transform){
    if(path==='assets/nature/stone.glb') placements.push(transform)
  }})
  const results=[]
  console.log('cluster\tstone\tvertices\tmin_gap_m\tmax_gap_m\texposure\tabove_water_m\tcrossing')
  rocks.forEach(([x,z,size,yaw],i)=>{
    // The first placements are the flow obstacles. Later stones decorate the banks.
    assert.deepEqual(placements[i],{position:[x,stoneY(z,size),z],size,yaw})
    const parts=stoneContacts(placements[i])
    assert.equal(parts.length,4)
    for(const [j,r] of parts.entries()) {
      const metrics=[r.minGap,r.maxGap,r.exposure,r.aboveWater].map(n=>n.toFixed(6))
      console.log([i+1,j+1,r.vertices,...metrics,r.crossing].join('\t'))
      results.push(r)
    }
    assert(parts.some(r=>r.aboveWater>0),'Submerged cluster '+(i+1))
  })
  const floating=results.filter(r=>r.minGap>=0).length
  const buried=results.filter(r=>r.maxGap<=0).length
  const shallow=results.filter(r=>r.minGap>-.01 || r.exposure<.1).length
  console.log('clusters',rocks.length,'stones',results.length,'vertices',results.reduce((n,r)=>n+r.vertices,0),
    'floating',floating,'buried',buried,'insufficient_contact_or_exposure',shallow,
    'submerged',results.filter(r=>r.aboveWater<=0).length)
  assert.equal(rocks.length,20)
  assert(results.every(r=>r.crossing) && shallow===0)
}
