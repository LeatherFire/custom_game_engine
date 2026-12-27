// Compare the same 768 x 512 wall. Historical captures are immutable,
// the current captures come from the actual game / diagnostic tests.
import assert from 'node:assert/strict'
import {execFileSync} from 'node:child_process'
import {readFileSync,writeFileSync} from 'node:fs'
import {join} from 'node:path'
import {sha} from './compile.mjs'
import {json} from '../projects/project.mjs'

const base='output/local-shadows'
const filters=['four','nine','slope']
const root=join(base,'filter')
const record=process.argv.includes('--record')
const data=join(root,'edges.json')
const saved=record?null:JSON.parse(readFileSync(data))
const rnd=v=>+v.toFixed(4)
function roughness(values) {
  const second=values.slice(1,-1).map((v,i)=>values[i]-2*v+values[i+2])
  return rnd(Math.sqrt(second.reduce((s,v)=>s+v*v,0)/second.length))
}
function measure(path,scene){
  const bytes=execFileSync('ffmpeg',['-nostdin','-v','error','-i',path,'-pix_fmt','gray','-f','rawvideo','pipe:1'])
  assert.equal(bytes.length,768*512)
  const position=[],span=[]
  // The 10%, 50%, 90% crossings along the upper edge. Interpolate
  // between rows, relative to an unobstructed patch of the same column.
  for(let x=330;x<=415;x++){
    const value=y=>bytes[y*768+x]
    const at=ratio=>{
      let y=126
      const target=value(y)*ratio
      while(y<255&&value(y)>target)y++
      assert(y>126&&y<255)
      return y-1+(value(y-1)-target)/(value(y-1)-value(y))
    }
    position.push(at(.5))
    span.push(at(.1)-at(.9))
  }
  const result={edgeRms:rnd(roughness(position)),width:rnd(span.reduce((a,b)=>a+b)/span.length)}
  if(scene==='seam'){
    // Lit, sloping face of the occluder. Vertical averaging isolates
    // changes between neighbouring columns from ordinary spatial dither.
    const means=[]
    for(let x=470;x<628;x++){
      let sum=0
      for(let y=180;y<336;y++)sum+=bytes[y*768+x]
      means.push(sum/156)
    }
    result.stripeRms=roughness(means)
  }
  return result
}
const rows=[]
for(const platform of ['metal','web'])for(const scene of ['nz','seam','spot']){
  const edge=filters.map(filter=>{
    const file=platform+'-'+scene+'.png'
    const path=filter==='slope'?join(base,'cases',file):join(root,filter+'-'+file)
    const digest=sha(readFileSync(path))
    const metrics=record||process.argv.includes('--pixels')?measure(path,scene):saved[rows.length]?.metrics
    const row={platform,scene,filter,sha256:digest,metrics}
    if(!record)assert.deepEqual(row,saved[rows.length])
    rows.push(row)
    return metrics
  })
  const [four,nine,slope]=edge
  for(const m of edge)assert(m.width>0&&Number.isFinite(m.edgeRms))
  assert(slope.edgeRms<four.edgeRms&&slope.width<2*four.width)
  if(scene==='seam'){
    assert(slope.stripeRms<.2&&slope.stripeRms<nine.stripeRms/4)
  }
}
if(record)writeFileSync(data,json(rows))
else assert.equal(saved.length,rows.length)
console.log('L09 · 3 filter passes, 2 platforms, 18 edges, 86 columns per edge')
