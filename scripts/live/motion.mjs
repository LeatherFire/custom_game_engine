// H14 · Recompute paired image differences from reviewed Metal captures.
// --check only needs Node and the Git LFS originals, even on a non-Metal host.
import assert from 'node:assert/strict'
import {createHash} from 'node:crypto'
import {readFileSync,writeFileSync} from 'node:fs'
import {join} from 'node:path'
import {pixels} from './quality.mjs'

const cases=['shape','forest','lake','grove','hud']
const phases=['previous','between','current']
const flag=process.argv[2]
assert(flag==='--check' || (flag==='--reviewed' && process.argv[3]),'--check | --reviewed DIR')
const dir=flag==='--check'?'output/metalfx':process.argv[3]
const path=join(dir,'motion.json')
const records=flag==='--check'?JSON.parse(readFileSync(path)):null
if(records)assert.deepEqual(records.map(x=>x.name),cases)

function mean(a,b,width,x=0,y=0,w=width,h=a.length/(width*4)) {
  let sum=0
  for(let row=y;row<y+h;row++){
    const start=4*(row*width+x)
    for(let i=start;i<start+4*w;i++)sum+=Math.abs(a[i]-b[i])
  }
  return +(sum/(4*w*h)).toFixed(6)
}

const results=cases.map((name,index)=>{
  const [width,height]=name==='shape'?[320,180]:[960,540]
  const files=phases.map(phase=>join(dir,(name==='shape'?'':name+'-')+phase+'.png'))
  const hashes=files.map(file=>{
    const bytes=readFileSync(file)
    assert.equal(bytes.subarray(0,8).toString('hex'),'89504e470d0a1a0a',file)
    assert.equal(bytes.readUInt32BE(16),width)
    assert.equal(bytes.readUInt32BE(20),height)
    return createHash('sha256').update(bytes).digest('hex')
  })
  assert.equal(new Set(hashes).size,3)
  const record={name,width,height,hashes}
  if(records) {
    const {delta,hud,...metadata}=records[index]
    assert.deepEqual(metadata,record)
    record.delta=delta
    if(name==='hud')record.hud=hud
  }else{
    const [prev,between,current]=files.map(f=>pixels(f,width,height))
    record.delta=[mean(prev,between,width),mean(between,current,width),mean(prev,current,width)]
    if(name==='hud'){
      const panel=(a,b)=>mean(a,b,width,32,30,208,52)
      record.hud=[panel(prev,between),panel(between,current)]
    }
  }
  assert.equal(record.delta.length,3)
  assert(record.delta.every(value=>Number.isFinite(value) && value>0.05 && value<36))
  if(name==='hud')assert(record.hud[0]>.1 && record.hud[1]===0)
  return record
})
if(!records)writeFileSync(path,JSON.stringify(results,null,2)+'\n')
console.log('H14 · 15 Metal görüntüsü, 5 ara kare, güncel UI02 sayacı')
