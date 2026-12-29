// Capture the editable crash documents. Never change the source or main
// document of a playable project. Each browser test gets a private web copy.
import assert from 'node:assert/strict'
import {execFileSync} from 'node:child_process'
import {mkdirSync,readFileSync,statSync} from 'node:fs'
import {join,resolve} from 'node:path'
import {engine} from '../projects/project.mjs'
import {createCircuit} from './create.mjs'
import {createRegent} from './regent.mjs'
import {impactWeb} from './impact-web.mjs'

const [dir,circuit,regent]=process.argv.slice(2)
if (!dir||!!circuit!==!!regent) throw Error('npm run test:impact -- NEW_DIRECTORY [R03_TEST_DIRECTORY R07_TEST_DIRECTORY]')
const work=resolve(dir)
mkdirSync(work)
const run=(cwd,bin,...args)=>execFileSync(bin,args,{cwd,stdio:'inherit'})
run(engine,'cargo','build','--release','--locked','--features','editor,diagnostics,audio-check','--example','impact_check')
for(const [id,create,source,cars] of [
  ['regent',createRegent,regent,['regent']],
  ['circuit',createCircuit,circuit,['coupe','kora']],
]){
  for(const lang of ['ts','rust']){
    const root=source?resolve(source,lang):create(join(work,id+'-'+lang),lang)
    if(!source)run(root,process.execPath,'luma.mjs','package','--platform','web')
    assert(statSync(join(root,'dist/web/index.html')).isFile())
    const file='scenes/impact.luma.scene.json'
    assert.deepEqual(readFileSync(join(root,file)),readFileSync(join(root,'dist/web',file)))
    if(lang==='ts'){
      execFileSync('cargo',['test','--locked','--release','--features','editor,diagnostics,audio-check',
        '--bin','luma-engine','impact_preview_with_metal','--','--ignored','--nocapture','--test-threads=1'],
        {cwd:engine,stdio:'inherit',env:{...process.env,LUMA_VEHICLE_TEST_PROJECT:root,
          LUMA_VEHICLE_CAPTURE:join(work,'editor')}})
    }
    if(lang==='ts')for(const car of cars){
      const check=join(engine,'target/release/examples/impact_check')
      run(root,check,join(work,'metal-'+car),car,'--movie')
      run(root,check,join(work,'partial-'+car),car,'--partial')
    }
    await impactWeb(root,join(work,lang+'-web-'+id))
  }
}
