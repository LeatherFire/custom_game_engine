// Chrome · 32 fixed setup frames then 180 steps with the same input in both builds.
// Each sample includes a requestAnimationFrame and a GPU queue fence. This is
// intentionally a browser interval, not GPU-only time or a presentation counter.
import assert from 'node:assert/strict'
import {spawn,execFileSync} from 'node:child_process'
import {once} from 'node:events'
import {mkdirSync,mkdtempSync,readFileSync,realpathSync,writeFileSync} from 'node:fs'
import {join} from 'node:path'
import {fileURLToPath} from 'node:url'
import {compare,scenes,stats} from './quality.mjs'
import {chrome} from '../projects/browser.mjs'

const root=realpathSync(fileURLToPath(new URL('../../',import.meta.url)))
const file='quality-web.json'
const run=(cwd,cmd,...args)=>execFileSync(cmd,args,{cwd,encoding:'utf8'}).trim()
const power=()=>run(root,'pmset','-g','batt').split('\n')[0]

async function server(cwd,children) {
  const code=`import {createServer} from 'node:http'
  import {serve} from './scripts/dev.mjs'
  const server=createServer(serve)
  server.listen(0,'127.0.0.1',()=>process.send(server.address().port))
  process.on('disconnect',()=>server.close())`
  const child=spawn(process.execPath,['--input-type=module','-e',code],
    {cwd,stdio:['ignore','ignore','inherit','ipc']})
  children.push(child)
  const port=await Promise.race([once(child,'message').then(([p])=>p),once(child,'exit').then(()=>0)])
  assert(Number.isInteger(port)&&port>0)
  return 'http://127.0.0.1:'+port
}

async function orbit(page,{url,name,path}) {
  const errors=[]
  const log=msg=>{if(msg.type()==='error')errors.push(msg.text())}
  const problem=error=>errors.push(String(error))
  page.on('console',log)
  page.on('pageerror',problem)
  try {
    await page.setViewportSize({width:1920,height:1080})
    await page.goto(url+'/?capture=1&step=1&scene='+name)
    await page.waitForSelector('body[data-capture-frame="32"]',{timeout:50000})
    if(path)await page.screenshot({path})
    const record=await page.evaluate(async name=>{
      const canvas=document.querySelector('canvas')
      const gpu=canvas.getContext('webgpu').getConfiguration()
      const info=document.body.dataset
      const expected={scene:name,ready:'true',gi:'hybrid',profile:'off',reflections:'local',
        glass:'on',wind:'on',water:'on',sky:'dynamic',lod:'on',staticLod:'on',
        occlusion:'on',impostors:'on',fog:'volume',dof:'off'}
      if(!gpu || canvas.width!==1920 || canvas.height!==1080 || devicePixelRatio!==1 ||
        Object.keys(expected).some(k=>expected[k]!==info[k]))throw Error('Unexpected quality settings '+JSON.stringify(info))
      const frames=[]
      const detail=[0,0,0,Math.fround(Math.fround(Math.PI*2)/180)]
      const queue=gpu.device.queue
      await queue.onSubmittedWorkDone()
      for(let index=0;index<180;index++) {
        const t=performance.now()
        dispatchEvent(new CustomEvent('luma-step',{detail}))
        await new Promise(requestAnimationFrame)
        await queue.onSubmittedWorkDone()
        frames.push(Math.round((performance.now()-t)*1e6))
        if(+info.captureFrame!==33+index)throw Error('Step mismatch '+info.captureFrame)
      }
      return {frames,settings:expected,format:gpu.format,chrome:navigator.userAgent.match(/Chrome\/[\d.]+/)[0]}
    },name)
    if(errors.length)throw Error(errors.join('\n'))
    return 'Quality-'+encodeURIComponent(JSON.stringify(record))+'-end'
  } finally {
    page.off('console',log)
    page.off('pageerror',problem)
  }
}

async function measure(before) {
  assert(before,'node scripts/live/quality-web.mjs BASELINE_DIRECTORY')
  const base=realpathSync(before)
  assert.notEqual(base,root)
  assert.equal(run(base,'git','status','--porcelain'),'')
  const prior=run(base,'git','rev-parse','HEAD')
  mkdirSync(join(root,'.tools'),{recursive:true})
  const dir=mkdtempSync(join(root,'.tools/quality-web-'))
  console.log(dir)
  const data={prior,system:run(root,'sw_vers','-productVersion'),
    chip:run(root,'sysctl','-n','machdep.cpu.brand_string'),powerBefore:power(),scenes:[]}
  const children=[]
  try {
    const urls={A:await server(base,children),B:await server(root,children)}
    await chrome(async cli=>{
      for(const [i,name] of scenes.entries()){
        const runs=[]
        for(const side of i%2?'BAAB':'ABBA'){
          const path=runs.some(r=>r.side===side)?undefined:join(dir,name+'-'+side+'.png')
          const args=JSON.stringify({url:urls[side],name,path})
          const result=await cli('run-code','page=>('+orbit.toString()+')(page,'+args+')')
          const encoded=result.match(/Quality-(\S+?)-end/)
          assert(encoded,result.slice(0,280))
          const r=JSON.parse(decodeURIComponent(encoded[1]))
          const summary=stats(r.frames)
          console.log(name,side,summary)
          runs.push({side,...r,summary})
        }
        const delta=compare(join(dir,name+'-A.png'),join(dir,name+'-B.png'))
        data.scenes.push({name,runs,delta})
      }
    })
  } finally {for(const child of children)child.kill()}
  data.powerAfter=power()
  writeFileSync(join(dir,file),JSON.stringify(data,null,2)+'\n')
  return dir
}
const dir=process.argv[2]==='--check'?(process.argv[3]??'output/metalfx'):await measure(process.argv[2])
const data=JSON.parse(readFileSync(join(dir,file)))
assert.match(data.prior,/^[a-f0-9]{40}$/)
assert.deepEqual(data.scenes.map(e=>e.name),scenes)
for(const [i,s] of data.scenes.entries()) {
  assert.equal(s.runs.map(r=>r.side).join(''),i%2?'BAAB':'ABBA')
  for(const r of s.runs){
    assert.deepEqual(r.summary,stats(r.frames))
    assert.deepEqual(r.settings,s.runs[0].settings)
    assert.equal(r.settings.scene,s.name)
    assert.equal(r.chrome,s.runs[0].chrome)
    assert.equal(r.format,s.runs[0].format)
  }
  if(s.delta.changedPixels===0)assert.equal(s.delta.before,s.delta.after)
}
console.log('Chrome WebGPU · 4 scenes × 4 orbits × 180 steps · 1920 × 1080')
