// Like test:platform, use a real Chrome WebGPU canvas held at frame 32.
// The queue observer lives only in this test page. No benchmark in the game.
import assert from 'node:assert/strict'
import {writeFileSync} from 'node:fs'
import {join} from 'node:path'
import {withChrome} from '../check-platform.mjs'
import {serve} from '../dev.mjs'
import {count} from './inspect.mjs'

async function capture(page,{origin,name,out,count,lights,label,plain}){
  const errors=[]
  const failure=m=>{if(m.type()==='error')errors.push(m.text())}
  const fail=e=>errors.push(String(e))
  page.on('console',failure)
  page.on('pageerror',fail)
  try{
    await page.setViewportSize({width:1920,height:1080})
    await page.addInitScript(()=>{
      if(!globalThis.GPUAdapter||globalThis.lumaObserve)return
      globalThis.lumaObserve=true
      const skip=new URLSearchParams(location.search).get('plain')
      if(skip)Object.defineProperty(globalThis,'engineFrame',{configurable:true,set(frame){
        // Capture restarts the scene after each round of asset discovery.
        // Apply exactly the same change to every setup packet, never to ticks.
        Object.defineProperty(globalThis,'engineFrame',{writable:true,configurable:true,value:(...args)=>{
          const packet=frame(...args)
          if(!packet.length||packet[0]!==0)return packet
          const base=packet.slice()
          for(const at of skip.split(',').map(Number)){
            if(![41,42].includes(base[at]&~16))throw Error('Expected shadow command at '+at)
            base[at]-=8
          }
          globalThis.skipped=skip
          globalThis.shadowSetups=(globalThis.shadowSetups??0)+1
          return base
        }})
      }})
      const request=GPUAdapter.prototype.requestDevice
      GPUAdapter.prototype.requestDevice=async function(...options){
        const device=await request.apply(this,options)
        globalThis.testQueue=device.queue
        globalThis.testAdapter=this.info?.architecture
        return device
      }
    })
    await page.goto(origin+'/?capture=1&step=1&scene='+name+(plain.length?'&plain='+plain.join(','):''))
    await page.waitForSelector('body[data-capture-frame="32"]',{timeout:45000})
    const meta=await page.evaluate(name=>{
      const c=document.querySelector('canvas')
      const d=document.body.dataset
      const expected={ready:'true',scene:name,gi:'hybrid',reflections:'local',sky:'dynamic',
        profile:'off',glass:'on',wind:'on',water:'on',fog:'volume',lod:'on',staticLod:'on',
        occlusion:'on',impostors:'on',dof:'off'}
      if(!globalThis.testQueue||c.width!==1920||c.height!==1080||devicePixelRatio!==1||
        Object.entries(expected).some(([k,v])=>d[k]!==v))throw Error('Unexpected settings '+JSON.stringify(d))
      return {chrome:navigator.userAgent.match(/Chrome\/[\d.]+/)?.[0],architecture:globalThis.testAdapter}
    },name)
    if((await page.evaluate(()=>globalThis.skipped??''))!==plain.join(','))throw Error('Unpaired shadow test')
    if(plain.length&&!(await page.evaluate(()=>globalThis.shadowSetups>=2)))throw Error('Missing post-load setup')
    const snap=suffix=>page.screenshot({path:out+'/web-'+label+suffix+'.png'})
    await snap('')
    const timings=await page.evaluate(async({count,lights})=>{
      const queue=globalThis.testQueue
      await queue.onSubmittedWorkDone()
      const times=[]
      for(let i=0;i<count+(lights.length?32:0);i++){
        if(i===count){
          const frame=globalThis.engineFrame
          globalThis.engineFrame=(...args)=>{
            globalThis.engineFrame=frame
            const base=frame(...args)
            const next=new Float32Array(base.length+lights.length*16)
            next.set(base)
            for(const [j,id] of lights.entries())next.set([35,id],base.length+j*16)
            return next
          }
        }
        const ms=await new Promise((resolve,reject)=>{
          const raf=window.requestAnimationFrame
          let scheduled=false
          window.requestAnimationFrame=render=>{
            scheduled=true
            return raf.call(window,now=>{
              const begin=performance.now()
              render(now)
              queue.onSubmittedWorkDone().then(()=>resolve(performance.now()-begin),reject)
            })
          }
          try {
            window.dispatchEvent(new CustomEvent('luma-step',{detail:[0,0,0,0]}))
          } finally {window.requestAnimationFrame=raf}
          if(!scheduled)reject(Error('Step not accepted'))
        })
        if(+document.body.dataset.captureFrame!==33+i)throw Error('Unexpected simulation step')
        if(i<count)times.push(+ms.toFixed(4))
      }
      return times
    },{count,lights})
    if(lights.length)await snap('-off')
    if(errors.length)throw Error(errors.join('\n'))
    return 'I01_RESULT '+encodeURIComponent(JSON.stringify({meta,timings}))
  }finally{
    page.off('console',failure)
    page.off('pageerror',fail)
  }
}
export async function browser(out,views){
  const rows=['scene\tframe\tms']
  let web
  await withChrome(serve,async(run,origin)=>{
    for(const {name,lights,label=name,plain=[]} of views){
      const args={name,out,origin,lights,count,label,plain}
      const result=await run('run-code','page=>('+capture.toString()+')(page,'+JSON.stringify(args)+')')
      const match=/I01_RESULT (%7B[\w%.-]+)/.exec(result)
      if(!match)throw Error(result.slice(0,700))
      const {meta,timings}=JSON.parse(decodeURIComponent(match[1]))
      assert.equal(timings.length,count)
      web??=meta
      assert.deepEqual(web,meta)
      for(const [i,v] of timings.entries())rows.push([label,i+33,v].join('\t'))
      console.log('WebGPU ·',label,timings.length,meta)
    }
  })
  writeFileSync(join(out,'web.tsv'),rows.join('\n')+'\n')
  return web
}
