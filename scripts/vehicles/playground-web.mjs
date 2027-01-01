// R12. Feed the packaged WebGPU player repeatable presentation timestamps,
// actual input events and a different D1 document in a disposable copy.
// The clock can stop for screenshots. This is not a performance benchmark.
import assert from 'node:assert/strict'
import {cpSync,lstatSync,mkdirSync,mkdtempSync,readFileSync,realpathSync,rmSync,writeFileSync} from 'node:fs'
import {tmpdir} from 'node:os'
import {join,resolve} from 'node:path'
import {bundle,writeBundle} from '../projects/build.mjs'
import {chrome} from '../projects/browser.mjs'
import {serve} from '../projects/serve.mjs'
import {json,readProject} from '../projects/project.mjs'
import {sceneFile} from '../projects/resources.mjs'
import {labAssets,playground} from './playground.mjs'

const tests=['control','left','right','side','roof','glass']

// This function runs inside the existing Playwright harness. It reads only
// the game's public feedback. A scratch can leave damage.hits at zero.
async function drive(page,url,station,base,rust){
  const errors=[]
  page.on('pageerror',e=>errors.push(String(e)))
  page.on('console',m=>{if(m.type()==='error')errors.push(m.text())})
  page.on('response',r=>{if(!r.ok())errors.push(r.url()+' '+r.status())})
  await page.setViewportSize({width:1152,height:720})
  await page.addInitScript(()=>{
    const raf=window.requestAnimationFrame.bind(window)
    const clock=window.lab={warm:true,remaining:0,stamp:0,ticks:[],loaded:0}
    let game
    window.requestAnimationFrame=fn=>{
      if(!game&&fn.name==='run')game=fn
      if(fn!==game)return raf(fn)
      return raf(function next(){
        if(!clock.warm){
          if(!clock.remaining)return raf(next)
          clock.remaining--
          clock.stamp+=1000/30
        }
        fn(clock.stamp)
      })
    }
  })
  await page.goto(url)
  await page.bringToFront()
  await page.waitForFunction(()=>document.querySelector('#status').hidden,null,{timeout:60000})
  const gpu=await page.evaluate(async rust=>{
    const {WebEngine}=await import(new URL(rust?'game.js':'luma.js',location.href).href)
    const name=rust?'tick_rust':'tick',tick=WebEngine.prototype[name]
    WebEngine.prototype[name]=function(...args){
      const result=tick.apply(this,args)
      const dt=args[rust?0:5]
      if(lab.warm){
        if(dt!==0)throw Error('Warm-up clock advanced')
        lab.loaded++
      }else{
        if(Math.abs(dt-1/30)>1e-6)throw Error('Unexpected input step '+dt)
        const {position,velocity,rotation,speed,damage,wheels}=Object.values(JSON.parse(this.character_frame()).vehicles)[0]
        lab.ticks.push({position,velocity,rotation,speed,damage,contacts:wheels.filter(w=>w.contact).length})
      }
      return result
    }
    const canvas=document.querySelector('canvas')
    const config=canvas.getContext('webgpu').getConfiguration()
    return {width:canvas.width,height:canvas.height,format:config.format,scale:devicePixelRatio}
  },rust)
  await page.waitForFunction(()=>lab.loaded>=32)
  await page.evaluate(()=>{lab.warm=false})
  function advance(count){
    return page.evaluate(async n=>{
      const index=lab.ticks.length
      lab.remaining=n
      const end=performance.now()+30000
      while(lab.remaining){
        if(performance.now()>end)throw Error('WebGPU capture stalled')
        await new Promise(requestAnimationFrame)
      }
      await document.querySelector('canvas').getContext('webgpu').getConfiguration().device.queue.onSubmittedWorkDone()
      if(lab.ticks.length!==index+n)throw Error('Missing ticks')
      return lab.ticks.at(-1)
    },count)
  }
  const snap=name=>page.screenshot({path:base+'-'+name+'.png'})
  const tap=async key=>{
    await page.keyboard.down(key)
    await advance(2)
    await page.keyboard.up(key)
    await advance(2)
  }
  // From chase, use the driver's seat for glass, the bonnet for overhead
  // damage and a profile for the two rails. Orbit with the ordinary mouse.
  async function inspect(repaired=false){
    const count=station==='glass'?1:station==='roof'||station==='side'?2:3
    for(let i=0;i<count;i++)await tap('c')
    if(count>1){
      const dx=station==='right'?Math.PI*320:0
      // After a reset the car sits between the banks again. Look over
      // the near ramp instead of putting the camera inside it.
      const dy=station==='roof'||(station==='multi'&&repaired)?362:36
      const x=dx?62:576
      await page.mouse.move(x,240)
      await page.mouse.down()
      await page.mouse.move(x+dx/gpu.scale,240+dy/gpu.scale,{steps:8})
      await page.mouse.up()
    }
    await advance(22)
  }
  if(station==='mechanics'||station==='idle'){
    // Two fresh copies, identical 30 Hz commands up to and including impact.
    // Keep both against the same barrier. Only the throttle changes at tick 130.
    const rest=await advance(30)
    await snap('start')
    await page.keyboard.down('w')
    const approach=await advance(80)
    const contact=await advance(20)
    if(station==='idle')await page.keyboard.up('w')
    await snap('contact')
    await inspect() // 3 taps, then 22 frames to settle on the side view
    const warning=await advance(150-34)
    await snap('warm')
    const stop=await advance(180)
    if(station==='mechanics')await page.keyboard.up('w')
    await snap('end')
    const trace=await page.evaluate(()=>{
      const ticks=lab.ticks
      const hit=ticks.findIndex(t=>t.damage.hits>0)
      const time=condition=>{
        const i=ticks.findIndex(condition)
        return i<0?null:i+1
      }
      return {
        hz:30,hitTick:hit<0?null:hit+1,decisionTick:130,
        warningTick:time(t=>t.damage.smoking),
        stopTick:time(t=>t.damage.disabled),
        impactSpeed:hit>0?ticks[hit-1].speed:null,
        peakTemperatureC:Math.max(...ticks.map(t=>t.damage.systems.temperatureC)),
        samples:ticks.slice(129).filter((_,i)=>i%30===0).map(({damage:d},second)=>({
          second,temperatureC:d.systems.temperatureC,power:d.systems.power,
          smoking:d.smoking,disabled:d.disabled,hits:d.hits
        }))
      }
    })
    await tap('r')
    const reset=await advance(12)
    await snap('reset')
    return 'LAB-'+encodeURIComponent(JSON.stringify({station,gpu,rest,approach,contact,warning,stop,trace,reset,errors}))+'-end'
  }
  const scrape=['left','right'].includes(station)
  const drop=['side','roof','glass','multi'].includes(station)
  await advance(8)
  await snap('start')
  const mark=station==='multi'?72:station==='side'?64:26
  await advance(mark-8)
  if(drop)await snap('contact')
  const rest=await advance(96-mark)
  // A light prop gives the car less vertical speed than initial spring
  // settling. Compare equal clock ticks against the unobstructed control.
  const velocity=await page.evaluate(()=>lab.ticks.map(({velocity:[x,y]})=>[+x.toFixed(8),+y.toFixed(8)]))
  await page.keyboard.down('w')
  const approach=await advance(100)
  const pass=await advance(24)
  if(scrape)await snap('contact')
  const clear=await advance(38)
  await page.keyboard.up('w')
  await page.keyboard.down('ArrowLeft')
  const stop=await advance(100)
  await page.keyboard.up('ArrowLeft')
  await inspect()
  await snap('detail')
  await tap('r')
  await inspect(true)
  const reset=await advance(12)
  await snap('reset')
  return 'LAB-'+encodeURIComponent(JSON.stringify({station,gpu,rest,velocity,approach,pass,clear,stop,reset,errors}))+'-end'
}

// Each sample covers four physics steps. Differentiate the residual, not
// the raw vehicle speed. Reject slowing in the previous direction and group
// consecutive samples of a pulse instead of counting each as a new hit.
function lateralPulses(velocity,control){
  const x=velocity.map(([vx],i)=>vx-control[i][0])
  const changes=x.slice(49).map((v,i)=>v-x[i+48])
  // The suspension rings after the last impact. Compare only substantial
  // changes in the 50–96 window, with a floor above the telemetry precision.
  const threshold=Math.max(1e-5,.15*Math.max(...changes.map(Math.abs)))
  const pulses=[]
  for(const [i,dv] of changes.entries()){
    if(dv*x[i+49]<=0 || Math.abs(dv)<threshold)continue
    const pulse={tick:i+50,axis:dv>0?'right':'left',deltaMps:dv,accelerationMps2:dv*30}
    const last=pulses.at(-1)
    if(last?.axis!==pulse.axis)pulses.push(pulse)
    else if(Math.abs(dv)>Math.abs(last.deltaMps))pulses[pulses.length-1]=pulse
  }
  assert(pulses.length===8 && pulses[0].axis==='right',
    'multi · expected eight alternating lateral pulses '+JSON.stringify(pulses))
  return {pulses}
}

export function compareMechanics(result,idle){
  const {station,gpu,rest,approach,contact,warning,stop,trace,reset,errors}=result
  assert.deepEqual(errors,[])
  assert(gpu.format && gpu.width>0 && gpu.height>0)
  assert.equal(rest.contacts,4)
  assert.equal(rest.damage.hits,0)
  assert(approach.speed>5 && approach.damage.hits===0)
  assert.equal(trace.hz,30)
  assert.equal(trace.decisionTick,130)
  assert(trace.hitTick>110 && trace.hitTick<=130 && trace.impactSpeed>7 && trace.impactSpeed<12)
  const first=contact.damage
  assert.equal(first.zone,'front')
  assert.equal(first.hits,1)
  assert(first.amount>0 && first.amount<.72 && !first.disabled && !first.smoking)
  assert(first.systems.cooling>.8)
  assert.equal(trace.samples.length,12)
  assert(trace.samples.every(s=>s.hits===1 && s.power>=0 && s.power<=1))
  assert.equal(stop.damage.amount,first.amount)
  assert(!stop.damage.exploded)
  assert.equal(reset.contacts,4)
  assert(Math.abs(reset.position[0])<.02 && Math.abs(reset.position[2])<.02)
  assert.deepEqual(reset.damage,rest.damage)
  if(station==='idle'){
    assert.equal(trace.warningTick,null)
    assert.equal(trace.stopTick,null)
    assert(!stop.damage.disabled && stop.damage.systems.temperatureC<108)
    return
  }
  assert.equal(station,'mechanics')
  assert.equal(idle.station,'idle')
  assert.deepEqual(gpu,idle.gpu)
  assert.deepEqual(contact,idle.contact)
  assert(trace.warningTick>trace.hitTick && trace.warningTick<=280)
  assert(trace.stopTick>280 && trace.stopTick<=460)
  assert(warning.damage.smoking && !warning.damage.disabled && warning.damage.systems.temperatureC>108)
  assert(warning.damage.systems.power<first.systems.power)
  assert(trace.peakTemperatureC>=131 && trace.peakTemperatureC>idle.trace.peakTemperatureC+15)
  assert(stop.damage.disabled && stop.damage.systems.power===0)
  return {impactSpeed:trace.impactSpeed,warningS:(trace.warningTick-trace.hitTick)/trace.hz,
    stopS:(trace.stopTick-trace.hitTick)/trace.hz,peakTemperatureC:trace.peakTemperatureC,
    idlePeakTemperatureC:idle.trace.peakTemperatureC}
}

export function compare(result,control){
  const {station,gpu,rest,velocity,approach,clear,stop,reset,errors}=result
  assert.deepEqual(errors,[])
  assert(gpu.format && gpu.width>0 && gpu.height>0)
  assert.equal(rest.contacts,4)
  assert.equal(velocity.length,96)
  assert(approach.speed>5 && approach.position[2]<-10)
  assert(clear.position[2]<-34 && clear.speed>10)
  assert(Math.abs(stop.speed)<.2)
  assert(Math.abs(reset.position[0])<.02 && Math.abs(reset.position[2])<.02)
  assert(reset.damage.amount===0 && reset.contacts===4)
  if(station==='control'){
    assert(Math.abs(clear.position[0])<.02)
    return
  }
  assert.deepEqual(control.gpu,gpu)
  if(station==='multi'){
    assert.equal(control.station,'control')
    assert.equal(control.velocity.length,velocity.length)
    return lateralPulses(velocity,control.velocity)
  }
  if(station==='left'||station==='right'){
    const sign=station==='left'?1:-1
    assert(Math.abs(approach.position[0]-control.approach.position[0])<.02)
    assert(sign*(clear.position[0]-control.clear.position[0])>.1,station+' · no lateral deflection')
  }else{
    const side=station==='side',axis=side?0:1
    const delta=velocity.map((v,i)=>(v[axis]-control.velocity[i][axis])*(side?1:-1))
    const change=Math.max(...delta),tick=delta.indexOf(change)+1
    assert(change>1e-6 && tick>(side?36:12) && tick<(side?93:50),
      station+' · expected a distinct contact '+JSON.stringify({tick,change}))
    return {tick,axis:side?'right':'down',deltaMps:change}
  }
}

function copy(src,dst){
  cpSync(src,dst,{recursive:true,filter:path=>{
    const s=lstatSync(path)
    assert(s.isFile()||s.isDirectory(),'Expected normal project files')
    return true
  }})
}

export async function playgroundWeb(project,out,multi=false){
  const {game,root}=readProject(project)
  assert(game.scenes.includes('main'))
  const rust=game.language==='rust'
  const web=join(root,'dist','web')
  // Main is the weight-free reference for both the parked and driven phases.
  const thermal=multi==='mechanics'
  if(thermal)assert(game.scenes.includes('mechanics'),'Create an R15 playground project first')
  const docs=thermal?null:playground()
  mkdirSync(out)
  const tmp=realpathSync(mkdtempSync(join(tmpdir(),'luma-r12-')))
  const served=join(tmp,'dist/web')
  const results={}
  try{
    copy(web,served)
    const paths=new Set(game.assets.map(a=>a.path))
    mkdirSync(join(served,'assets/vehicles/lab'),{recursive:true})
    if(!thermal)for(const [path,data] of labAssets()){
      if(!paths.has(path))game.assets.push({path,license:'licenses/vehicles.md'})
      writeFileSync(join(served,path),data)
    }
    if(!rust){
      copy(join(root,'src'),join(tmp,'src'))
      copy(join(served,'assets'),join(tmp,'assets'))
      const config=JSON.parse(readFileSync(join(root,'tsconfig.json')))
      config.compilerOptions.paths.luma=config.compilerOptions.paths.luma.map(p=>resolve(root,p))
      writeFileSync(join(tmp,'tsconfig.json'),json(config))
      mkdirSync(join(tmp,'scenes'))
      writeFileSync(join(tmp,'Game.json'),json({...game,scenes:['main']}))
    }
    const stations=thermal?['idle','mechanics']:multi==='folds'?['control','multi']:multi?[...tests,'multi']:tests
    for(const station of stations){
      const doc=thermal?readFileSync(join(root,sceneFile('mechanics')),'utf8')
        :json(docs[station==='control'?'main':station])
      writeFileSync(join(served,sceneFile('main')),doc)
      if(!rust){
        // TS carries its scene strings inside the game bundle. Rust fetches
        // the scene list from the staged web root during initialisation.
        writeFileSync(join(tmp,sceneFile('main')),doc)
        writeBundle(served,await bundle(tmp),'web')
      }
      const server=await serve(served)
      try{
        const url='http://127.0.0.1:'+server.address().port+'/'
        const args=[url,station,join(out,station),rust].map(v=>JSON.stringify(v)).join(',')
        const raw=await chrome(run=>run('run-code','page=>('+drive.toString()+')(page,'+args+')'))
        const payload=raw.match(/LAB-(\S+?)-end/)
        assert(payload,raw.slice(0,800))
        const data=results[station]=JSON.parse(decodeURIComponent(payload[1]))
        writeFileSync(join(out,station+'.json'),json(data),{flag:'wx'})
        if(thermal){
          data.comparison=compareMechanics(data,results.idle)
          console.log(game.language,station,'· WebGPU',data.comparison??data.trace.peakTemperatureC)
        }else{
          data.impulse=compare(data,results.control)
          console.log(game.language,station,'· WebGPU',data.impulse??'', '· x',data.clear.position[0])
        }
      }finally{server.close()}
    }
  }finally{rmSync(tmp,{recursive:true})}
  writeFileSync(join(out,'summary.json'),json(thermal?results.mechanics.comparison:Object.fromEntries(Object.entries(results).map(([name,row])=>
    [name,{x:row.clear.position[0],contact:row.impulse}]))),{flag:'wx'})
  return results
}

if(import.meta.main){
  const multi=process.argv[4]==='--mechanics'?'mechanics':process.argv[4]==='--folds'?'folds':process.argv[4]==='--multi'
  assert(process.argv.length===(multi?5:4),'node scripts/vehicles/playground-web.mjs PACKAGED_PROJECT NEW_DIRECTORY [--multi|--folds|--mechanics]')
  await playgroundWeb(resolve(process.argv[2]),resolve(process.argv[3]),multi)
}
