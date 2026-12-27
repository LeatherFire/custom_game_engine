import {execFileSync} from 'node:child_process'
import {dirname,join,resolve} from 'node:path'
import {mkdirSync,mkdtempSync,writeFileSync} from 'node:fs'
import {platformBuild} from '../check-platform.mjs'
import {browser} from './browser.mjs'
import {inspect,count} from './inspect.mjs'

const run=(cmd,...args)=>execFileSync(cmd,args,{stdio:'inherit'})
const skip=process.argv.includes('--built')
if(!skip)run(process.execPath,'scripts/interiors/make.mjs','--check')
const build=platformBuild(skip)
const example=id=>join(dirname(build.binary),id)
run('cargo','build','--release','--locked','--example','model_check','--example','interior_check')
const review=await inspect(example('model_check'))
mkdirSync('output/playwright',{recursive:true})
const dir=mkdtempSync(resolve('output/playwright/i01-'))
console.log('I01',dir)
const out=join(dir,'review')
mkdirSync(out)
const route=['scene\tslot\tcount\tlights...']
for(const v of review.views)route.push([v.name,v.slot,count,...v.lights].join('\t'))
writeFileSync(join(out,'route.tsv'),route.join('\n')+'\n')
run(example('interior_check'),out)
review.web=await browser(out,review.views)
build.verify(dir)
writeFileSync(join(out,'inventory.json'),JSON.stringify(review,null,2)+'\n')
const env={...process.env,LUMA_INTERIOR_CAPTURE:out,LUMA_EDITOR_LAYOUT:join(dir,'layout'),
  LUMA_EDITOR_EDITS:join(dir,'edits'),LUMA_EDITOR_PROJECTS:join(dir,'recent')}
execFileSync('cargo',['test','--release','--locked','--features','editor','--bin','luma-engine',
  'interior_catalogue','--','--ignored','--test-threads=1'],{stdio:'inherit',env})
run(process.execPath,'scripts/interiors/report.mjs','--record',out)
