// UI12 · No developer files, profiles or sample projects.
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {join} from 'node:path'
import {createStudio} from './create.mjs'
import {digest,fixture,run} from './verify.mjs'
import {createRegent} from '../vehicles/regent.mjs'

function verify(proof) {
  const seen=new Set()
  for(const file of ['frame.png','through.png','isolate.png','group.png']) {
    const bytes=readFileSync(join(proof,file))
    assert.equal(bytes.subarray(0,8).toString('hex'),'89504e470d0a1a0a')
    assert.deepEqual([bytes.readUInt32BE(16),bytes.readUInt32BE(20)],[2560,1708])
    seen.add(digest(join(proof,file)))
  }
  assert.equal(seen.size,4)
}

if(process.argv[2]==='--check') {
  verify('output/area')
} else {
  const {work,proof,env}=fixture(process.argv[2],'ui12')
  createRegent(join(work,'regent'),'ts')
  createStudio(join(work,'room'),'rust')
  const sources=['regent/src/main.ts','room/src/lib.rs',...['room','regent'].flatMap(name=>
    [name+'/Game.json',name+'/scenes/main.luma.scene.json'])].map(f=>join(work,f))
  const originals=sources.map(digest)
  const result=run(process.cwd(),'cargo',['test','--release','--locked','--features','editor','--bin','luma-engine',
    'project_area_with_metal','--','--ignored','--test-threads=1','--nocapture'],
    {...env,LUMA_AREA_TEST:work,LUMA_EDITOR_SAMPLES:join(work,'samples')})
  console.log(result.stdout)
  assert.match(result.stdout,/1 passed/)
  assert.deepEqual(sources.map(digest),originals)
  verify(proof)
  console.log('UI12 · TS + Rust · Metal',proof)
}
