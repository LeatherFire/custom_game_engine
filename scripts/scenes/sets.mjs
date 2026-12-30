// UI14 · Gerçek paneldeki kayıt deneyi için geçici TS ve Rust projeleri.
import assert from 'node:assert/strict'
import {mkdtempSync,readFileSync,readdirSync} from 'node:fs'
import {join} from 'node:path'
import {createStudio} from './create.mjs'
import {digest,fixture,load,run} from './verify.mjs'
import {createRegent} from '../vehicles/regent.mjs'

function verify(proof) {
  const captures=['saved','recall','members','restored']
  const hashes=captures.map(name=>{
    const file=join(proof,name+'.png')
    const bytes=readFileSync(file)
    assert.equal(bytes.subarray(0,8).toString('hex'),'89504e470d0a1a0a')
    assert.deepEqual([bytes.readUInt32BE(16),bytes.readUInt32BE(20)],[2560,1708])
    return digest(file)
  })
  assert.equal(new Set(hashes).size,captures.length)
}

if(process.argv[2]==='--check') {
  verify('output/sets')
} else {
  const {work,proof,env}=fixture(process.argv[2],'ui14')
  createRegent(join(work,'regent'),'ts')
  createStudio(join(work,'room'),'rust')
  const sources=['regent/src/main.ts','room/src/lib.rs','regent/scenes/impact.luma.scene.json',
    ...['room','regent'].flatMap(name=>[name+'/Game.json',name+'/scenes/main.luma.scene.json'])].map(f=>join(work,f))
  const originals=sources.map(digest)
  const layout=mkdtempSync(join(work,'layout-'))
  const result=run(process.cwd(),'cargo',['test','--release','--locked','--features','editor','--bin','luma-engine',
    'project_sets_with_metal','--','--ignored','--test-threads=1','--nocapture'],
    {...env,LUMA_SETS_TEST:work,LUMA_EDITOR_LAYOUT:layout,LUMA_EDITOR_SAMPLES:join(work,'samples')})
  console.log(result.stdout)
  assert.match(result.stdout,/1 passed/)
  assert.deepEqual(sources.map(digest),originals)
  // Oda listesi silindi. Regent'in yeni adı ve üye sırası tek başına kalmalı.
  const dir=join(layout,'selections-v1')
  const files=readdirSync(dir).filter(f=>f.endsWith('.json'))
  assert.equal(files.length,1)
  assert.deepEqual(load(join(dir,files[0])),{schema:1,sets:[{name:'Güneş ve araç',members:['regent','sun']}]})
  verify(proof)
  console.log('UI14 · TS + Rust · Metal',proof)
}
