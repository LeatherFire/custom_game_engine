// The same drive, input, lighting and triangle budgets must survive the
// optimisation. Keep compact traces to make the draw-mask change auditable.
import assert from 'node:assert/strict'
import {createHash} from 'node:crypto'
import {readFileSync,writeFileSync} from 'node:fs'
import {join} from 'node:path'
import {gzipSync,gunzipSync} from 'node:zlib'
import {checkReflectionMasks} from '../live/stats.mjs'
const [dir,a,b]=process.argv.slice(2)
assert(dir && (a&&b || !a&&!b),'h16-replay.mjs EVIDENCE [BEFORE AFTER]')
const file=join(dir,'replay.gz'), report=join(dir,'replay.json')
const source=name=>readFileSync(join(name,'trace.json'),'utf8')
const traces=a?[source(a),source(b)]:JSON.parse(gunzipSync(readFileSync(file)))
const [left,right]=traces.map(t=>JSON.parse(t,(_,v)=>{
  assert(typeof v!=='string'||v==='natural'||v==='manual','Unexpected metadata in replay')
  return v
}))
assert.equal(left.length,360)
assert.equal(right.length,left.length)
const hash=i=>createHash('sha256').update(traces[i]).digest('hex')
const bits=v=>v.toString(2).replaceAll('0','').length
const draws=rows=>rows.reduce((s,r)=>s+bits(r.reflection[1]),0)
const result={before:hash(0),after:hash(1),frames:left.length,moves:0,changedDrawMasks:0,
  draws:[draws(left),draws(right)],kept:0}
for(const [i,old] of left.entries()){
  const next=right[i],ref=[...old.reflection]
  const [,drawn,cold,moved,posed,prior,changed,fallback]=next.reflection
  const kept=ref[1]&~drawn
  checkReflectionMasks({drawn,cold,moved,posed,prior,changed,fallback,kept_empty:kept})
  if(moved)result.moves++
  if(ref[1]!==drawn){
    assert.equal(ref[1],63)
    result.changedDrawMasks++
    result.kept+=bits(kept)
    ref[1]=drawn
  }
  assert.deepEqual({...old,reflection:ref},next)
}
assert.equal(result.draws[0]-result.draws[1],result.kept)
if(a){
  writeFileSync(file,gzipSync(JSON.stringify(traces)),{flag:'wx'})
  writeFileSync(report,JSON.stringify(result,null,2)+'\n',{flag:'wx'})
}else assert.deepEqual(result,JSON.parse(readFileSync(report)))
console.log('H16 ·',result.frames,'frames,',result.kept,'empty faces reused')
