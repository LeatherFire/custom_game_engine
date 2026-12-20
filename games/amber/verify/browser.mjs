// Metal deneyi sonrasında aynı tuş kaydını gerçek Chrome WebGPU'da oynat.
import {execFile} from 'node:child_process'
import {promisify} from 'node:util'
import {once} from 'node:events'
import {createServer} from 'node:http'
import {readFileSync, writeFileSync} from 'node:fs'
import {resolve, join, extname} from 'node:path'
import {fileURLToPath} from 'node:url'
const out = resolve(process.argv[2])
const web = fileURLToPath(new URL('../dist/web/', import.meta.url))
const types = {'.html':'text/html; charset=utf-8','.wasm':'application/wasm','.js':'text/javascript','.png':'image/png','.wav':'audio/wav'}
const server = createServer((req,res) => {
  if (req.url === '/') {
    res.setHeader('Content-Type','text/html')
    res.end('<!doctype html><link rel="icon" href="data:,"><style>body{margin:0}</style><canvas width="640" height="360"></canvas>')
    return
  }
  const path = req.url.slice(1)
  if (!/^(?:amber\.js|amber_bg\.wasm|reference\.js|(?:web-)?(?:0|100000)-(?:rust|ts)-(?:0|15|31)\.png|play\/(?:index\.html|player\.js|game\.js|game_bg\.wasm|assets\/audio\/amber\.wav))$/.test(path)) {
    res.writeHead(404).end()
    return
  }
  const file = path.startsWith('play/') ? join(web,path.slice(5)) : join(out,path)
  res.setHeader('Content-Type', types[extname(path)])
  res.end(readFileSync(file))
})

async function replay(page, origin, out) {
  const errors = []
  page.on('pageerror', e => errors.push(String(e)))
  page.on('console', m => { if (m.type()==='error') errors.push(m.text()) })
  await page.setViewportSize({width:640,height:360})
  const rows = [], timings = [], diffs = []
  const states = new Map()
  for (const distance of [0,100000]) for (const language of ['rust','ts']) {
    await page.goto(origin)
    await page.evaluate(async ({language,distance})=>{
      const {default:init,start,create_engine} = await import('/amber.js')
      await init()
      const canvas = document.querySelector('canvas')
      const rust = language === 'rust'
      const engine = await (rust ? start(canvas,distance) : create_engine(canvas))
      const tick = (await import('/reference.js')).start(distance)
      const {device} = canvas.getContext('webgpu').getConfiguration()
      device.addEventListener('uncapturederror',e=>console.error(e.error.message))
      engine.set_gpu_profiling(true,false)
      if (rust) {
        let rejected = false
        try { engine.tick(new Float32Array(),0,0,0,0,0) } catch(e) { rejected = String(e).includes('TypeScript') }
        if (!rejected) throw Error('İkinci oyun girişi reddedilmedi')
      }
      const dt = Math.fround(1/60)
      let i = 0
      const data = []
      globalThis.advance = async end => {
        for (;i <= end;i++) {
          if (rust) engine.tick_rust(dt,0,0,0,0,8,-1,-1,0)
          else engine.tick(tick(dt,i*dt,0,0,0,0,8),0,0,0,0,dt)
          await device.queue.onSubmittedWorkDone()
          data.push(Array.from(engine.game_snapshot()))
        }
      }
      globalThis.finish = () => {
        const report = engine.benchmark_profile()?.split('\n')[0]
        engine.free()
        device.destroy()
        return {data,report}
      }
    },{language,distance})
    for (const frame of [0,15,31]) {
      await page.evaluate(i=>globalThis.advance(i),frame)
      await page.screenshot({path:out+'/web-'+[distance,language,frame].join('-')+'.png'})
    }
    const {data,report} = await page.evaluate(()=>globalThis.finish())
    timings.push([distance,language,data.length,...(report?.split('\t')??['NA','NA','NA','NA'])])
    for (const [i,[sounds,...values]] of data.entries()) {
      const map = new Map()
      for (let k=0;k<values.length;k+=4) map.set(values[k],values.slice(k+1,k+4))
      const key = distance+'-'+i
      if (language==='rust') states.set(key,map)
      const ref = states.get(key)
      if (map.size!==ref.size || map.size!==values.length/4) throw Error('Nesne sayısı · '+key)
      for (const [id,p] of map) if (!ref.has(id) || !p.every((v,j)=>Math.abs(v-ref.get(id)[j])<1e-6)) throw Error('Konum · '+key+' · '+id)
      rows.push([distance,language,i,map.size,sounds,...map.get(2)])
    }
  }
  await page.goto(origin)
  for (const d of [0,100000]) for (const i of [0,15,31]) {
    const pixels = await page.evaluate(async ({d,i})=>{
      async function read(lang,prefix='') {
        const img = new Image()
        img.src = prefix+[d,lang,i].join('-')+'.png'
        await img.decode()
        if (img.width!==640 || img.height!==360) throw Error('Kare boyutu')
        const ctx = document.createElement('canvas').getContext('2d')
        ctx.canvas.width = 640
        ctx.canvas.height = 360
        ctx.drawImage(img,0,0)
        return ctx.getImageData(0,0,640,360).data
      }
      function diff(a,b) {
        let sum=0,peak=0,count=0,lo=255,hi=0
        for(let k=0;k<a.length;k+=4) {
          let n=0
          for(let j=k;j<k+3;j++) {
            const dx=Math.abs(a[j]-b[j])
            lo=Math.min(lo,a[j])
            hi=Math.max(hi,a[j])
            sum+=dx
            peak=Math.max(peak,dx)
            n+=dx
          }
          if(n) count++
        }
        if(hi-lo<64) throw Error('Boş kare')
        return [(sum/(640*360*3)).toFixed(6),peak,count]
      }
      const a=await read('rust'), b=await read('ts'), c=await read('rust','web-'), e=await read('ts','web-')
      return [['metal',...diff(a,b)],['web',...diff(c,e)],['rust-platform',...diff(a,c)],['ts-platform',...diff(b,e)]]
    },{d,i})
    for(const p of pixels) diffs.push([d,i,...p])
  }
  await page.setViewportSize({width:1440,height:900})
  await page.goto(origin+'/play/index.html')
  await page.waitForFunction(()=>document.querySelector('#status').hidden,null,{timeout:25000})
  const audio = page.waitForResponse(r=>r.url().endsWith('/assets/audio/amber.wav'),{timeout:10000})
  await page.keyboard.down('d')
  const response = await audio
  await page.keyboard.up('d')
  if (!response.ok() || (await response.body()).length!==57644) throw Error('Ses yüklenemedi')
  const intervals = await page.evaluate(async ()=>{
    const times=[]
    for(let i=0;i<151;i++) times.push(await new Promise(requestAnimationFrame))
    return times.slice(31).map((t,i)=>+(t-times[i+30]).toFixed(3))
  })
  await page.screenshot({path:out+'/web-play.png'})
  if (errors.length) throw Error(errors.join('\n'))
  return 'J05-'+encodeURIComponent(JSON.stringify({rows,timings,diffs,intervals}))+'-end'
}

server.listen(0,'127.0.0.1')
await once(server,'listening')
const origin = 'http://127.0.0.1:'+server.address().port
const cli = process.env.PWCLI ? [process.env.PWCLI] : ['npx','--yes','--package','@playwright/cli@0.1.26','playwright-cli']
const run = async (...args) => {
  const {stdout} = await promisify(execFile)(cli[0],[...cli.slice(1),'--session=amber'+process.pid,...args],{timeout:180000,maxBuffer:2**22})
  if (stdout.includes('### Error')) throw Error(stdout.slice(0,1500))
  return stdout
}
function table(name,head,rows) {
  writeFileSync(join(out,name+'.tsv'),[head.split(' '),...rows].map(row=>row.join('\t')).join('\n')+'\n')
}
try {
  await run('open','about:blank','--browser','chrome')
  const result = await run('run-code','page => ('+replay.toString()+')(page,'+JSON.stringify(origin)+','+JSON.stringify(out)+')')
  const encoded = result.match(/J05-(\S+?)-end/)
  if (!encoded) throw Error(result.slice(0,600))
  const {rows,timings,diffs,intervals} = JSON.parse(decodeURIComponent(encoded[1]))
  table('web','distance language frame objects sounds x y z',rows)
  table('web-timing','distance language frames gpu_frames gpu_skipped gpu_span_ms gpu_p95_ms',timings)
  table('pixels','distance frame comparison rgb_mae peak pixels',diffs)
  table('web-live','frame raf_ms',intervals.map((ms,i)=>[i,ms]))
  console.log(rows.length,'adım',diffs.length,'çift',intervals.length,'rAF')
} finally {
  server.close()
  await run('close')
}
