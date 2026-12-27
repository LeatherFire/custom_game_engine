import assert from 'node:assert/strict'
import {pixelsAt,difference,timing} from './frames.mjs'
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
const rgb=id=>pixelsAt(dir,id)
const stats=(backend,prefix='')=>timing(read(prefix+backend+'.tsv'),trials,count)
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
