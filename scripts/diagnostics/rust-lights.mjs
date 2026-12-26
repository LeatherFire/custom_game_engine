// L08 · One typed game. Capture its Metal output and run its WebGPU package
// in a real browser with the same directions and the same 100 km origin.
import assert from 'node:assert/strict'
import {execFileSync} from 'node:child_process'
import {copyFileSync,mkdirSync,mkdtempSync,readFileSync,writeFileSync} from 'node:fs'
import {join,resolve} from 'node:path'
import {chrome} from '../projects/browser.mjs'
import {create} from '../projects/project.mjs'
import {serve} from '../projects/serve.mjs'
import {sha} from './compile.mjs'

const cases=['far','swapped','removed']
const source='scripts/diagnostics/lights.rs'
const platforms=['metal','web']
const path=(dir,side,name)=>join(dir,'rust-'+side+'-'+name+'.png')

async function capture(page,url,dir) {
  const errors=[]
  page.on('pageerror',e=>errors.push(String(e)))
  page.on('console',m=>{if(m.type()==='error')errors.push(m.text())})
  await page.setViewportSize({width:768,height:512})
  await page.goto(url)
  await page.waitForFunction(()=>document.querySelector('#status').hidden)
  for(const [action,key] of [['far',null],['swapped','d'],['removed','a']]){
    if(key)await page.keyboard.down(key)
    await page.evaluate(async()=>{
      const gpu=document.querySelector('canvas').getContext('webgpu').getConfiguration()
      if(!gpu)throw Error('WebGPU is unavailable')
      for(let i=0;i<32;i++)await new Promise(requestAnimationFrame)
      await gpu.device.queue.onSubmittedWorkDone()
    })
    if(key)await page.keyboard.up(key)
    await page.screenshot({path:dir+'/rust-web-'+action+'.png'})
  }
  if(errors.length)throw Error(errors.join('\n'))
  return 'RustLightsOK'
}

async function run(analyze) {
  mkdirSync('.tools/ai02',{recursive:true})
  const work=mkdtempSync(resolve('.tools/ai02/rust-lights-'))
  const dir=join(work,'review')
  const game=join(work,'Oda')
  console.log('L08 · Rust ·',dir)
  mkdirSync(dir)
  execFileSync('cargo',['test','--locked','--release','--test','lights','--','--ignored','--nocapture'],
    {stdio:'inherit',env:{...process.env,LUMA_LIGHT_CAPTURE:dir}})
  create(game,'rust','Oda')
  copyFileSync(source,join(game,'src/lib.rs'))
  execFileSync(process.execPath,['luma.mjs','package','--platform','web'],{cwd:game,stdio:'inherit'})
  const server=await serve(join(game,'dist/web'))
  try {
    const url='http://127.0.0.1:'+server.address().port+'/'
    const result=await chrome(run=>run('run-code','page=>('+capture.toString()+')(page,'+JSON.stringify(url)+','+JSON.stringify(dir)+')'))
    assert.match(result,/RustLightsOK/)
  } finally {server.close()}
  const frames=cases.flatMap(name=>platforms.map(side=>({name,side,...analyze(path(dir,side,name))})))
  const report={source:sha(readFileSync(source)),frames}
  writeFileSync(join(dir,'rust.json'),JSON.stringify(report,null,2)+'\n')
  return dir
}

export async function rustLights(check,analyze) {
  const dir=check?'output/lights':await run(analyze)
  const {source:hash,frames}=JSON.parse(readFileSync(join(dir,'rust.json')))
  assert.equal(hash,sha(readFileSync(source)))
  assert.equal(frames.length,cases.length*platforms.length)
  for(const name of cases) {
    const pair=platforms.map(side=>frames.find(r=>r.name===name && r.side===side))
    for(const row of pair) {
      assert.equal(row.sha256,sha(readFileSync(path(dir,row.side,name))))
      if(name==='removed')assert(Math.max(...row.left,...row.right)<18)
      else {
        const [red,blue]=name==='far'?[row.left,row.right]:[row.right,row.left]
        assert(red[0]-red[2]>40)
        assert(blue[2]-blue[0]>40)
      }
    }
    for(const area of ['left','right']) for(let c=0;c<3;c++)
      assert(Math.abs(pair[0][area][c]-pair[1][area][c])<8)
  }
  console.log('L08 · Rust · 100 km, Metal ve WebGPU, D ile taşıma ve A ile silme, 6 kare')
}
