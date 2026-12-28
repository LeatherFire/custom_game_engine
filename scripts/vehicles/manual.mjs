// Exercise a designer change without modifying a signed or installed game.
import assert from 'node:assert/strict'
import {cpSync,copyFileSync,readFileSync,writeFileSync} from 'node:fs'
import {join} from 'node:path'
import {bundle,writeBundle} from '../projects/build.mjs'
import {serve} from '../projects/run.mjs'
import {chrome} from '../projects/browser.mjs'
import {json} from '../projects/project.mjs'
import {createCircuit} from './create.mjs'

async function drive(page,url,lang,out) {
  const errors=[]
  page.on('pageerror',e=>errors.push(String(e)))
  page.on('console',m=>{if(m.type()==='error')errors.push(m.text())})
  await page.setViewportSize({width:960,height:600})
  await page.goto(url)
  const snap=name=>page.screenshot({path:out+'-'+name+'.png'})
  try {
    await page.waitForFunction(()=>document.querySelector('#status').hidden,null,{timeout:35000})
    await page.evaluate(async lang=>{
      const {WebEngine}=await import(new URL(lang==='ts'?'luma.js':'game.js',location.href).href)
      const name=lang==='ts'?'tick':'tick_rust'
      const tick=WebEngine.prototype[name]
      const log=window.probe={gears:[],kms:0,reverse:0}
      WebEngine.prototype[name]=function(...args) {
        const v=tick.apply(this,args)
        const {gear,speed,shifting}=Object.values(JSON.parse(this.character_frame()).vehicles)[0]
        log.gear=gear
        log.speed=speed
        log.shift=shifting
        if(log.gears.at(-1)!==gear)log.gears.push(gear)
        log.kms=Math.max(log.kms,speed*3.6)
        log.reverse=Math.min(log.reverse,speed*3.6)
        return v
      }
    },lang)
    const until=async fn=>page.waitForFunction(fn,null,{timeout:10000})
    await until(()=>probe.gear===1)
    await page.keyboard.down('w')
    await until(()=>probe.speed>6)
    await page.mouse.click(885,42)
    await until(()=>probe.gear===2 && !probe.shift && probe.speed>10)
    await page.keyboard.up('w')
    await snap('second')
    await page.keyboard.down('s')
    await until(()=>Math.abs(probe.speed)<.15)
    await page.keyboard.up('s')
    for(const n of [1,0,-1]){
      await page.mouse.click(789,42)
      await page.waitForFunction(gear=>probe.gear===gear && !probe.shift,n,{timeout:5000})
    }
    await page.keyboard.down('w')
    await until(()=>probe.speed< -4)
    await page.keyboard.up('w')
    await snap('reverse')
    await page.mouse.click(898,555)
    await until(()=>probe.gear===1 && Math.abs(probe.speed)<.1)
    if(errors.length)throw Error(errors.join('\n'))
    return 'R03manual-'+encodeURIComponent(JSON.stringify(await page.evaluate(()=>window.probe)))+'-end'
  }catch(e){await snap('failure');throw Error(String(e)+' '+JSON.stringify(errors))}
}

export async function checkManual(root,out,lang){
  const work=createCircuit(root+'-manual',lang)
  const level='scenes/main.luma.scene.json'
  const doc=JSON.parse(readFileSync(join(work,level)))
  doc.nodes.find(n=>n.id==='coupe').vehicle.transmission.automatic=false
  writeFileSync(join(work,level),json(doc))
  const web=join(work,'test-web')
  cpSync(join(root,'dist/web'),web,{recursive:true})
  copyFileSync(join(work,level),join(web,level))
  if(lang==='ts')writeBundle(web,await bundle(work),'web')
  const server=await serve(web,0)
  try{
    const args=['http://127.0.0.1:'+server.address().port+'/',lang,out].map(x=>JSON.stringify(x)).join(',')
    const raw=await chrome(run=>run('run-code','page=>('+drive.toString()+')(page,'+args+')'))
    const data=raw.match(/R03manual-(\S+?)-end/)
    if(!data)throw Error(raw.slice(0,900))
    const info=JSON.parse(decodeURIComponent(data[1]))
    assert.deepEqual(info.gears,[1,2,1,0,-1,1])
    assert(info.kms>=36 && info.reverse< -14)
    writeFileSync(out+'.json',json(info))
    console.log(lang,'manual',info.gears)
  }finally{server.close()}
}
