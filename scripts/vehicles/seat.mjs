// Vary the *timestamps* fed to the shipping WebGPU player's frame callback.
// Never move the camera or car from test code. Sampling stops the callback
// between groups. No timings from this experiment are performance figures.
import assert from 'node:assert/strict'
import {execFileSync} from 'node:child_process'
import {mkdtempSync,rmSync,readFileSync,readdirSync,writeFileSync} from 'node:fs'
import {tmpdir} from 'node:os'
import {join,relative,resolve} from 'node:path'
import {serve} from '../projects/run.mjs'
import {chrome} from '../projects/browser.mjs'
import {json} from '../projects/project.mjs'
import {sha} from '../diagnostics/compile.mjs'
import {readCluster} from './dial.mjs'

const sequence=[4,8,70,0,17,39,12,100,6,62,26,10,86] // 440 ms
async function runSeat(page,url,lang,folder,seq){
  const errors=[]
  page.on('pageerror',e=>errors.push(String(e)))
  page.on('console',m=>{if(m.type()==='error')errors.push(m.text())})
  await page.setViewportSize({width:960,height:600})
  await page.addInitScript(()=>{
    // Both distribution players schedule run(). Start the same clock on
    // their first frame, otherwise a real warm-up can leave a different
    // fraction of a 120 Hz step in each test. Keep Playwright's RAF live.
    const state=window.seat={frames:0,plan:null,dt:[],locked:false}
    const raf=window.requestAnimationFrame.bind(window)
    let game,stamp=0
    window.requestAnimationFrame=fn=>{
      if(!game && fn.name==='run')game=fn
      if(fn!==game)return raf(fn)
      return raf(function frame(){
        if(!state.locked)stamp+=1000/60
        else if(state.plan?.length)stamp+=state.plan.shift()
        else return raf(frame)
        return fn(stamp)
      })
    }
  })
  await page.goto(url)
  await page.waitForFunction(()=>document.querySelector('#status').hidden)
  await page.evaluate(async lang=>{
    const {WebEngine}=await import(new URL(lang==='ts'?'luma.js':'game.js',location.href).href)
    const name=lang==='ts'?'tick':'tick_rust'
    const tick=WebEngine.prototype[name]
    const state=window.seat
    WebEngine.prototype[name]=function(...args) {
      const dt=args[lang==='ts'?5:0]
      if(!state.locked && Math.abs(dt-1/60)>1e-6)throw Error('Unexpected warm-up clock '+dt)
      const result=tick.apply(this,args)
      const car=Object.values(JSON.parse(this.character_frame()).vehicles)[0]
      if(state.locked)state.dt.push(Math.round(1000*dt))
      state.pose={speed:car.speed,z:car.position[2],gear:car.gear,abs:car.wheels.some(w=>w.abs)}
      state.frames++
      return result
    }
  },lang)
  await page.waitForFunction(()=>seat.frames>=42)
  // Two clicks from the opening shot to the driver's seat.
  for(let i=0;i<2;i++){
    await page.mouse.click(700,555)
    const n=await page.evaluate(()=>seat.frames)
    await page.waitForFunction(n=>seat.frames>=n+20,n)
  }
  await page.evaluate(()=>{seat.locked=true})
  const frames=[]
  for(let k=0;k<32;k++){
    if(k===1)await page.keyboard.down('w')
    if(k===23){
      await page.keyboard.up('w')
      await page.keyboard.down('ArrowLeft')
    }
    const plan=k?seq.slice(k%seq.length).concat(seq.slice(0,k%seq.length)):[]
    const data=await page.evaluate(async group=>{
      seat.dt=[]
      seat.plan=group
      const timeout=performance.now()+5000
      while(seat.plan.length){
        if(performance.now()>timeout)throw Error('WebGPU driver capture stalled')
        await new Promise(requestAnimationFrame)
      }
      await document.querySelector('canvas').getContext('webgpu').getConfiguration().device.queue.onSubmittedWorkDone()
      return {dt:seat.dt,...seat.pose}
    },plan)
    if(data.dt.join()!==plan.join())throw Error('Steps '+JSON.stringify(data))
    await page.screenshot({path:folder+'/'+String(k).padStart(2,'0')+'.png',clip:{x:410,y:300,width:140,height:208}})
    frames.push(data)
  }
  await page.keyboard.up('ArrowLeft')
  if(errors.length)throw Error(errors.join('\n'))
  return 'SEAT-'+encodeURIComponent(JSON.stringify(frames))+'-end'
}

export function badges(file){
  const length=140*208*3
  const rgb=execFileSync('ffmpeg',['-v','error','-i',file,'-vf','untile=8x4','-fps_mode','passthrough',
    '-frames:v','32','-pix_fmt','rgb24','-f','rawvideo','-'],{maxBuffer:32*length+4096})
  assert.equal(rgb.length,32*length)
  return Array.from({length:32},(_,k)=>{
    const {badge,selector}=readCluster(rgb.subarray(k*length,(k+1)*length),true)
    // The old camera can recede behind the light-coloured seat back.
    // A bright patch alone is not a badge. Require a compact highlight,
    // plus the separate red PRND marker (the needle moves across the dial).
    return badge?.n>40 && badge.n<650 && selector?.n>=3?badge:null
  })
}

export function checkSeat(data){
  const {frames,inputs}=data
  for(const key of ['game','rest','scene'])assert.match(inputs[key],/^[0-9a-f]{64}$/)
  assert.equal(frames.length,32)
  const first=frames[0].badge
  let peak=0
  for(const [k,{dt,badge,speed,z}] of frames.entries()){
    const n=k%sequence.length
    assert.deepEqual(dt,k?[...sequence.slice(n),...sequence.slice(0,n)]:[])
    assert(Number.isFinite(speed) && Number.isFinite(z))
    assert(badge?.n>40 && Math.abs(badge.angle)<8,JSON.stringify({k,badge}))
    const delta=Math.hypot(badge.x-first.x,badge.y-first.y)
    assert(delta<3,JSON.stringify({k,badge,delta}))
    peak=Math.max(peak,delta)
  }
  assert(Math.abs(frames[0].speed)<.1 && frames[22].speed>92/3.6)
  assert(frames[22].z< -110 && frames.at(-1).z< -155)
  assert(frames.some(f=>f.abs) && frames.some(f=>f.gear===2))
  assert(Math.abs(frames.at(-1).speed)<.3)
  return peak
}

export function compareSeat(before,after){
  assert.equal(before.lang,'ts')
  assert.equal(after.lang,'ts')
  assert.equal(before.frames.length,after.frames.length)
  const drift=checkSeat(after)
  assert.equal(before.inputs.rest,after.inputs.rest)
  assert.equal(before.inputs.scene,after.inputs.scene)
  assert.notEqual(before.inputs.game,after.inputs.game)
  assert.match(before.inputs.game,/^[0-9a-f]{64}$/)
  let maxDistance=0,maxSpeed=0,offset=0,hidden=0
  const first=before.frames[0].badge
  assert(first,'Missing reference badge at rest')
  for(const [i,v] of before.frames.entries()){
    const current=after.frames[i]
    assert.deepEqual(v.dt,current.dt)
    assert.equal(v.gear,current.gear)
    assert.equal(v.abs,current.abs)
    maxDistance=Math.max(maxDistance,Math.abs(v.z-current.z))
    maxSpeed=Math.max(maxSpeed,Math.abs(v.speed-current.speed))
    const mark=v.badge
    if(mark===null){ hidden++; continue }
    assert(mark?.n>40 && mark.n<650 && Math.abs(mark.angle)<8,JSON.stringify({i,mark}))
    offset=Math.max(offset,Math.hypot(mark.x-first.x,mark.y-first.y))
  }
  console.log('WebGPU · ΔZ',maxDistance,'m · Δv',maxSpeed,'m/s · badge',offset,'→',drift,'px · obscured',hidden,'→ 0')
  assert(maxDistance<.001 && maxSpeed<.001)
  return {offset,drift,hidden}
}

// Each crop is 140 × 208 source pixels. Align them only after verifying
// that their recorded clocks, speed readouts and drivetrain states agree.
export function seatSeries(ts,rust,predicted){
  compareSeat(predicted,ts)
  checkSeat(rust)
  assert.equal(rust.inputs.scene,ts.inputs.scene)
  const samples=data=>{
    const first=data.frames[0].badge
    let ms=0
    return data.frames.map(({dt,badge,speed,gear,abs})=>{
      ms+=dt.reduce((total,step)=>total+step,0)
      const kmh=+(Math.abs(speed)*3.6).toFixed(1)
      const shift=badge===null?null:+Math.hypot(badge.x-first.x,badge.y-first.y).toFixed(3)
      return {ms,kmh,gear,abs,shift}
    })
  }
  const other=samples(rust),before=samples(predicted)
  return samples(ts).map(({shift:tsPx,...sample},i)=>{
    const {shift:rustPx,...pair}=other[i]
    assert.deepEqual(sample,pair)
    return {...sample,predictedPx:before[i].shift,tsPx,rustPx}
  })
}

export async function sampleSeat(root,proof,lang){
  const data=await captureSeat(root,proof,lang)
  const peak=checkSeat(data)
  console.log('WebGPU',lang,data.frames[22].speed*3.6,'km/h · max',peak,'px')
}

// The old TS calculation must change exactly one deployed file. Hold a
// digest of every other file (including the WebGPU runtime and all assets).
function inputs(web){
  const digest=name=>sha(readFileSync(join(web,name)))
  const files=readdirSync(web,{recursive:true,withFileTypes:true})
  const paths=files.filter(f=>f.isFile()).map(f=>relative(web,join(f.parentPath,f.name))).sort()
  const rest=paths.filter(name=>name!=='game.js').map(name=>[name,digest(name)])
  return {scene:digest('scenes/main.luma.scene.json'),game:digest('game.js'),rest:sha(json(rest))}
}

export async function captureSeat(root,proof,lang,stem=lang+'-seat'){
  const tmp=mkdtempSync(join(tmpdir(),'luma-seat-'))
  const out=join(proof,stem)
  const server=await serve(join(root,'dist','web'),0)
  try{
    const url='http://127.0.0.1:'+server.address().port+'/'
    const args=[url,lang,tmp,sequence].map(v=>JSON.stringify(v)).join(',')
    const raw=await chrome(run=>run('run-code','page=>('+runSeat.toString()+')(page,'+args+')'))
    const encoded=raw.match(/SEAT-(\S+?)-end/)
    if(!encoded)throw Error(raw.slice(0,950))
    const frames=JSON.parse(decodeURIComponent(encoded[1]))
    execFileSync('ffmpeg',['-v','error','-y','-i',join(tmp,'%02d.png'),'-vf','tile=8x4','-frames:v','1',out+'.png'])
    const data={lang,inputs:inputs(join(root,'dist','web')),sha256:sha(readFileSync(out+'.png')),frames}
    badges(out+'.png').forEach((badge,i)=>frames[i].badge=badge)
    writeFileSync(out+'.json',json(data))
    return data
  }finally{
    server.close()
    rmSync(tmp,{recursive:true,force:true})
  }
}
if(import.meta.main) {
  const dir=resolve(process.argv[2])
  for(const lang of process.argv.slice(3).length?process.argv.slice(3):['ts','rust']){
    assert(['ts','rust'].includes(lang))
    await sampleSeat(join(dir,lang),join(dir,'proof'),lang)
  }
}
