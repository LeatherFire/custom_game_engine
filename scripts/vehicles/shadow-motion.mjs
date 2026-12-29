// Green channel from drive_quality --plain. Identical car, projection,
// changing presentation intervals and featureless floor in both captures.
// Never interpret this offscreen diagnostic as a performance measurement.
import {readFileSync,writeFileSync} from 'node:fs'
import {gzipSync,gunzipSync} from 'node:zlib'
import {join} from 'node:path'
import assert from 'node:assert/strict'

const regions={
  paint:[556,503,591,516], lamp:[498,527,514,542],
  contact:[552,624,737,648],tail:[611,680,750,701],
  edge:[836,565,901,665],lit:[916,571,941,697],
}
const spans=[['travel',137,183],['brake',201,235],['stillOn',269,299],['stillOff',327,359]]
// Keep only the six regions under test, in row-major order for each frame.
const areas=Object.entries(regions).map(([name,[x,y,right,bottom]])=>
  ({name,x:x-424,y:y-474,w:right-x,h:bottom-y}))
const stride=areas.reduce((n,r)=>n+r.w*r.h,0)
const count=spans.reduce((n,[,a,b])=>n+b-a+1,0)
function strips(root){
  if(root.endsWith('.gz')){
    const bytes=gunzipSync(readFileSync(root),{maxOutputLength:stride*count})
    assert.equal(bytes.length,stride*count)
    return Array.from({length:count},(_,i)=>bytes.subarray(i*stride,(i+1)*stride))
  }
  const trace=JSON.parse(readFileSync(join(root,'trace.json')))
  return spans.flatMap(([,a,b])=>trace.slice(a,b+1).map(({frame},i)=>{
    assert.equal(frame,a+i)
    const strip=readFileSync(join(root,'green'+frame+'.bin'))
    assert.equal(strip.length,526*232)
    const sample=Buffer.alloc(stride)
    let offset=0
    for(const {x,y,w,h} of areas){
      for(let j=y;j<y+h;j++){
        const at=j*526+x
        offset+=strip.copy(sample,offset,at,at+w)
      }
    }
    assert.equal(offset,stride)
    return sample
  }))
}
export function measure(root) {
  const all=strips(root)
  assert.equal(all.length,count)
  const phases={}
  const average=a=>a.reduce((s,b)=>s+b,0)/a.length
  const round=n=>+n.toFixed(3)
  for (const [phase,a,b] of spans){
    const frames=all.splice(0,b-a+1)
    const out=phases[phase]={}
    let start=0
    for(const {name,w,h} of areas){
      const n=w*h
      const values=[],changes=[],luma=[]
      for(let i=0;i<frames.length;i++){
        let sum=0,diff=0
        for(let index=start;index<start+n;index++){
          sum+=frames[i][index]
          if(i)diff+=Math.abs(frames[i][index]-frames[i-1][index])
        }
        if(i){changes.push(diff/n);luma.push(Math.abs(sum/n-values.at(-1)))}
        values.push(sum/n)
      }
      start+=n
      out[name]={mean:round(average(values)),pixelDelta:round(average(changes)),
        maxPixelDelta:round(Math.max(...changes)),meanDelta:round(average(luma))}
    }
  }
  return phases
}
if(import.meta.main && process.argv[2]==='--store'){
  const [root,file]=process.argv.slice(3)
  assert(file.endsWith('.gz'))
  writeFileSync(file,gzipSync(Buffer.concat(strips(root))),{flag:'wx'})
  assert.deepEqual(measure(root),measure(file))
}else if(import.meta.main)for(const root of process.argv.slice(2)){
  const report=measure(root)
  for(const [key,regions] of Object.entries(report))
    console.log(root,key,Object.values(regions).map(r=>r.pixelDelta).join(' / '),'· mean',Object.values(regions).map(r=>r.mean).join(' / '))
}
