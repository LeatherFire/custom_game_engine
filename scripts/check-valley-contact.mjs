// A02 · Audit the placed scene with the actual indexed GLBs. No GPU required.
// Optional argument: a previous game directory for a before/after comparison.
import assert from 'node:assert/strict'
import {buildSync} from 'esbuild'
import {join} from 'node:path'
import {xs,zs} from '../game/valley-field.ts'
import {footprints} from '../game/footprints.ts'
import {gridSurface,inspectModel} from './ground-check.mjs'

export function collectValley(dir='game') {
  const {outputFiles}=buildSync({entryPoints:[join(dir,'valley.ts')],bundle:true,
    format:'iife',platform:'neutral',globalName:'valley',write:false})
  const setup=new Function(outputFiles[0].text+';return valley.default')()
  const instances={}
  let shore=false
  setup({sun(){},camera(){},model(path,transform){
    // The additional shoreline pass starts with the single gravel mesh.
    if(path==='assets/nature/gravel.glb') shore=true
    if(!transform) return
    const name=path.split('/').at(-1).slice(0,-4)
    instances[name]??=[]
    instances[name].push({...transform,shore})
  }})
  if(dir==='game') assert(shore,'Missing shore pass')
  return instances
}

function report(variant,instances,ground) {
  for(const [name,items] of Object.entries(instances)) {
    const inspect=inspectModel(name,ground)
    const entries=items.flatMap(inspect)
    const count=predicate=>entries.filter(predicate).length
    const points=footprints[name]
    let exposed=0, openTips=0, maxGap=-Infinity, wet=0, tooSteep=0, drowned=0
    for(const {position,size,yaw,shore} of items) {
      const [x,y,z]=position.map(Math.fround)
      const c=Math.cos(Math.fround(yaw))*size, s=Math.sin(Math.fround(yaw))*size
      const height=ground(x,z)
      if(height<.9) wet++
      if(name!=='stone') {
        if(height<=0) drowned++
        const steep=(r,limit)=>{
          const dx=Math.max(Math.abs(height-ground(x-r,z)),Math.abs(height-ground(x+r,z)))
          const dz=Math.max(Math.abs(height-ground(x,z-r)),Math.abs(height-ground(x,z+r)))
          return Math.hypot(dx,dz)>limit*r+1e-5
        }
        if(shore) {
          if(steep(.31,.52) || (name==='shrub' && steep(.32*size,.58))) tooSteep++
          assert(height>=.085 && height<=1.75)
        } else if(name==='pine' ? steep(.64*size,1.12) : steep(.2*size,.5)) tooSteep++
      }
      for (const {points:base} of points??[]) {
        const gaps=base.map(([u,h,v])=>y+h*size-ground(x+u*c+v*s,z-u*s+v*c))
        const threshold=name==='stone' ? Math.ceil(base.length/2) : base.length
        if(gaps.filter(v=>v<0).length<threshold) exposed++
        openTips+=gaps.filter(v=>v>0).length
        maxGap=Math.max(maxGap,...gaps)
      }
    }
    const floating=count(p=>p.minGap>=0), buried=count(p=>p.maxGap<=0)
    const low=count(p=>p.exposure<.1)
    const missed=count(p=>!p.crossing)
    const vertices=entries.reduce((sum,p)=>sum+p.vertices,0)
    console.log([variant,name,items.length,wet,tooSteep,drowned,entries.length,vertices,floating,buried,
      low,missed,...(points?[exposed,openTips,maxGap.toFixed(6)]:['-','-','-']),
      Math.min(...entries.map(r=>r.exposure)).toFixed(6)].join('\t'))
    if(variant==='A02') {
      assert.equal(tooSteep,0,name+' steep slope')
      assert.equal(drowned,0,name+' under water')
      assert.equal(missed,0,name+' missed bed')
      assert.equal(low,0,name+' insufficient vertical clearance')
      assert.equal(exposed,0,name+' unsupported base')
    }
  }
}

if(import.meta.main) {
  const ground=gridSurface('valley',xs,zs)
  console.log('version\tmodel\tinstances\tbelow_0.9m\tsteep_plants\tunderwater_plants\tnodes\tvertices\tall_vertices_above\tall_vertices_below\texposure_lt_10pct\tno_crossing\tunsupported_nodes\topen_samples\thighest_sample_m\tmin_exposure')
  const after=collectValley()
  for(const name of [...Object.keys(footprints),'shrub']) assert(after[name]?.length)
  assert.deepEqual(collectValley(),after,'Unstable placements')
  if(process.argv[2]) {
    const before=collectValley(process.argv[2])
    report('A01',before,ground)
    // The new cover can add instances, but keep the original size distribution.
    for(const [name,items] of Object.entries(before)) {
      const remaining=after[name].map(p=>p.size)
      for(const {size} of items) {
        const id=remaining.indexOf(size)
        assert(id>=0,'Missing '+name+' size '+size)
        remaining.splice(id,1)
      }
    }
  }
  report('A02',after,ground)
}
