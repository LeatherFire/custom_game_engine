// R08 · Replace the main document only in a new test directory. Use the
// packaged player, ordinary button bindings and unmodified Rapier feedback.
import assert from 'node:assert/strict'
import {cpSync,readFileSync,writeFileSync,mkdirSync,rmSync} from 'node:fs'
import {resolve,join} from 'node:path'
import {serve} from '../projects/run.mjs'
import {chrome} from '../projects/browser.mjs'
import {bundle,writeBundle} from '../projects/build.mjs'

async function drive(page,url,out,rust,car) {
  const errors=[]
  page.on('pageerror',e=>errors.push(e.message))
  page.on('console',m=>{if (m.type()==='error') errors.push(m.text())})
  await page.setViewportSize({width:1152,height:720})
  await page.goto(url)
  await page.bringToFront()
  await page.waitForFunction(()=>document.querySelector('#status').hidden,null,{timeout:60000})
  await page.evaluate(async ({rust,car})=>{
    const {WebEngine}=await import(new URL(rust?'game.js':'luma.js',location.href).href)
    const method=rust?'tick_rust':'tick',original=WebEngine.prototype[method]
    window.steps=[]
    WebEngine.prototype[method]=function(...args){
      const result=original.apply(this,args)
      const data=JSON.parse(this.character_frame())
      const {speed,position,wheels,gear,rpm,damage}=Object.values(data.vehicles)[car==='kora'?1:0]
      steps.push({speed,position,gear,rpm,damage,contacts:wheels.filter(w=>w.contact).length})
      return result
    }
  },{rust,car})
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
export async function impactWeb(project,out){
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
      const args=['http://127.0.0.1:'+server.address().port+'/',out,rust,car].map(s=>JSON.stringify(s)).join(',')
      const raw=await chrome(run=>run('run-code','page=>('+drive.toString()+')(page,'+args+')'))
      const data=JSON.parse(decodeURIComponent(raw.match(/R08-(\S+?)-end/)[1]))
      writeFileSync(join(out,car+'.json'),JSON.stringify(data,null,2)+'\n',{flag:'wx'})
      const {first,stopped,reset,errors}=data
      assert.deepEqual(errors,[])
      assert.equal(first.damage.zone,'front')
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
if(import.meta.main) await impactWeb(resolve(process.argv[2]),resolve(process.argv[3]))
