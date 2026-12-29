// Reconcile offline evidence with current examples. No browser or GPU needed.
import assert from 'node:assert/strict'
import {readFileSync,readdirSync,writeFileSync} from 'node:fs'
import {join} from 'node:path'
import {sha} from '../diagnostics/compile.mjs'
import {json} from '../projects/project.mjs'
import {studio} from './create.mjs'

export function evidence(dir){
  const bytes=file=>readFileSync(join(dir,file))
  const read=file=>JSON.parse(bytes(file))
  function picture(name,expected){
    const b=bytes(name+'.png')
    assert(b.readUInt32BE(0)===0x89504e47 && b.length>50000,name)
    const size=[b.readUInt32BE(16),b.readUInt32BE(20)]
    if(expected)assert.deepEqual(size,expected,name)
    return sha(b)
  }
  function delivery(doc,assets,extra={}){
    const documents={main:doc,...extra}
    const ipc=read('mcp.json')
    const counts={}
    const ts=read('ts-package.json'),rust=read('rust-package.json')
    for(const [lang,data] of [['ts',ts],['rust',rust]]){
      assert.equal(data.lang,lang)
      assert.deepEqual(data.scenes,Object.keys(documents))
      if(data.scenes.length>1)assert.deepEqual(data.sceneHashes,Object.fromEntries(
        Object.entries(documents).map(([id,d])=>[id,sha(json(d))])))
      assert.equal(data.bytes,Buffer.byteLength(json(doc)))
      assert.equal(data.sceneSha256,sha(json(doc)))
      assert.equal(data.nodes,doc.nodes.length)
      assert.equal(data.assets,assets)
      assert(data.filesCompared>=assets+1 && data.filesCompared===ts.filesCompared)
      assert.equal(data.signature,'ad-hoc')
      assert.equal(data.smoke,24)
    }
    const cars=doc.nodes.filter(row=>row.vehicle)
    for(const name of ['metal','web']){
      const {nodes,vehicles,issues,frameSha256}=ipc[name]
      assert.equal(nodes,doc.nodes.length)
      assert.deepEqual(vehicles.map(v=>[v.id,v.contacts,v.wheels,v.gear]),
        cars.map(n=>[n.id,n.vehicle.wheels.length,n.vehicle.wheels.length,1]))
      assert.equal(frameSha256,picture('ai02-'+name))
      const check=ts.checks[name]
      assert(['ok','warning'].includes(check.status))
      assert.equal(issues===0,check.status==='ok')
      assert.equal(rust.checks[name].status,'ok')
      counts[name]=check
    }
    return counts
  }
  function fingerprint(){
    const names=readdirSync(dir).filter(f=>/\.(json|png|mp4|gz)$/.test(f)&&f!=='record.json').sort()
    const hashes={}
    for(const file of names){
      const b=bytes(file)
      if(file.endsWith('.json'))assert(!/\/Users\/|\/private\/|sessionKey|\.tools\//.test(b.toString()),file)
      hashes[file]=sha(b)
    }
    if(process.argv.includes('--reviewed')){
      writeFileSync(join(dir,'record.json'),json(hashes))
    }else assert.deepEqual(hashes,read('record.json'),dir+' · evidence changed')
  }
  return {read,picture,delivery,fingerprint}
}

if(import.meta.main){
  const {read,picture,delivery,fingerprint}=evidence('output/scenes')
  const record=read('editing.json'),doc=studio()
  const before=sha(json(doc))
  doc.nodes.find(n=>n.id==='chair-east').transform.position[0]+=.22
  for(const n of doc.nodes)if(n.light)n.light.shadow=false
  for(const [lang,ext] of [['ts','ts'],['rust','rs']]){
    assert.deepEqual(record[lang],{original:before,after:sha(json(doc)),reopened:true,lines:3,
      source:sha(readFileSync('scripts/scenes/game.'+ext))})
    assert.notEqual(picture(lang+'-web-start'),picture(lang+'-web-turn'))
  }
  const counts=delivery(doc,16)
  for(const data of Object.values(counts))assert.deepEqual(data.codes,['WIND_NAME_DEPENDENT'])
  assert.deepEqual(record.rejected,['SCENE_NAME','SCENE_NAME','RESOURCE_PATH','SCENE_DOCUMENT','SCENE_DOCUMENT','SCENE_ASSET'])
  const {hot}=record
  assert(hot.lastGoodOnError && hot.changed && hot.restored && hot.reloads===2 && hot.bundle!==hot.updated)
  picture('hot-web')
  fingerprint()
  console.log('UI07 · Ortak sahne, üç satır, 46 düğüm, 2 yeniden yükleme ve 4 oyun paketi.')
}
