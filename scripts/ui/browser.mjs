// Dağıtımın gerçek WebGPU oyuncusunu kullan. Yalnız test sayfasında mevcut
// WASM çağrılarının sonuçlarını say. Oyuncuya bir test özelliği ekleme.
import {readFileSync,writeFileSync} from 'node:fs'
import {join,resolve} from 'node:path'
import {chrome} from '../projects/browser.mjs'
import {serve} from '../projects/run.mjs'
import {sha} from '../diagnostics/compile.mjs'

async function play(page,url,lang,base) {
  const errors=[]
  page.on('pageerror',err=>errors.push(String(err)))
  page.on('console',m=>{if(m.type()==='error') errors.push(m.text())})
  await page.setViewportSize({width:960,height:600})
  await page.goto(url)
  await page.waitForFunction(()=>document.querySelector('#status').hidden &&
    performance.getEntriesByType('resource').some(r=>r.name.endsWith('/assets/paint.png')))
  const settings=await page.evaluate(async lang=>{
    const canvas=document.querySelector('canvas')
    const gpu=canvas.getContext('webgpu').getConfiguration()
    const {WebEngine}=await import(new URL(lang==='ts'?'luma.js':'game.js',location.href).href)
    const trace=window.testUi={paused:[], clicks:0, keys:[], packets:[], wrongTime:0}
    const name=lang==='ts'?'tick':'tick_rust'
    const tick=WebEngine.prototype[name]
    WebEngine.prototype[name]=function(...args) {
      const paused=this.ui_paused()
      if(paused && (name==='tick'?args[5]:args[0])!==0) trace.wrongTime++
      if(name==='tick') trace.packets.push(args[0].byteLength)
      else if(args[8] & 1) trace.clicks++
      const v=tick.apply(this,args)
      if(this.ui_paused()!==trace.paused.at(-1)) trace.paused.push(this.ui_paused())
      return v
    }
    const pick=WebEngine.prototype.pick
    WebEngine.prototype.pick=function(...args){trace.clicks++;return pick.apply(this,args)}
    const key=WebEngine.prototype.ui_key
    WebEngine.prototype.ui_key=function(...args){
      const used=key.apply(this,args)
      if(used) trace.keys.push(args[0])
      return used
    }
    return {chrome:navigator.userAgent.match(/Chrome\/[\d.]+/)?.[0],format:gpu.format,
      size:[canvas.width,canvas.height],scale:devicePixelRatio}
  },lang)
  const wait=frames=>page.evaluate(async frames=>{
    for(let i=0;i<frames;i++)await new Promise(requestAnimationFrame)
    await document.querySelector('canvas').getContext('webgpu').getConfiguration().device.queue.onSubmittedWorkDone()
  },frames)
  const show=async name=>{await wait(5);await page.screenshot({path:base+'-'+name+'.png'})}
  const key=async k=>{await page.keyboard.press(k);await wait(3)}
  await wait(26)
  await show('menu')
  await key('Tab')
  await key('Enter')
  // Ayarlar açıkken arka menünün Başla düğmesi devre dışı.
  await page.mouse.click(688,542)
  await wait(3)
  await key('Space')
  await key('Tab')
  await key('ArrowRight')
  await show('options')
  await page.mouse.move(426,346)
  await page.mouse.wheel(0,428)
  await wait(5)
  await show('list')
  await key('Escape')
  await page.mouse.click(685,542)
  await wait(5)
  await page.keyboard.down('d')
  await wait(28)
  await page.keyboard.up('d')
  await show('play')
  await page.mouse.click(828,143)
  await wait(6)
  await page.keyboard.down('w')
  await wait(8)
  await key('Escape')
  await page.keyboard.up('w')
  await wait(6)
  await key('Escape')
  await page.setViewportSize({width:320,height:580})
  await show('narrow')
  const trace=await page.evaluate(()=>window.testUi)
  if(JSON.stringify(trace.paused)!=='[true,false,true,false,true]' || trace.clicks || trace.wrongTime || errors.length) {
    throw Error(JSON.stringify({trace,errors}))
  }
  return 'UI02-'+encodeURIComponent(JSON.stringify({...settings,errors,keys:trace.keys,
    paused:trace.paused,passThrough:trace.clicks,nonzeroPausedDt:trace.wrongTime,
    tsEmptyPackets:trace.packets.filter(n=>n===0).length}))+'-end'
}

export async function verify(work) {
  for (const lang of ['ts','rust']) {
    const dir=join(work,lang==='ts'?'TS':'Rust','dist/web')
    const base=join(work,'proof',lang+'-web')
    const server=await serve(dir)
    const url='http://127.0.0.1:'+server.address().port+'/'
    try {
      const args=[url,lang,base].map(x=>JSON.stringify(x)).join(',')
      const response=await chrome(run=>run('run-code','page=>('+play.toString()+')(page,'+args+')'))
      const encoded=response.match(/UI02-(\S+?)-end/)
      if(!encoded) throw Error(response.slice(0,650))
      const data=JSON.parse(decodeURIComponent(encoded[1]))
      data.images={}
      for(const screen of ['menu','options','list','play','narrow']) data.images[screen]=sha(readFileSync(base+'-'+screen+'.png'))
      writeFileSync(base+'.json',JSON.stringify(data,null,2)+'\n')
      console.log(lang,data.chrome,data.format,data.paused)
    } finally {server.close()}
  }
}
if(import.meta.main) await verify(resolve(process.argv[2]))
