import assert from 'node:assert/strict'
import {readFileSync,writeFileSync} from 'node:fs'
import {join} from 'node:path'
import {count,hash} from '../interiors/inspect.mjs'
import {pixelsAt,difference,timing} from '../interiors/frames.mjs'
import {files,verify} from './inventory.mjs'
import {instances} from './static.mjs'
import {route} from './route.mjs'
import {replay} from './replay.mjs'

export const views=['night','night-desk','night-window','night-plan'].map((name,i)=>
  ({name,label:String(i+1),slot:i+26,lights:[]}))
const labels=views.map(v=>v.label)
const platforms=['metal','web']
const read=path=>readFileSync(path,'utf8')

function measurements(dir){
  const pair=(a,b)=>difference(pixelsAt(dir,a),pixelsAt(dir,b))
  const pairs=Object.fromEntries(labels.map(key=>[key,pair('metal-'+key,'web-'+key)]))
  const interaction=Object.fromEntries(route.map(({name})=>[name,pair('../metal/'+name,'../web/'+name)]))
  const changes={}
  for(const id of platforms){
    for(const [a,b] of [['hold','online'],['night','lit'],['turn','radio'],['open','pad']]){
      changes[id+'-'+a]=pair('../'+id+'/'+a,'../'+id+'/'+b)
    }
  }
  return {pairs,interaction,changes}
}

function check(dir,record,compare){
  const total=verify()
  const input=path=>read(join(dir,path))
  const info=JSON.parse(input('inventory.json'))
  assert.equal(info.total,total)
  assert.deepEqual(Object.keys(info.filesByPath).sort(),files().filter(f=>f.endsWith('.glb')).sort())
  for(const [path,entry] of Object.entries(info.filesByPath)) {
    assert.equal(entry.errors+entry.warnings,0,path)
    assert.equal(entry.status,'ok',path)
  }
  assert.match(info.web.chrome,/^Chrome\//)
  assert(info.renderMs>0&&info.initMs>0)
  const paths=[...new Set(instances().map(o=>o.path))].sort()
  assert.deepEqual(Object.keys(info.gpu).sort(),paths)
  const sum=key=>Object.values(info.gpu).reduce((a,m)=>a+(m[key]??0),0)
  const gpu=Object.fromEntries(['triangles','geometryBytes','textureBytes','sharedTextureBytes','lightmapUvBytes'].map(k=>[k,sum(k)]))
  for(const n of Object.values(gpu))assert(Number.isInteger(n)&&n>0)
  assert(gpu.textureBytes>gpu.sharedTextureBytes)
  const steps=replay(input('hits.tsv'))
  assert.equal(input('route.tsv'),'scene\tslot\tcount\n'+views.map(v=>[v.label,v.slot,count].join('\t')+'\n').join(''))
  const timings=Object.fromEntries(platforms.map(k=>[k,timing(input(k+'.tsv'),labels,count)]))
  const names=['inventory.json','hits.tsv','route.tsv','metal.tsv','web.tsv']
  for(const id of platforms)for(const label of labels){
    const name=id+'-'+label+'.png'
    const b=readFileSync(join(dir,name))
    assert.equal(b.toString('hex',0,8),'89504e470d0a1a0a')
    assert.deepEqual([b.readUInt32BE(16),b.readUInt32BE(20)],[1920,1080])
    names.push(name)
  }
  for(const lang of ['tr','en']){
    const name='night-'+lang+'.png'
    const b=readFileSync(join(dir,name))
    assert.deepEqual([b.readUInt32BE(16),b.readUInt32BE(20)],[2560,1708])
    names.push(name)
  }
  const sha256=Object.fromEntries(names.map(name=>[name,hash(join(dir,name))]))
  sha256.receipt=hash('scripts/night/receipt.json')
  const saved=record?null:JSON.parse(input('results.json'))
  const {pairs,interaction,changes}=record||compare?measurements(dir):saved
  assert.deepEqual(Object.keys(pairs),labels)
  assert.deepEqual(Object.keys(interaction),route.map(r=>r.name))
  for(const [name,pair] of Object.entries({...pairs,...interaction})) {
    assert(pair.mae<4&&pair.over32Percent<5&&pair.left>8&&pair.right>8,name+' '+JSON.stringify(pair))
  }
  for(const key of platforms){
    for(const name of ['hold','night','turn','open'])assert(changes[key+'-'+name].mae>.02,key+' · '+name)
    const light=changes[key+'-night']
    assert(light.right-light.left>1,JSON.stringify(light))
  }
  const result={gpu,steps,timings,pairs,interaction,changes,sha256}
  if(record){
    writeFileSync(join(dir,'results.json'),JSON.stringify(result,null,2)+'\n')
    console.log(gpu,timings,pairs,changes)
  }else assert.deepEqual(result,saved)
  console.log('I02 · '+total+' files, '+labels.length+' pairs, '+steps.length+' actions, '+labels.length*count*2+' completed frames')
}
if(import.meta.main){
  const args=process.argv.slice(2)
  check(args.find(a=>!a.startsWith('--'))??'output/night/check',args.includes('--record'),args.includes('--pixels'))
}
