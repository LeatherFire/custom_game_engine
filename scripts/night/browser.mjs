// Exercise the real WebGPU viewer. Only the test page receives synthetic
// pointer events. Its GPU resolves the cursor, scene script and frame order.
import {writeFileSync} from 'node:fs'
import {join} from 'node:path'
import {withChrome} from '../check-platform.mjs'
import {serve} from '../dev.mjs'
import {sidecars} from '../projects/resources.mjs'
import {route,fields} from './route.mjs'

async function interact(page,{origin,out,inputs,preload}){
  const errors=[]
  page.on('console',m=>{if(m.type()==='error')errors.push(m.text())})
  page.on('pageerror',m=>errors.push(String(m)))
  await page.setViewportSize({width:1920,height:1080})
  await page.addInitScript(()=>{
    const request=GPUAdapter.prototype.requestDevice
    GPUAdapter.prototype.requestDevice=async function(...args) {
      const device=await request.apply(this,args)
      globalThis.testQueue=device.queue
      return device
    }
  })
  await page.goto(origin+'/?capture=1&step=1&scene=night')
  await page.waitForSelector('body[data-capture-frame="32"]',{timeout:85000})
  await page.evaluate(async()=>{
    const c=document.querySelector('canvas'),d=document.body.dataset
    if(c.width!==1920||c.height!==1080||d.scene!=='night'||d.gi!=='hybrid'||
      d.glass!=='on'||d.profile!=='off'||d.reflections!=='local'||!globalThis.testQueue) {
      throw Error('Unexpected viewer configuration '+JSON.stringify(d))
    }
    const {WebEngine}=await import('/luma.js')
    const tick=WebEngine.prototype.tick
    WebEngine.prototype.tick=function(...args) {
      globalThis.testEngine=this
      return tick.apply(this,args)
    }
    const frame=globalThis.engineFrame
    globalThis.engineFrame=(...args)=>{
      const {keys,u,v,hit}=globalThis.testInput
      args[6]=keys
      if(u>=0){
        args[7]=u
        args[8]=v
        args[9]=1
        args[10]=hit
      }
      return frame(...args)
    }
    globalThis.advance=async([,steps,x,y,wheel,axis,keys,u,v])=>{
      const hit=u>=0?globalThis.testEngine.pick(u,v):undefined
      for(let i=0;i<steps;i++) {
        globalThis.testInput={keys,hit,u:i===0?u:-1,v:i===0?v:-1}
        const n=+document.body.dataset.captureFrame
        const detail=i===0?[x,y,wheel,axis]:[0,0,0,0]
        window.dispatchEvent(new CustomEvent('luma-step',{detail}))
        await new Promise(resolve=>requestAnimationFrame(resolve))
        await globalThis.testQueue.onSubmittedWorkDone()
        if(+document.body.dataset.captureFrame!==n+1)throw Error('Dropped WebGPU test step after frame '+n)
      }
      return hit??'-'
    }
  })
  const rows=[]
  for(const input of inputs) {
    const name=input[0]
    const hit=await page.evaluate(args=>globalThis.advance(args),input)
    if(name==='steady') {
      // General capture mode restarts a scene on late asset requests. Supply
      // exactly the three pending switch variants before replay, so the two
      // clocks match. The independent game also gets a cold-load test.
      await page.evaluate(async paths=>{
        for(const path of paths){
          const result=await fetch('/'+path)
          if(!result.ok)throw Error(path)
          globalThis.testEngine.provide_asset(path,new Uint8Array(await result.arrayBuffer()))
        }
      },preload)
    }
    rows.push(name+'\t'+hit)
    await page.screenshot({path:out+'/'+name+'.png'})
    if(errors.length)throw Error(errors.join('\n'))
  }
  return 'NIGHT_INPUT '+encodeURIComponent(rows.join('\n')+'\n')
}

export async function replayWeb(out){
  const preload=new Set()
  for(const id of ['ready','unlit','hold']){
    const path='assets/night/'+id+'.glb'
    preload.add(path)
    for(const dep of sidecars(path,path))preload.add(dep)
  }
  await withChrome(serve,async(run,origin)=>{
    const args={origin,out,inputs:route.map(fields),preload:[...preload]}
    const response=await run('run-code','page=>('+interact.toString()+')(page,'+JSON.stringify(args)+')')
    const match=/NIGHT_INPUT ([^"\s]+)/.exec(response)
    if(!match)throw Error(response.slice(0,700))
    writeFileSync(join(out,'hits.tsv'),decodeURIComponent(match[1]))
  })
}
