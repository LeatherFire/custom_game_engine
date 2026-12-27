// Full-quality game script → both real players → comparable evidence.
// All generated files go to a fresh folder before visual review.
import assert from 'node:assert/strict'
import {execFileSync} from 'node:child_process'
import {mkdirSync,mkdtempSync,writeFileSync,readFileSync} from 'node:fs'
import {dirname,join,resolve} from 'node:path'
import {platformBuild} from '../check-platform.mjs'
import {browser} from '../interiors/browser.mjs'
import {ensureValidator,count} from '../interiors/inspect.mjs'
import {validate} from '../models/validation.mjs'
import {replayWeb} from './browser.mjs'
import {tsv} from './route.mjs'
import {replay} from './replay.mjs'
import {instances} from './static.mjs'
import {files,verify} from './inventory.mjs'
import {views} from './report.mjs'

const run=(cmd,...args)=>execFileSync(cmd,args,{stdio:'inherit'})
const quick=process.argv.includes('--built')
if(!quick)run(process.execPath,'scripts/night/make.mjs','--check')
const total=verify()
const build=platformBuild(quick)
const bin=name=>join(dirname(build.binary),name)
// Keep the production benchmarks separate from the offline sound feature.
run('cargo','build','--release','--locked','--example','model_check','--example','interior_check')
run('cargo','build','--release','--locked','--features','audio-check','--example','night_check')
mkdirSync('output/playwright',{recursive:true})
const dir=mkdtempSync(resolve('output/playwright/i02-'))
console.log('I02 ·',dir)
const out=join(dir,'review')
mkdirSync(out)
const filesByPath={}
ensureValidator()
for(const path of files().filter(p=>p.endsWith('.glb')).sort()){
  const {errors,warnings,messages}=await validate(path)
  const {status,issues,features}=JSON.parse(execFileSync(bin('model_check'),[path]))
  assert.equal(errors+warnings,0,path+' · '+JSON.stringify(messages.slice(0,3)))
  assert.equal(status,'ok',path+' · '+JSON.stringify(issues.slice(0,4)))
  assert.equal(features.normalPrimitives,features.primitives)
  filesByPath[path]={status,errors,warnings,notes:[...new Set(messages.map(m=>m.code))].sort()}
}
console.log('I02 ·',Object.keys(filesByPath).length,'models')
writeFileSync(join(out,'route.tsv'),'scene\tslot\tcount\n'+
  views.map(v=>[v.label,v.slot,count].join('\t')+'\n').join(''))
run(bin('interior_check'),out)
const web=await browser(out,views)
const metal=join(dir,'metal'),chrome=join(dir,'web')
mkdirSync(metal)
mkdirSync(chrome)
writeFileSync(join(metal,'inputs.tsv'),tsv())
run(bin('night_check'),metal,'input','26','1','1920')
const hits=p=>readFileSync(join(p,'hits.tsv'),'utf8')
replay(hits(metal))
await replayWeb(chrome)
assert.equal(hits(metal),hits(chrome))
writeFileSync(join(out,'hits.tsv'),hits(metal))
const gpu=Object.fromEntries(readFileSync(join(metal,'models.jsonl'),'utf8').trimEnd().split('\n')
  .map(line=>JSON.parse(line)).sort((a,b)=>a.path.localeCompare(b.path)).map(({path,status,gpu})=>{
    assert.equal(status,'ok',path)
    return [path,gpu]
  }))
assert.deepEqual(Object.keys(gpu).sort(),[...new Set(instances().map(o=>o.path))].sort())
const first=readFileSync(join(metal,'first.tsv'),'utf8').trimEnd().split('\n')
const [initMs,renderMs]=first[1].split('\t').map(Number)
writeFileSync(join(out,'inventory.json'),JSON.stringify({total,filesByPath,web,initMs,renderMs,gpu},null,2)+'\n')
build.verify(dir)
execFileSync('cargo',['test','--release','--locked','--features','editor','--bin','luma-engine',
  'night_catalogue','--','--ignored','--test-threads=1'],{
  stdio:'inherit',env:{...process.env,LUMA_INTERIOR_CAPTURE:out,LUMA_EDITOR_LAYOUT:join(dir,'layout'),
    LUMA_EDITOR_EDITS:join(dir,'edits'),LUMA_EDITOR_PROJECTS:join(dir,'recent')}
})
verify()
run(process.execPath,'scripts/night/report.mjs','--record',out)
