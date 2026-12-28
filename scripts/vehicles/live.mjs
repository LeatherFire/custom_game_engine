// Compare the same section of each car's lane in real event loops. The camera
// follows the car, no image readback or print inside the timed interval.
import assert from 'node:assert/strict'
import {execFileSync,spawnSync} from 'node:child_process'
import {readFileSync,writeFileSync} from 'node:fs'
import {resolve,join} from 'node:path'
import {engine,json} from '../projects/project.mjs'
import {chrome} from '../projects/browser.mjs'
import {serve} from '../projects/run.mjs'
import {sha} from '../diagnostics/compile.mjs'
import {circuit} from './create.mjs'
import {track} from './regent.mjs'

// Data comes from the previous physics step visible at the start of each
// update. The timed interval ends before braking. Kora also needs a landing.
export function analyze(trace,sedan=false){
  const i=trace.findIndex(([,z])=>z<=0)
  const j=trace.findIndex(([,z])=>z<=(sedan?-140:-184))
  const end=trace.findIndex(([,z])=>z<=(sedan?-176:-206))
  assert(i>0&&j>i&&end>j,'The full route was not recorded')
  const series=trace.slice(i,j+1)
  const landing=trace.slice(j).findIndex(([,z,,contacts])=>z< -190&&contacts===4)
  if(sedan){
    assert(series.every(([, , ,n])=>n===4),'Unexpected wheel lift')
    assert(series.at(-1)[2]>92/3.6,'Insufficient speed at end of run')
    assert(trace.slice(end).some(([,,v])=>Math.abs(v)<.3),'Failed to stop')
  }else assert(series.some(([,z,,n])=>z< -155 && n===0) && landing>0,'Jump did not complete')
  const intervals=series.slice(1).map(([t],k)=>t-series[k][0])
  const elapsed=series.at(-1)[0]-series[0][0]
  assert(intervals.every(n=>n>0))
  const sorted=[...intervals].sort((a,b)=>a-b)
  const percentile=x=>sorted[Math.ceil(x*sorted.length)-1]/1e3
  const round=x=>+x.toFixed(3)
  return {
    frames:intervals.length,seconds:elapsed/1e6,updatesPerSecond:round(intervals.length*1e6/elapsed),
    medianMs:percentile(.5),p95Ms:percentile(.95),p99Ms:percentile(.99),maxMs:percentile(1),
    over33:intervals.filter(x=>x>1e6/30).length,
    maxKmh:round(3.6*Math.max(...series.map(s=>s[2]))),
    startZ:round(series[0][1]),endZ:round(series.at(-1)[1]),landingZ:sedan?null:round(trace[j+landing][1]),
    intervalsUs:intervals
  }
}

async function webRun(page,url,sedan){
  const errors=[]
  page.on('pageerror',e=>errors.push(String(e)))
  page.on('console',m=>{if(m.type()==='error')errors.push(m.text())})
  await page.setViewportSize({width:1440,height:900})
  await page.goto(url)
  await page.waitForFunction(()=>document.querySelector('#status').hidden)
  const info=await page.evaluate(async sedan=>{
    const canvas=document.querySelector('canvas')
    const gpu=canvas.getContext('webgpu').getConfiguration()
    const {WebEngine}=await import(new URL('luma.js',location.href).href)
    const read=WebEngine.prototype.character_frame
    const a=window.laps=[]
    WebEngine.prototype.character_frame=function(){
      const time=Math.round(performance.now()*1000)
      const pose=read.call(this)
      const k=Object.values(JSON.parse(pose).vehicles)[sedan?0:1]
      a.push([time,+k.position[2].toFixed(5),+k.speed.toFixed(5),k.wheels.filter(w=>w.contact).length])
      return pose
    }
    return {chrome:navigator.userAgent.match(/Chrome\/[\d.]+/)?.[0],format:gpu.format,size:[canvas.width,canvas.height]}
  },sedan)
  await page.mouse.click(sedan?40:1440-260,sedan?40:900-45)
  await page.waitForFunction(()=>laps.length>=90)
  await page.keyboard.down('w')
  await page.waitForFunction(z=>laps.at(-1)[1]<z,sedan?-150:-185)
  await page.keyboard.up('w')
  await page.keyboard.down('ArrowLeft')
  await page.waitForFunction(z=>laps.at(-1)[1]<z && Math.abs(laps.at(-1)[2])<.3,sedan?-176:-206)
  await page.keyboard.up('ArrowLeft')
  const trace=await page.evaluate(()=>laps)
  if(errors.length)throw Error(errors.join('\n'))
  return 'R03-'+encodeURIComponent(JSON.stringify({info,trace}))+'-end'
}

export async function measure(dir,output,sedan,scene=sedan?track():circuit()){
  const stamp=sha(json(scene))
  const digests={}
  for(const {path} of JSON.parse(readFileSync(join(dir,'Game.json'))).assets){
    const file=sha(readFileSync(join(dir,path)))
    assert.equal(sha(readFileSync(join(dir,'dist/web',path))),file,path)
    digests[path]=file
  }
  for(const root of [dir,join(dir,'dist/web')]){
    assert.equal(sha(readFileSync(join(root,'scenes/main.luma.scene.json'))),stamp)
  }
  assert.deepEqual(readFileSync(join(dir,'src/main.ts')),readFileSync(join(engine,sedan?'scripts/vehicles/regent.ts':'scripts/vehicles/game.ts')))
  const build=command=>execFileSync('cargo',['build','--release','--locked','--example',command],{cwd:engine,stdio:'inherit'})
  build('vehicle_live')
  const run=spawnSync(join(engine,'target/release/examples/vehicle_live'),[process.env.LUMA_LIVE_FRAMES??'1020',...sedan?['--sedan']:[]],
    {cwd:dir,encoding:'utf8',timeout:150000})
  if(run.error)throw run.error
  assert.equal(run.status,0,run.stderr)
  const size=run.stderr.match(/Luma \| Metal \| (.+) \| (\d+)×(\d+)/)
  assert(size && run.stderr.includes('generated=0') && run.stderr.includes('enabled=false'),run.stderr)
  const metal={device:size[1],size:[+size[2],+size[3]],...analyze(JSON.parse(run.stdout),sedan)}
  console.log('Metal',metal.updatesPerSecond,'· p95',metal.p95Ms)
  const server=await serve(join(dir,'dist/web'),0)
  let web
  try{
    const url='http://127.0.0.1:'+server.address().port+'/'
    const raw=await chrome(run=>run('run-code','page=>('+webRun.toString()+')(page,'+JSON.stringify(url)+','+sedan+')'))
    const encoded=raw.match(/R03-(\S+?)-end/)
    if(!encoded)throw Error(raw.slice(0,700))
    const {info,trace}=JSON.parse(decodeURIComponent(encoded[1]))
    web={...info,...analyze(trace,sedan)}
    console.log('WebGPU',web.updatesPerSecond,'· p95',web.p95Ms)
  }finally{server.close()}
  assert.deepEqual(web.size,metal.size)
  writeFileSync(output,json({schema:1,circuitSha256:stamp,assetsSha256:sha(json(digests)),metal,web}),{flag:'wx'})
}

if(import.meta.main){
  const sedan=process.argv[4]==='--sedan'
  assert.equal(process.argv.length,sedan?5:4,'npm run vehicle:live -- PROJECT NEW_REPORT.json [--sedan]')
  await measure(resolve(process.argv[2]),resolve(process.argv[3]),sedan)
}
