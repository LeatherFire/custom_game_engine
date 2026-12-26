// Standart WebGPU dağıtımını Playwright ile sür. Gözlem yalnız test sayfasında yapılır.
import {mkdirSync,writeFileSync} from 'node:fs'
import {join,resolve} from 'node:path'
import {chrome} from '../projects/browser.mjs'
import {serve} from '../projects/run.mjs'

async function play(page, url, base, part, photos) {
  const check = (ok,context) => { if (!ok) throw Error(JSON.stringify(context)) }
  const read = () => page.evaluate(()=>window.walk.report())
  const wait = n => page.evaluate(async n=>{
    for(let i=0;i<n;i++) await new Promise(requestAnimationFrame)
  },n)
  const key = async k=>{await page.keyboard.press(k); await wait(4)}
  async function show(id) {
    if (!photos) return
    await wait(3)
    await page.evaluate(()=>document.querySelector('canvas').getContext('webgpu').getConfiguration().device.queue.onSubmittedWorkDone())
    await page.screenshot({path:base+'-'+id+'.png'})
  }
  async function watch() {
    await page.waitForFunction(()=>document.querySelector('#status').hidden &&
      performance.getEntriesByType('resource').some(r=>r.name.endsWith('pine-mark.glb')))
    await page.evaluate(async ()=>{
      const {WebEngine}=await import(new URL('luma.js',location.href).href)
      const tick=WebEngine.prototype.tick, canvas=document.querySelector('canvas')
      const slot='luma.save.v1.'+document.documentElement.dataset.gameId
      let e, previous, last, paused, pose
      const stats={frames:0, active:0, metres:0, steps:0, drops:0, maxGapMs:0, saves:0, clears:0, errors:[],
        chrome:navigator.userAgent.match(/Chrome\/[\d.]+/)?.[0],
        format:canvas.getContext('webgpu').getConfiguration().format,size:[canvas.width,canvas.height]}
      const start=performance.now()
      window.addEventListener('error',ev=>stats.errors.push(ev.message))
      window.addEventListener('unhandledrejection',ev=>stats.errors.push(String(ev.reason)))
      const log=console.error
      console.error=(...a)=>{stats.errors.push(String(a[0]));log.apply(console,a)}
      WebEngine.prototype.tick=function(...args) {
        const packet=args[0], dt=args[5]
        for(let i=0;i<packet.length;) {
          const op=packet[i], size=packet[i+15]
          if(op===11) stats.steps++
          if(op===40) size ? stats.saves++ : stats.clears++
          i+=16+size+((op&16)?(op===22?6:3):0)
        }
        const now=performance.now()
        if(last!==undefined) stats.maxGapMs=Math.max(stats.maxGapMs,now-last)
        last=now
        const result=tick.apply(this,args)
        e=this
        paused=e.ui_paused()
        pose=JSON.parse(e.character_frame())
        if(!pose[4] && dt>0 && pose[3]>0) stats.drops++
        if(previous && pose[3]>=previous[3]) stats.metres+=pose[3]-previous[3]
        previous=pose
        stats.frames++
        if(!paused) stats.active+=dt
        return result
      }
      window.walk={
        slot,
        report:()=>({...stats,wall:(performance.now()-start)/1000,pose,paused,modal:e.ui_modal(),
          stored:localStorage.getItem(slot),ready:document.querySelector('#status').hidden}),
        sign(name) {
          const side=name==='Dalga'?-1:1
          for(const y of [.4,.35,.45,.3,.5,.55,.6,.65,.25,.7]) for(let i=1;i<=16;i++){
            const x=.5+side*(.15+(i%2?1:-1)*Math.floor(i/2)*.02)
            const hit=e.pick(x,y)
            if(hit?.endsWith(':'+name)) return [x*canvas.clientWidth,y*canvas.clientHeight]
          }
        },
      }
    })
    await wait(24)
  }
  async function move(k,target) {
    const i=k==='w'||k==='s'?2:0, dir=k==='w'||k==='a'?-1:1
    await page.keyboard.down(k)
    try {
      await page.waitForFunction(([i,dir,target])=>
        dir*(window.walk.report().pose[i]-target)>=0,[i,dir,target],{timeout:18000})
    } catch {
      await page.screenshot({path:base+'-stuck.png'})
      throw Error(k+' → '+target+' '+JSON.stringify(await read()))
    } finally { await page.keyboard.up(k) }
    await wait(9)
    const pose=(await read()).pose
    check(Math.abs(pose[i]-target)<.85 && pose[4],{k,target,pose})
  }
  async function click(name,stop) {
    const point=await page.evaluate(name=>window.walk.sign(name),name)
    if(!point) {
      await page.screenshot({path:base+'-miss.png'})
      throw Error(name+' '+JSON.stringify(await read()))
    }
    await page.mouse.click(...point)
    await wait(5)
    const trace=await read()
    check((JSON.parse(trace.stored)?.stop ?? 0)===stop, {name,point,trace})
  }
  if(part==='open') {
    await page.setViewportSize({width:1280,height:800})
    await page.goto(url)
    await watch()
    const title=await read()
    check(title.paused && !title.stored && Math.abs(title.pose[2]-25)<1e-6,title)
    await show('menu')
    await key('Tab')
    await key('Enter')
    await page.setViewportSize({width:360,height:640})
    await show('english')
    await key('Enter')
    await key('Shift+Tab')
    await key('Enter')
    await show('narrow')
    await page.setViewportSize({width:1280,height:800})
    await wait(8)
    const playing=await read()
    check(!playing.paused && !playing.modal,playing)
    await click('Çam',0)
    await show('far')
    await key('Escape')
    await page.keyboard.down('w')
    await wait(8)
    await page.keyboard.up('w')
    const pause=await read()
    check(pause.paused && pause.pose[3]===0,pause)
    await show('pause')
    await key('Escape')
    await page.keyboard.down('s')
    await page.waitForFunction(()=>window.walk.report().pose[2]>27.2,undefined,{timeout:8000})
    await wait(15)
    const edge=await read()
    await wait(34)
    await page.keyboard.up('s')
    const stopped=await read()
    check(stopped.pose[2]<28 && Math.abs(stopped.pose[3]-edge.pose[3])<.003 && stopped.steps===edge.steps,{edge,stopped})
    await show('wall')
    await move('w',25.12)
  } else if(part==='pine') {
    await move('w',16.75)
    await show('pine')
    await click('Çam',1)
    await show('checked')
  } else if(part==='reload') {
    await page.reload()
    await watch()
    const load=await read()
    check(load.paused && Math.abs(load.pose[2]-17)<1e-6 && load.pose[3]===0 && JSON.parse(load.stored).stop===1,load)
    await show('load')
    await key('Enter')
  } else if(part==='wave') {
    await move('a',-7.8)
    await move('w',4.65)
    await show('wave')
    await click('Dalga',2)
  } else if(part==='sun') {
    await move('d',1.8)
    await move('w',-4.1)
    await show('sun')
    await click('Güneş',3)
    if(photos) {
      const start=(await read()).active
      await page.waitForFunction(start=>window.walk.report().active-start>1.2,start,{timeout:4000})
      await show('salute')
    }
    await page.waitForFunction(()=>window.walk.report().paused,undefined,{timeout:10000})
    await show('finish')
  } else if(part==='reset') {
    await key('Enter')
    await show('confirm')
    if(photos){
      await key('Escape')
      check(JSON.parse((await read()).stored).stop===3,await read())
      await key('Enter')
    }
    await key('Tab')
    await key('Enter')
    const restart=await read()
    check(!restart.stored && !restart.paused && restart.pose[3]===0 && Math.abs(restart.pose[2]-25)<1e-6,restart)
  } else if(part==='invalid') {
    await page.evaluate(()=>localStorage.setItem(window.walk.slot,'{bad'))
    await page.reload()
    await watch()
    await show('invalid')
    await key('Enter')
    await move('w',16.75)
    await key('Shift+Tab')
    await key('Enter')
    const corrupt=await read()
    check(corrupt.stored==='{bad' && !corrupt.paused && corrupt.saves===0,corrupt)
    await show('protected')
  } else if(part==='quota') {
    await page.evaluate(()=>localStorage.setItem(window.walk.slot,'{"version":1,"stop":2,"english":true}'))
    await page.reload()
    await watch()
    await page.evaluate(()=>{Storage.prototype.setItem=()=>{throw new DOMException('Test','QuotaExceededError')}})
    await key('Enter')
    await move('d',1.8)
    await move('w',-4.1)
    await click('Güneş',2)
    await page.waitForFunction(()=>window.walk.report().paused,undefined,{timeout:10000})
    const full=await read()
    check(full.saves===1 && JSON.parse(full.stored).stop===2,full)
    await show('quota')
  } else throw Error(part)
  const result=await read()
  check(result.ready && !result.errors.length,result)
  return 'U05-'+encodeURIComponent(JSON.stringify(result))+'-end'
}

export async function browser(dir,out,seconds=0) {
  mkdirSync(out,{recursive:true})
  const base=join(out,'web')
  const server=await serve(dir)
  const url='http://127.0.0.1:'+server.address().port+'/'
  const trace=[]
  try {
    await chrome(async run=>{
      async function phase(part,photos=true) {
        const args=[url,base,part,photos].map(v=>JSON.stringify(v)).join(',')
        const text=await run('run-code','page=>('+play.toString()+')(page,'+args+')')
        const encoded=text.match(/U05-(\S+?)-end/)
        if(!encoded) throw Error(text.slice(0,880))
        const data=JSON.parse(decodeURIComponent(encoded[1]))
        trace.push({part,...data})
        writeFileSync(base+'.json',JSON.stringify(trace,null,2)+'\n')
        console.log('WebGPU',part,data.pose.slice(0,4).map(v=>v.toFixed(2)).join(' '),data.steps,Math.floor(data.active)+' s')
        return data
      }
      await phase('open')
      await phase('pine')
      await phase('reload')
      await phase('wave')
      await phase('sun')
      let result=await phase('reset')
      while(result.active<seconds) {
        for(const part of ['pine','wave','sun','reset']) result=await phase(part,false)
      }
      await phase('invalid')
      await phase('quota')
    })
  } finally { server.close() }
}
if(import.meta.main) await browser(resolve(process.argv[2]),resolve(process.argv[3]),Number(process.argv[4]||0))
