// R08 · Replace the main document only in a new test directory. Use the
// packaged player, ordinary button bindings and unmodified Rapier feedback.
import assert from 'node:assert/strict'
import {cpSync,readFileSync,writeFileSync,mkdirSync,rmSync} from 'node:fs'
import {resolve,join} from 'node:path'
import {serve} from '../projects/run.mjs'
import {chrome} from '../projects/browser.mjs'
import {bundle,writeBundle} from '../projects/build.mjs'

async function drive(page,url,out,rust,car,wheel) {
  const errors=[]
  page.on('pageerror',e=>errors.push(e.message))
  page.on('console',m=>{if (m.type()==='error') errors.push(m.text())})
  await page.setViewportSize({width:1152,height:720})
  await page.goto(url)
  await page.bringToFront()
  await page.waitForFunction(()=>document.querySelector('#status').hidden,null,{timeout:60000})
  await page.evaluate(async ({rust,car,wheel})=>{
    const {WebEngine}=await import(new URL(rust?'game.js':'luma.js',location.href).href)
    const method=rust?'tick_rust':'tick',original=WebEngine.prototype[method]
    window.steps=[]
    let gas=false
    WebEngine.prototype[method]=function(...args){
      const result=original.apply(this,args)
      const data=JSON.parse(this.character_frame())
      const {speed,position,wheels,gear,rpm,damage}=Object.values(data.vehicles)[car==='kora'?1:0]
      const step={speed,position,gear,rpm,damage,contacts:wheels.filter(w=>w.contact).length}
      if(wheel){
        step.wheels=wheels.map(({contact,center,compression,steer,angle,angularSpeed,load,grip,pressure,rimDamage,toeOffset})=>
          ({contact,center,compression,steer,angle,angularSpeed,load,grip,pressure,rimDamage,toeOffset}))
        // Close the throttle between actual game updates. A round trip to
        // Playwright per key transition overshoots the target on fast cars.
        if(window.cruise){
          const next=!damage.hits && speed<13.9
          if(next!==gas){
            dispatchEvent(new KeyboardEvent(next?'keydown':'keyup',{code:'KeyW',key:'w',cancelable:true}))
            gas=next
          }
          if(damage.hits)window.cruise=false
        }
      }
      steps.push(step)
      return result
    }
  },{rust,car,wheel})
  const sample=()=>page.evaluate(()=>steps.at(-1))
  const snap=name=>page.screenshot({path:out+'/'+car+'-'+name+'.png'})
  // The chase view looks at the tail. Check the actual windscreen from
  // the driver's seat as well, using the project's normal camera action.
  async function cabin(stage) {
    if(car!=='regent')return
    const frame=await page.evaluate(()=>steps.length)
    await page.keyboard.press('c')
    await page.waitForFunction(n=>steps.length>n+22,frame,{timeout:20000})
    await snap('cabin-'+stage)
  }
  await page.waitForFunction(()=>steps.length>=12)
  if(car==='kora')await page.keyboard.press('v')
  await page.keyboard.down('w')
  try {
    await page.waitForFunction(()=>steps.at(-1).speed>4)
    if(wheel){
      const wait=async count=>{
        const end=await page.evaluate(n=>steps.length+n,count)
        await page.waitForFunction(n=>steps.length>=n,end,{timeout:20000})
      }
      // Roll clear of the second parked vehicle before looking across the
      // lane. Camera 4 on the circuit targets the *rear* wheel. Instead orbit
      // the exterior shot to frame the front and rear on the same side.
      await page.waitForFunction(()=>steps.at(-1).position[2]<-5)
      await page.keyboard.up('w')
      await page.keyboard.down('ArrowLeft')
      await page.waitForFunction(()=>Math.abs(steps.at(-1).speed)<.15)
      const sedan=car==='regent'
      for(let i=1;i<(sedan?3:5);i++){
        await page.keyboard.press('c')
        await wait(3)
      }
      const scale=await page.evaluate(()=>devicePixelRatio)
      const dx=320*(1.5*Math.PI-(sedan?2.51:2.46))
      await page.mouse.move(170,370)
      await page.mouse.down()
      await page.mouse.move(170+dx/scale,370-70/scale,{steps:10})
      await page.mouse.up()
      if(sedan)await page.mouse.wheel(0,-150)
      await wait(20)
      const before=await sample()
      await snap('before')
      await page.keyboard.up('ArrowLeft')
      await page.evaluate(()=>{window.cruise=true})
      await page.waitForFunction(()=>steps.at(-1).damage?.hits>0,null,{timeout:50000})
      const [approach,first]=await page.evaluate(()=>{
        const hit=steps.findIndex(s=>s.damage.hits)
        return [steps[hit-1],steps[hit]]
      })
      await wait(80)
      const stopped=await sample()
      await snap('hit')
      // A loose hood may land upright between the camera and the tyre.
      // Keep the original shot and orbit to the opposite side as well.
      if(sedan){
        await page.mouse.move(1080,370)
        await page.mouse.down()
        await page.mouse.move(1080-320*Math.PI/scale,370,{steps:14})
        await page.mouse.up()
        await wait(24)
        await snap('opposite')
      }
      await page.keyboard.press('r')
      await page.waitForFunction(()=>!steps.at(-1).damage.hits&&steps.at(-1).position[2]>2)
      await page.keyboard.down('w')
      await page.waitForFunction(()=>steps.at(-1).speed>2 && steps.at(-1).contacts===4)
      await page.keyboard.up('w')
      const reset=await sample()
      await snap('reset')
      return 'R11-'+encodeURIComponent(JSON.stringify({car,before,approach,first,stopped,reset,errors}))+'-end'
    }
    await page.waitForFunction(()=>steps.at(-1).damage?.exploded,null,{timeout:45000})
    const first=await sample()
    await snap('hit')
    const index=await page.evaluate(()=>steps.length)
    await page.waitForFunction(n=>steps.length>n+68,index,{timeout:20000})
    const stopped=await sample()
    await snap('smoke')
    await page.keyboard.up('w')
    await cabin('broken')
    await page.keyboard.press('r')
    await page.waitForFunction(()=>!steps.at(-1).damage.hits&&steps.at(-1).position[2]>2)
    await page.keyboard.down('w')
    await page.waitForFunction(()=>steps.at(-1).speed>2)
    await page.keyboard.up('w')
    const reset=await sample()
    await snap('reset')
    await cabin('reset')
    return 'R08-'+encodeURIComponent(JSON.stringify({car,first,stopped,reset,errors}))+'-end'
  }catch(e){
    await snap('error')
    throw Error(String(e)+' '+JSON.stringify(errors)+' '+JSON.stringify(await sample()))
  }
}
export async function impactWeb(project,out,wheel=false){
  const rust=JSON.parse(readFileSync(join(project,'Game.json'))).language==='rust'
  const impact='scenes/impact.luma.scene.json'
  const cars=JSON.parse(readFileSync(join(project,impact))).nodes.filter(n=>n.vehicle).map(n=>n.id)
  mkdirSync(out)
  const test=join(out,'test')
  const web=join(test,'dist/web')
  cpSync(join(project,'dist/web'),web,{recursive:true})
  const main='scenes/main.luma.scene.json'
  cpSync(join(project,impact),join(web,main))
  if (!rust){
    for(const f of ['Game.json','scenes','tsconfig.json','src','assets'])cpSync(join(project,f),join(test,f),{recursive:true})
    const config=JSON.parse(readFileSync(join(test,'tsconfig.json')))
    config.compilerOptions.paths.luma=config.compilerOptions.paths.luma.map(file=>resolve(project,file))
    writeFileSync(join(test,'tsconfig.json'),JSON.stringify(config))
    cpSync(join(project,impact),join(test,main))
    writeBundle(web,await bundle(test),'web')
  }
  const server=await serve(web,0)
  try{
    for(const car of cars){
      const args=['http://127.0.0.1:'+server.address().port+'/',out,rust,car,wheel].map(s=>JSON.stringify(s)).join(',')
      const raw=await chrome(run=>run('run-code','page=>('+drive.toString()+')(page,'+args+')'))
      const match=raw.match(wheel?/R11-(\S+?)-end/:/R08-(\S+?)-end/)
      assert(match,raw.slice(0,800))
      const data=JSON.parse(decodeURIComponent(match[1]))
      writeFileSync(join(out,car+'.json'),JSON.stringify(data,null,2)+'\n',{flag:'wx'})
      const {first,stopped,reset,errors}=data
      assert.deepEqual(errors,[])
      assert.equal(first.damage.zone,'front')
      if(wheel){
        assert(Math.abs(data.approach.speed-13.9)<1 && data.approach.damage.hits===0)
        assert.equal(first.damage.hits,1)
        // The chassis can tap the barrier again after pitching forward.
        // Keep that sample and require both wheels to remain mounted.
        if(stopped.damage.hits!==1){
          assert.equal(stopped.damage.hits,2)
          assert(stopped.damage.lastImpactMps<5 && stopped.damage.amount>first.damage.amount)
          assert.deepEqual(stopped.damage.detachedPanels,first.damage.detachedPanels)
        }
        assert(!stopped.damage.disabled && !stopped.damage.exploded)
        assert.equal(stopped.damage.detachedWheels.length,0)
        assert(stopped.contacts===4 && Math.abs(stopped.speed)<2)
        for(const clean of [data.before,reset]){
          assert(clean.contacts===4 && clean.damage.amount===0)
          assert(clean.wheels.every(w=>w.pressure===1 && w.rimDamage===0 && w.toeOffset===0))
        }
        assert(reset.speed>2 && reset.rpm>0)
        assert(stopped.wheels.slice(0,2).some(w=>w.pressure<1 && w.rimDamage>0 && Math.abs(w.toeOffset)>0))
        assert(stopped.wheels.slice(2).every(w=>w.pressure===1 && w.rimDamage===0 && w.toeOffset===0))
        console.log(rust?'Rust':'TypeScript','· WebGPU',car,data.approach.speed,'m/s',stopped.wheels.map(w=>w.pressure))
        continue
      }
      assert(first.damage.lastImpactMps>20)
      assert(first.damage.detachedWheels.length>0)
      if(car==='regent')assert(first.damage.detachedPanels.includes('hood'))
      assert(stopped.damage.exploded && stopped.damage.smoking && stopped.damage.disabled)
      assert(stopped.rpm===0 && Math.abs(stopped.speed)<2)
      assert(reset.speed>2 && reset.rpm>0 && reset.damage.amount===0 && reset.contacts===4)
      assert.deepEqual(reset.damage.detachedWheels,[])
      assert.deepEqual(reset.damage.detachedPanels,[])
      console.log(rust?'Rust':'TypeScript','· WebGPU',car,first.damage.lastImpactMps,'m/s')
    }
  }finally{server.close(); rmSync(test,{recursive:true})}
}
if(import.meta.main) await impactWeb(resolve(process.argv[2]),resolve(process.argv[3]),process.argv[4]==='--wheel')
