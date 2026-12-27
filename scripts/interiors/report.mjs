import assert from 'node:assert/strict'
import {execFileSync} from 'node:child_process'
import {readFileSync,writeFileSync} from 'node:fs'
import {join} from 'node:path'
import {count,hash,names} from './inspect.mjs'

const record=process.argv[2]==='--record'
const shadows=process.argv.includes('--shadows')
const dir=process.argv.slice(2).find(x=>!x.startsWith('--'))??(shadows?'output/local-shadows/rooms':'output/interiors')
const read=name=>readFileSync(join(dir,name),'utf8')
const data=JSON.parse(read('inventory.json'))
const platforms=['metal','web']
const variants=['plain','on','on2','plain2']
const trials=shadows?names.slice(2).flatMap(n=>variants.map(v=>n+'-'+v)):names
const pairNames=shadows?trials:[...names,'listening-off','listening-detail-off']
const panels=shadows?['shadow-point-tr','shadow-spot-en']:['loft-tr','loft-en','listening-tr','listening-en']
const pngs=[...panels,...platforms.flatMap(backend=>pairNames.map(name=>backend+'-'+name))]
assert.equal(Object.keys(data.objects).length,29)
assert.equal(Object.keys(data.assets).length,63)
for(const [path,digest] of Object.entries(data.assets)) {
  assert(/^assets\/(interiors\/(maps\/)?[\w-]+\.(png|glb)|nature\/pine\.glb)$/.test(path))
  assert.equal(hash(path),digest,path)
}
for(const row of Object.values(data.objects)){
  assert.equal(row.errors+row.warnings,0)
  assert.equal(row.status,'ok')
}
assert.deepEqual(data.views.map(v=>v.name),names)
// Keep the I01 archive immutable. The L09 room splits the standing lamp
// into its two emitters. Only the latter format has per-light face data.
const original=data.views.every(v=>v.shadows===undefined)
if(shadows){
  assert(!original)
  const path=data.views.slice(2).flatMap(v=>variants.map(run=>
    [v.name+'-'+run,v.slot,count,...(run.startsWith('plain')?v.shadows.map(s=>'plain@'+s.offset):[])].join('\t')))
  assert.deepEqual(read('route.tsv').trim().split('\n').slice(1),path)
}
const pointCount=original?5:6
assert.deepEqual(data.views.map(v=>[v.objectsPlaced,v.points,v.spots]),[[40,0,0],[40,0,0],[24,pointCount,12],[24,pointCount,12]])
if(!original)for(const v of data.views){
  assert.deepEqual(v.shadows.map(s=>s.faces),v.points?[1,1,6,1,6,1]:[])
  assert(v.shadows.every(s=>v.lights.includes(s.id)))
}
assert.equal(data.views.flatMap(v=>v.checks).length,32)
for(const v of data.views){
  for(const [, ,mm] of v.checks)assert(Math.abs(mm)<.01)
  assert.equal(v.lights.length,v.points+v.spots)
}
assert.match(data.web.chrome,/^Chrome\//)
const width=1920,height=1080
const n=width*height
const round=value=>+value.toFixed(4)
function stats(backend,prefix=''){
  const lines=read(prefix+backend+'.tsv').trim().split('\n')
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
function rgb(id){
  const v=execFileSync('ffmpeg',['-nostdin','-v','error','-i',join(dir,id+'.png'),
    '-pix_fmt','rgb24','-f','rawvideo','pipe:1'],{maxBuffer:3*n+8192})
  assert.equal(v.length,3*n)
  return v
}
function difference(a,b){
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
function pixels(){
  const pairs={},light={}
  for(const name of pairNames)pairs[name]=difference(rgb('metal-'+name),rgb('web-'+name))
  for(const p of platforms)for(const name of names.slice(2)){
    const key=p+'-'+name
    if(shadows){
      for(const suffix of ['','2']){
        light[key+suffix]=difference(rgb(key+'-plain'+suffix),rgb(key+'-on'+suffix))
      }
    } else light[key]=difference(rgb(key),rgb(key+'-off'))
  }
  return {pairs,light}
}
for(const id of pngs){
  const b=readFileSync(join(dir,id+'.png'))
  assert.equal(b.toString('hex',0,8),'89504e470d0a1a0a')
  assert.deepEqual([b.readUInt32BE(16),b.readUInt32BE(20)],panels.includes(id)?[2560,1708]:[width,height])
}
const files=['inventory.json','route.tsv','metal.tsv','web.tsv',...pngs.map(n=>n+'.png')]
const saved=record?null:JSON.parse(read('results.json'))
const result={
  timings:Object.fromEntries(platforms.map(p=>[p,stats(p)])),
  ...(record||process.argv.includes('--pixels')?pixels():{pairs:saved.pairs,light:saved.light}),
  sha256:Object.fromEntries(files.map(p=>[p,hash(join(dir,p))])),
}
if(!record)assert.deepEqual(result,saved)
assert.deepEqual(Object.keys(result.pairs),pairNames)
assert.equal(Object.keys(result.light).length,shadows?8:4)
for(const [name,test] of Object.entries(result.pairs)) {
  assert(test.mae<4&&test.over32Percent<5,name+' '+JSON.stringify(test))
  if(!name.endsWith('-off'))assert(test.left>15&&test.right>15)
}
for(const test of Object.values(result.light)){
  if(shadows)assert(test.left>test.right+.02&&test.mae>.1,JSON.stringify(test))
  else assert(test.left>test.right+10&&test.mae>10)
}
if(shadows&&dir==='output/local-shadows/rooms'&&!record){
  // Keep the second run's timings and measurements without duplicating
  // all 18 images. Both runs used the same objects and camera route.
  const again=JSON.parse(read('repeat/results.json'))
  for(const key of ['inventory.json','route.tsv'])assert.equal(again.sha256[key],result.sha256[key])
  for(const p of platforms){
    assert.deepEqual(again.timings[p],stats(p,'repeat/'))
    assert.equal(again.sha256[p+'.tsv'],hash(join(dir,'repeat',p+'.tsv')))
  }
  for(const key of pairNames)assert(Math.abs(again.pairs[key].mae-result.pairs[key].mae)<.01)
}
if(record){
  writeFileSync(join(dir,'results.json'),JSON.stringify(result,null,2)+'\n')
  console.log(result.timings,result.pairs,result.light)
}
console.log((shadows?'L09':'I01')+' · '+pngs.length+' PNG · '+platforms.length*count*trials.length+' GPU completion samples · 32 contacts · 29 GLBs')
