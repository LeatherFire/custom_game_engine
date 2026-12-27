// Gerçek önizlemenin menüsü ve beş WebGPU dağıtımı. Teste özel modülü oyuncuya katma.
import assert from 'node:assert/strict'
import {spawn} from 'node:child_process'
import {once} from 'node:events'
import {join} from 'node:path'
import {createInterface} from 'node:readline'
import {chrome} from '../projects/browser.mjs'

async function visit(page,url,out,part) {
  const check=(ok,message)=>{if(!ok)throw Error(message)}
  const errors=[],requests=[]
  const error=e=>errors.push(String(e))
  const log=msg=>{if(msg.type()==='error') error(msg.text())}
  const record=r=>{
    // Web oyuncusu, bu sunucudan gelen TS oyununu bellekte bir modül olarak açar.
    const localScript=['ts','shore','rooms'].includes(part) && r.url().startsWith('blob:'+url)
    if(!r.ok() || (!r.url().startsWith(url) && !localScript)) error(r.status()+' '+r.url())
    else if(!localScript) requests.push(r.url().slice(url.length))
  }
  page.on('pageerror',error)
  page.on('console',log)
  page.on('response',record)
  const shot=name=>page.screenshot({path:out+'/'+name+'.png',fullPage:true})
  const result={part}
  try {
    if(part==='unavailable') {
      await page.addInitScript(()=>Object.defineProperty(navigator,'gpu',{value:undefined}))
    }
    const desktop={width:1440,height:900}
    await page.setViewportSize(desktop)
    await page.goto(url)
    await page.locator('nav [lang=tr]').click()
    if(part==='gallery') {
      result.views=[]
      for(const [width,height,lang] of [[1440,900,'tr'],[1440,900,'en'],[900,780,'en'],[390,844,'tr'],[320,640,'en']]){
        await page.setViewportSize({width,height})
        await page.locator('nav [lang='+lang+']').click()
        await page.reload()
        const state=await page.evaluate(async()=>{
          await document.fonts.ready
          await Promise.all([...document.images].map(img=>img.decode()))
          return {lang:document.documentElement.lang,width:innerWidth,height:innerHeight,
            links:[...document.querySelectorAll('main a[href$="index.html"]')].map(a=>a.getAttribute('href')),
            title:document.querySelector('h1').innerText.trim(),overflow:document.documentElement.scrollWidth-innerWidth,
            warning:!document.querySelector('#warning').hidden}
        })
        check(state.lang===lang && !state.warning && state.overflow===0 && state.links.length===5 &&
          state.title===(lang==='tr'?'Kıyı Nöbeti':'Shore Watch'),JSON.stringify(state))
        result.views.push(state)
        await shot('gallery-'+lang+'-'+width)
      }
    } else if(part==='unavailable') {
      const disabled=await page.locator('main a[aria-disabled=true]:not([href])').count()
      check(disabled===5 && await page.locator('#warning').isVisible(),'WebGPU uyarısı eksik')
      result.disabled=disabled
      await shot('no-gpu')
    } else {
      await page.setViewportSize({width:1120,height:700})
      await page.locator('a[href="'+part+'/index.html"]').click()
      await page.waitForFunction(()=>document.querySelector('#status')?.hidden)
      const wait=ms=>page.evaluate(async ms=>{
        const deadline=performance.now()+ms
        do{await new Promise(requestAnimationFrame)}while(performance.now()<deadline)
        const canvas=document.querySelector('canvas')
        const gpu=canvas.getContext('webgpu').getConfiguration()
        await gpu.device.queue.onSubmittedWorkDone()
        return {title:document.title,width:canvas.width,height:canvas.height,format:gpu.format,
          chrome:navigator.userAgent.match(/Chrome\/[\d.]+/)?.[0]}
      },ms)
      const rooms=part==='rooms'||part==='roomsRust'
      if(part==='shore'||part==='rooms') await page.waitForFunction(()=>document.body.dataset.ready==='true')
      const loaded=name=>page.waitForFunction(name=>performance.getEntriesByType('resource').some(r=>
        r.name.endsWith('/assets/interiors/'+name+'.glb')),name)
      if(rooms)await loaded('garden-room')
      Object.assign(result,await wait(rooms?3150:550))
      await shot(part+'-start')
      if(rooms){
        // Centres of the two buttons as measured in the 304px bottom-left HUD.
        await page.mouse.click(239,700-82) // English
        await wait(260)
        await page.mouse.click(97,700-186) // Switch room
        await loaded('listening-room')
        await wait(3150)
        result.rooms=['garden-room','listening-room']
      }else{
        if(part==='shore') {
          await page.keyboard.press('Enter')
          await wait(300)
        }
        const key=part==='shore'?'w':'d'
        await page.keyboard.down(key)
        await wait(part==='shore'?2400:650)
        await page.keyboard.up(key)
        await wait(220)
      }
      await shot(part+'-move')
      check(requests.some(p=>p.startsWith(part+'/') && p.endsWith('.wasm')),'WASM isteği eksik')
    }
    check(!errors.length,errors.join('\n'))
    return 'J07-'+encodeURIComponent(JSON.stringify({...result,requests:requests.length,errors}))+'-end'
  } finally {
    page.off('pageerror',error)
    page.off('console',log)
    page.off('response',record)
  }
}

export async function web(root,out,parts=['gallery','shore','rooms','roomsRust','ts','rust','unavailable']){
  const server=spawn(process.execPath,['start.mjs','--port','0'],{cwd:root,stdio:['ignore','pipe','inherit']})
  const closed=once(server,'exit')
  try {
    const lines=createInterface({input:server.stdout})[Symbol.asyncIterator]()
    const {value}=await lines.next()
    const url=value?.match(/http:\/\/127\.0\.0\.1:\d+\//)?.[0]
    assert(url,'Önizleme sunucusu açılamadı.')
    for(const path of ['Engine/LICENSE','VERSION.json','start.mjs','Games/a','%2E%2E%2FEngine%2FLICENSE']){
      assert.equal((await fetch(url+path)).status,404,path)
    }
    const results={}
    await chrome(async run=>{
      for(const part of parts){
        const args=[url,out,part].map(a=>JSON.stringify(a)).join(',')
        const response=await run('run-code','page=>('+visit.toString()+')(page,'+args+')')
        const encoded=response.match(/J07-(\S+?)-end/)
        if(!encoded) throw Error(response.slice(0,880))
        results[part]=JSON.parse(decodeURIComponent(encoded[1]))
        console.log('Web · '+part+' · '+results[part].requests)
      }
    })
    return results
  } finally {
    server.kill('SIGTERM')
    await closed
  }
}
