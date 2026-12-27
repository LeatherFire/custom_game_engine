// L09 · Compare the two untouched daylight views with the I01 archive.
// Pass a new test:interiors review directory to compare a subsequent build.
import assert from 'node:assert/strict'
import {execFileSync} from 'node:child_process'
import {readFileSync} from 'node:fs'
import {join} from 'node:path'
import {hash} from './inspect.mjs'
const reference='output/interiors'
const current=process.argv[2]
const read=dir=>JSON.parse(readFileSync(join(dir,'results.json')))
const base=read(reference)
const latest=current?read(current):null
const recorded=current?null:JSON.parse(readFileSync('output/local-shadows/daylight.json'))
function frame(dir,file){
  const data=execFileSync('ffmpeg',['-nostdin','-v','error','-i',join(dir,file),
    '-pix_fmt','rgb24','-f','rawvideo','pipe:1'],{maxBuffer:7*1024*1024})
  assert.equal(data.length,1920*1080*3)
  return data
}
const rows=[]
for(const backend of ['metal','web'])for(const view of ['loft','loft-detail']){
  const image=backend+'-'+view+'.png'
  const before={sha256:base.sha256[image],...base.timings[backend][view]}
  let row
  if(current) {
    assert.equal(hash(join(reference,image)),before.sha256)
    assert.equal(hash(join(current,image)),latest.sha256[image])
    const a=frame(reference,image),b=frame(current,image)
    let total=0,peak=0
    for(let i=0;i<a.length;i++){
      const d=Math.abs(a[i]-b[i])
      total+=d
      peak=Math.max(peak,d)
    }
    const after={sha256:latest.sha256[image],...latest.timings[backend][view]}
    row={image,before,after,mae:total/a.length,peak}
  } else {
    row=recorded[rows.length]
    assert.equal(row.image,image)
    assert.deepEqual(row.before,before)
    assert.match(row.after.sha256,/^[a-f0-9]{64}$/)
    assert(row.after.median>0 && row.after.p95>=row.after.median && row.after.max>=row.after.p95)
  }
  assert(row.mae>=0 && row.mae<.02 && row.peak<=4,image)
  rows.push(row)
}
if(current)console.log(JSON.stringify(rows,null,2))
else {
  assert.equal(rows.length,recorded.length)
  console.log('L09 · I01 day · 4 archived comparisons, peak ≤ '+Math.max(...rows.map(r=>r.peak)))
}
