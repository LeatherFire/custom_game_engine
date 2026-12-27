// Full resolution 1920 × 1080 pairs and completed frame timings.
import assert from 'node:assert/strict'
import {execFileSync} from 'node:child_process'
import {join} from 'node:path'

const n=1920*1080
const round=value=>+value.toFixed(4)
export function timing(tsv,trials,count){
  const lines=tsv.trim().split('\n')
  assert.equal(lines.shift(),'scene\tframe\tms')
  assert.equal(lines.length,trials.length*count)
  return Object.fromEntries(trials.map(name=>{
    const values=Array.from({length:count},(_,i)=>{
      const [id,frame,ms]=lines.shift().split('\t')
      assert.equal(id,name)
      assert.equal(Number(frame),i+33)
      assert(+ms>0&&Number.isFinite(+ms))
      return +ms
    }).sort((a,b)=>a-b)
    const percentile=q=>values[Math.ceil(q*count)-1]
    return [name,{median:round((values[count/2-1]+values[count/2])/2),p95:percentile(.95),max:values.at(-1)}]
  }))
}
export function pixelsAt(dir,id){
  const v=execFileSync('ffmpeg',['-nostdin','-v','error','-i',join(dir,id+'.png'),
    '-pix_fmt','rgb24','-f','rawvideo','pipe:1'],{maxBuffer:3*n+8192})
  assert.equal(v.length,3*n)
  return v
}
export function difference(a,b){
  let sum=0,over=0,left=0,right=0
  for(let i=0;i<a.length;i+=3) {
    const r=Math.abs(a[i]-b[i]),g=Math.abs(a[i+1]-b[i+1]),bl=Math.abs(a[i+2]-b[i+2])
    sum+=r+g+bl
    if(Math.max(r,g,bl)>32)over++
    left+=a[i]+a[i+1]+a[i+2]
    right+=b[i]+b[i+1]+b[i+2]
  }
  return {mae:round(sum/(3*n)),over32Percent:round(over*100/n),left:round(left/(3*n)),right:round(right/(3*n))}
}
