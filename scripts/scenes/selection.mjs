// UI11 · Work in three new projects. Never open a developer's source tree for writing.
import assert from 'node:assert/strict'
import {copyFileSync,readFileSync} from 'node:fs'
import {join} from 'node:path'
import {createStudio} from './create.mjs'
import {digest,fixture,load,run} from './verify.mjs'
import {createRegent} from '../vehicles/regent.mjs'

function verify(proof) {
  for (const file of ['chairs.png','barriers.png']) {
    const bytes=readFileSync(join(proof,file))
    assert.equal(bytes.subarray(0,8).toString('hex'),'89504e470d0a1a0a')
    assert.deepEqual([bytes.readUInt32BE(16),bytes.readUInt32BE(20)],[2560,1708])
  }
  assert.notEqual(digest(join(proof,'chairs.png')),digest(join(proof,'barriers.png')))
}

if (process.argv[2]==='--check') {
  verify('output/selection')
} else {
  const {work,proof,env}=fixture(process.argv[2],'ui11')
  const scene=name=>join(work,name,'scenes/main.luma.scene.json')
  createRegent(join(work,'regent'),'ts')
  createStudio(join(work,'ts'),'ts')
  createStudio(join(work,'rust'),'rust')
  const sources=['ts/src/main.ts','rust/src/lib.rs','regent/src/main.ts'].map(f=>join(work,f))
  const originals=sources.map(digest)
  copyFileSync(scene('regent'),join(work,'regent.json'))
  copyFileSync(scene('ts'),join(work,'room.json'))
  const expected=load(scene('ts'))
  expected.nodes.find(n=>n.id==='seating').transform={position:[.12,0,0],rotation:[0,0,0],scale:[1,1,1]}
  const result=run(process.cwd(),'cargo',['test','--release','--locked','--features','editor','--bin','luma-engine',
    'project_selection_with_metal','--','--ignored','--test-threads=1','--nocapture'],
    {...env,LUMA_SELECTION_TEST:work,LUMA_EDITOR_SAMPLES:join(work,'samples')})
  console.log(result.stdout)
  assert.match(result.stdout,/1 passed/)
  assert.deepEqual(sources.map(digest),originals)
  assert.equal(digest(scene('regent')),digest(join(work,'regent.json')))
  assert.equal(digest(scene('ts')),digest(scene('rust')))
  assert.deepEqual(load(scene('ts')),expected)
  verify(proof)
  console.log('UI11 · TS + Rust · Metal',digest(scene('ts')),proof)
}
