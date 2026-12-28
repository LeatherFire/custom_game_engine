// Exercise the shipping player. Read only the public per-frame feedback in this tab.
import assert from 'node:assert/strict'
import {readFileSync,writeFileSync} from 'node:fs'
import {execFileSync} from 'node:child_process'
import {join,resolve} from 'node:path'
import {serve} from '../projects/run.mjs'
import {chrome} from '../projects/browser.mjs'
import {sha} from '../diagnostics/compile.mjs'
import {measureCluster,checkCluster} from './dial.mjs'

async function drive(page,url,lang,base,exercise,sedan) {
  const errors=[]
  page.on('pageerror',e=>errors.push(String(e)))
  page.on('console',m=>{if(m.type()==='error')errors.push(m.text())})
  page.on('response',r=>{if(!r.ok())errors.push(r.url()+' '+r.status())})
  await page.setViewportSize({width:960,height:600})
  await page.addInitScript(()=>{
    // Collect only levels on CPAL's own stereo buffers. Do not create an audio
    // input or modify playback, system output or the player's WebGPU loop.
    const original=AudioBufferSourceNode.prototype.start
    const meters=window.levels={blocks:0,active:0,peak:0,meanSquare:0,stereo:0}
    AudioBufferSourceNode.prototype.start=function(...args){
      const data=this.buffer
      if(data && data.numberOfChannels===2){
        meters.sampleRate=data.sampleRate
        const l=data.getChannelData(0),r=data.getChannelData(1)
        let total=0,delta=0
        for(let i=0;i<l.length;i+=8){
          total+=l[i]*l[i]+r[i]*r[i]
          delta+=Math.abs(l[i]-r[i])
          meters.peak=Math.max(meters.peak,Math.abs(l[i]),Math.abs(r[i]))
        }
        const energy=4*total/l.length
        meters.blocks++
        meters.active+=Number(energy>1e-7)
        meters.meanSquare+=energy
        meters.stereo+=Number(delta>.01)
      }
      return original.apply(this,args)
    }
  })
  await page.goto(url)
  await page.waitForFunction(wheel=>document.querySelector('#status').hidden &&
    performance.getEntriesByType('resource').some(r=>r.name.endsWith('/assets/vehicles/'+wheel)),
    sedan?'regent/wheel.glb':'kora-wheel.glb',{timeout:30000})
  const info=await page.evaluate(async lang=>{
    const canvas=document.querySelector('canvas')
    const gpu=canvas.getContext('webgpu').getConfiguration()
    const {WebEngine}=await import(new URL(lang==='ts'?'luma.js':'game.js',location.href).href)
    const name=lang==='ts'?'tick':'tick_rust'
    const tick=WebEngine.prototype[name]
    const test=window.probe={frames:0,stats:[]}
    WebEngine.prototype[name]=function(...args) {
      const v=tick.apply(this,args)
      const cars=Object.values(JSON.parse(this.character_frame()).vehicles)
      test.frames++
      test.cars=cars
      cars.forEach((car,i)=>{
        const s=test.stats[i]??={distance:0,maxKmh:0,maxSteer:0,maxRpm:0,abs:false,tcs:false,
          gears:[],allClear:false,landed:false,wet:false,braking:false}
        const {position:[x,y,z],speed,rpm,gear,wheels}=car
        s.distance=Math.max(s.distance,(i?5.64:4.1)-z)
        s.maxKmh=Math.max(s.maxKmh,speed*3.6)
        s.maxRpm=Math.max(s.maxRpm,rpm)
        s.maxSteer=Math.max(s.maxSteer,...wheels.map(w=>Math.abs(w.steer)))
        s.abs ||= wheels.some(w=>w.abs)
        s.tcs ||= wheels.some(w=>w.tractionControl)
        s.wet ||= wheels.some(w=>w.contact && w.grip>0 && w.grip<.6)
        s.braking ||= wheels.some(w=>w.brakeTorque>0)
        s.allClear ||= z < -150 && wheels.every(w=>!w.contact)
        s.landed ||= s.allClear && z < -160 && wheels.every(w=>w.contact)
        if(!s.gears.includes(gear))s.gears.push(gear)
      })
      return v
    }
    return {chrome:navigator.userAgent.match(/Chrome\/[\d.]+/)?.[0],format:gpu.format,size:[canvas.width,canvas.height],lang}
  },lang)
  const wait=async frames=>page.evaluate(async frames=>{
    for(let k=0;k<frames;k++)await new Promise(requestAnimationFrame)
    await document.querySelector('canvas').getContext('webgpu').getConfiguration().device.queue.onSubmittedWorkDone()
  },frames)
  const snap=async name=>page.screenshot({path:base+'-'+name+'.png'})
  const until=async (fn,step)=>{
    try{await page.waitForFunction(fn,null,{timeout:35000})}
    catch{
      await snap('failure')
      const probe=await page.evaluate(()=>({frames:window.probe.frames,cars:window.probe.cars?.map(c=>[c.position,c.speed]),stats:window.probe.stats}))
      throw Error(step+' '+JSON.stringify({probe,errors}))
    }
  }
  const press=async n=>{await page.mouse.click(960-260+n*99,600-45);await wait(5)}
  await wait(28)
  await exercise(page,snap,wait,until,press)
  if(errors.length)throw Error(errors.join('\n'))
  return 'R03-'+encodeURIComponent(JSON.stringify({...info,...await page.evaluate(()=>({
    frames:probe.frames,stats:probe.stats,audio:{...levels,
      files:[...new Set(performance.getEntriesByType('resource').map(e=>e.name.split('/').at(-1)).filter(s=>s.endsWith('.wav')))].sort()}}))}))+'-end'
}

async function circuit(page,snap,wait,until,press){
  await until(()=>probe.cars.length===2 && probe.cars.every(c=>c.wheels.length===4 && c.wheels.every(w=>w.contact)),'contact')
  await snap('start')
  await press(2)
  await until(()=>levels.active>=4,'idle audio')
  await wait(16)
  await snap('coast')
  await page.keyboard.down('ArrowLeft')
  await wait(19)
  await snap('brake')
  await page.keyboard.up('ArrowLeft')
  await page.keyboard.down('s')
  await until(()=>probe.cars[0].gear===-1,'engaged reverse')
  await wait(6)
  await snap('reverse')
  await page.keyboard.up('s')
  await press(2)
  await until(()=>probe.cars[0].gear===1 && Math.abs(probe.cars[0].speed)<.1,'reset reverse')
  await page.keyboard.down('w')
  await until(()=>probe.cars[0].speed>18,'acceleration')
  await snap('coupe')
  await page.keyboard.down('d')
  await until(()=>probe.stats[0].maxSteer>.03,'steering')
  await page.keyboard.up('d')
  await page.keyboard.up('w')
  await page.keyboard.down('ArrowLeft')
  await until(()=>Math.abs(probe.cars[0].speed)<.4 && probe.stats[0].braking,'brake')
  await page.keyboard.up('ArrowLeft')
  await press(2)
  await until(()=>Math.abs(probe.cars[0].position[2]-4.1)<.03,'reset 1')
  await press(0)
  await snap('kora')
  await page.keyboard.down('w')
  await until(()=>probe.stats[1].allClear,'jump')
  await snap('jump')
  await page.keyboard.up('w')
  await until(()=>probe.stats[1].landed,'landing')
  await page.keyboard.down('ArrowLeft')
  await until(()=>Math.abs(probe.cars[1].speed)<.4 && probe.stats[1].braking,'stop')
  await page.keyboard.up('ArrowLeft')
  await press(2)
  await until(()=>Math.abs(probe.cars[1].position[2]-5.64)<.03,'reset 2')
  await press(1)
  await snap('camera')
  for(const view of ['overhead','wheel','exterior']){
    await press(1)
    await wait(16)
    await snap(view)
  }
}

// Use normal controls on the shipping player. Check panel movement in
// rendered pixels as well as the underlying drivetrain's numeric feedback.
async function regent(page,snap,wait,until,press){
  await until(()=>probe.cars.length===1 && probe.cars[0].wheels.every(w=>w.contact),'contact')
  await snap('start')
  await press(1)
  await until(()=>levels.active>=4,'idle audio')
  await wait(14)
  await snap('closed')
  await page.mouse.click(833,90)
  await wait(46)
  await snap('half')
  await page.mouse.click(780,397)
  await wait(70)
  await snap('open')
  await page.mouse.click(882,397)
  await wait(70)
  await snap('shut')
  await press(1)
  await press(2)
  await wait(26)
  await snap('coast')
  await page.keyboard.down('ArrowLeft')
  await wait(18)
  await snap('brake')
  await page.keyboard.up('ArrowLeft')
  await page.keyboard.down('s')
  await until(()=>probe.cars[0].gear===-1 && probe.cars[0].speed<-.55,'reverse')
  await wait(12)
  await snap('reverse')
  await press(0)
  await page.keyboard.up('s')
  await wait(15)
  await snap('driver-r')
  await press(2)
  await until(()=>Math.abs(probe.cars[0].speed)<.05 && probe.cars[0].gear===1,'reset')
  await press(0)
  await wait(26)
  await snap('driver')
  await page.keyboard.down('w')
  await until(()=>probe.cars[0].speed>18,'acceleration')
  await snap('speed')
  await page.keyboard.down('d')
  await until(()=>probe.stats[0].maxSteer>.063,'steer')
  await snap('turn')
  await page.keyboard.up('d')
  await page.keyboard.up('w')
  await page.keyboard.down('ArrowLeft')
  await until(()=>Math.abs(probe.cars[0].speed)<.4 && probe.stats[0].abs,'ABS stop')
  await page.keyboard.up('ArrowLeft')
  await press(2)
  await until(()=>Math.abs(probe.cars[0].position[2]-4.1)<.03,'restart')
  await press(0)
  for (const name of ['front','side','back']){
    await press(0)
    await wait(23)
    await snap(name)
  }
}

// Ignore the entire right drawer, lower HUD and sky. Count strong changes
// over the car. Sampling a closed frame twice provides a temporal noise floor.
export function panelPixels(base){
  const rgb=key=>execFileSync('ffmpeg',['-v','error','-i',base+'-'+key+'.png','-vf','crop=640:308:66:130',
    '-frames:v','1','-pix_fmt','rgb24','-f','rawvideo','-'])
  const closed=rgb('closed')
  assert.equal(closed.length,640*308*3)
  const change=key=>{
    const b=rgb(key)
    assert.equal(b.length,closed.length)
    let n=0
    for(let i=0;i<b.length;i+=3){
      const delta=Math.abs(b[i]-closed[i])+Math.abs(b[i+1]-closed[i+1])+Math.abs(b[i+2]-closed[i+2])
      if(delta>108)n++
    }
    return n
  }
  const panels={half:change('half'),open:change('open'),shut:change('shut')}
  assert(panels.half>panels.shut+500 && panels.open>panels.half+500,JSON.stringify(panels))
  return panels
}

export async function checkDrive(dir,base,sedan=false) {
  const lang=JSON.parse(readFileSync(join(dir,'Game.json'))).language
  const server=await serve(join(dir,'dist/web'),0)
  try{
    const args=['http://127.0.0.1:'+server.address().port+'/',lang,base].map(x=>JSON.stringify(x)).join(',')
    const test=sedan?regent:circuit
    const raw=await chrome(run=>run('run-code','page=>('+drive.toString()+')(page,'+args+','+test.toString()+','+sedan+')'))
    const encoded=raw.match(/R03-(\S+?)-end/)
    if(!encoded)throw Error(raw.slice(0,700))
    const data=JSON.parse(decodeURIComponent(encoded[1]))
    assert(data.stats[0].maxSteer>.03 && data.stats[0].maxKmh>63)
    if(sedan){
      data.panels=panelPixels(base)
      data.cluster=measureCluster(base)
      checkCluster(data.cluster)
      assert.equal(data.stats.length,1)
      const {gears,abs,distance}=data.stats[0]
      assert(gears.includes(-1) && gears.includes(2) && abs && distance>40)
    } else assert(data.stats[1].wet && data.stats[1].landed && data.stats[1].gears.includes(3))
    assert(data.stats.every(s=>s.braking && s.maxRpm>2500))
    assert(data.audio.active>8 && data.audio.stereo>4 && data.audio.peak>.01 && data.audio.peak<1,JSON.stringify(data.audio))
    assert.equal(data.audio.files.length,sedan?4:6,JSON.stringify(data.audio))
    data.images={}
    const images=sedan?['start','closed','half','open','shut','coast','brake','reverse','driver-r','driver','speed','turn','front','side','back']:
      ['start','coast','brake','reverse','coupe','kora','jump','camera','overhead','wheel','exterior']
    for(const screen of images)data.images[screen]=sha(readFileSync(base+'-'+screen+'.png'))
    assert.equal(new Set(Object.values(data.images)).size,images.length)
    writeFileSync(base+'.json',JSON.stringify(data,null,2)+'\n')
    console.log(lang,data.chrome,data.format,data.frames,data.stats.map(s=>Math.round(s.maxKmh)))
    return data
  }finally{server.close()}
}
if(import.meta.main)await checkDrive(resolve(process.argv[2]),resolve(process.argv[3]),process.argv.includes('--sedan'))
