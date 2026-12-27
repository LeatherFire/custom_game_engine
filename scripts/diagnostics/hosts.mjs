// Ayrı geliştirme oturumları. Hiçbir oyuncu paketine bağlanmaz.
import {spawn,execFile,execFileSync} from 'node:child_process'
import {createInterface} from 'node:readline'
import {once} from 'node:events'
import {createServer} from 'node:http'
import {existsSync,readFileSync,realpathSync} from 'node:fs'
import {join,resolve,sep} from 'node:path'
import {randomUUID} from 'node:crypto'
import {promisify} from 'node:util'

const wasmDir=resolve('.tools/ai02/web')
const binary=resolve('target/release/examples/diagnose')
export function prepare(platforms) {
  const run=(cmd,...args)=>execFileSync(cmd,args,{stdio:['ignore',2,2],
    env:{...process.env,CARGO_TARGET_DIR:resolve('target')}})
  const args=['build','--release','--locked','--offline','--features','diagnostics']
  if(platforms.includes('metal')) {
    if(process.platform!=='darwin') throw Error('Metal için macOS gerekir.')
    run('cargo',...args,'--example','diagnose')
  }
  if(platforms.includes('web')) {
    run('cargo',...args,'--lib','--target','wasm32-unknown-unknown')
    run(existsSync('.tools/wasm-bindgen')?'.tools/wasm-bindgen':'wasm-bindgen','--target','web','--out-dir',wasmDir,'--out-name','luma',
      'target/wasm32-unknown-unknown/release/luma_engine.wasm')
  }
}

export async function metal(root,png) {
  const child=spawn(binary,[png],{cwd:root,stdio:['pipe','pipe','inherit']})
  await once(child,'spawn')
  const lines=createInterface({input:child.stdout})[Symbol.asyncIterator]()
  return {
    async capture(source,steps) {
      child.stdin.write(JSON.stringify({source,steps,slot:0})+'\n')
      const {value,done}=await lines.next()
      if(done) throw Error('Metal oturumu beklenmedik şekilde kapandı.')
      const result=JSON.parse(value)
      if(result.inventory) result.inventory=JSON.parse(result.inventory)
      return result
    },
    close() { child.stdin.end() },
  }
}

// Bu işlev Chrome içinde çalışır. Görüntü istenene kadar aynı oyun ve
// aygıt bellekte kalır. Beklenen HTTP turları TS zamanını ilerletmez.
async function install(page,url) {
  await page.setViewportSize({width:768,height:512})
  await page.goto(url)
  await page.evaluate(async()=>{
    const api=await import('./luma.js')
    await api.default()
    const canvas=document.querySelector('canvas')
    const engine=await api.create_engine(canvas)
    const {device}=canvas.getContext('webgpu').getConfiguration()
    const gpuErrors=[]
    device.addEventListener('uncapturederror',e=>gpuErrors.push(e.error.message))
    await device.queue.onSubmittedWorkDone()
    let current
    globalThis.capture=async steps=>{
      const source=await (await fetch('./candidate.js',{cache:'no-store'})).text()
      const blob=URL.createObjectURL(new Blob([source,'\nexport default __diagnosticFactory'],{type:'text/javascript'}))
      const start=performance.now()
      const dt=Math.fround(1/60)
      let candidate,loadingRounds=0,frameMs
      engine.diagnostic_begin()
      try {
        const {default:factory}=await import(blob)
        candidate=factory(current?current():'{}',0)
        for(let n=0;n<steps;n++) {
          const packet=candidate(dt,Math.fround(n*dt),0,0,0,0,0,-1,-1,0,undefined,undefined,engine.character_frame())
          if(!(packet instanceof Float32Array)) throw Error('Geçersiz komut paketi.')
          if(!n) api.validate_reload(packet)
          engine.diagnostic_stage(packet)
          while(true) {
            const paths=[]
            for(let p;(p=engine.next_asset());) paths.push(p)
            if(!paths.length) break
            if(++loadingRounds>32) throw Error('Varlık istekleri tamamlanamadı.')
            await Promise.all(paths.map(async path=>{
              const res=await fetch('./'+path)
              if(res.ok) engine.provide_asset(path,new Uint8Array(await res.arrayBuffer()))
              else engine.asset_failed(path)
            }))
            engine.diagnostic_stage(new Float32Array())
          }
          // Son adımın başında önceki GPU işlerini ayır. HTTP, TS ve PNG dahil değil.
          if(n===steps-1) {
            await device.queue.onSubmittedWorkDone()
            const frame=performance.now()
            engine.tick(new Float32Array(),0,0,0,0,dt)
            await device.queue.onSubmittedWorkDone()
            frameMs=performance.now()-frame
          } else engine.tick(new Float32Array(),0,0,0,0,dt)
        }
      } catch(e) {
        return {error:String(e)}
      } finally { URL.revokeObjectURL(blob) }
      await device.queue.onSubmittedWorkDone()
      if(gpuErrors.length) throw Error(gpuErrors.join('\n'))
      current=candidate
      const t=performance.now()
      const inventory=JSON.parse(engine.diagnostic_inventory())
      return {inventory,loadingRounds,frameMs,renderMs:t-start,inventoryMs:performance.now()-t}
    }
  })
  return 'LUMA_READY'
}

async function take(page,steps,path) {
  const result=await page.evaluate(n=>globalThis.capture(n),steps)
  if(!result.error) {
    const t=Date.now()
    await page.screenshot({path})
    result.pngMs=Date.now()-t
  }
  return 'LUMA_DATA'+encodeURIComponent(JSON.stringify(result))+'END_DATA'
}

export async function web(root,png) {
  let source=''
  const prefix='/'+randomUUID()+'/'
  const server=createServer((req,res)=>{
    res.setHeader('Cache-Control','no-store')
    res.setHeader('X-Content-Type-Options','nosniff')
    try {
      if(req.method!=='GET' || !req.url.startsWith(prefix)) throw Error()
      const path=decodeURIComponent(req.url.slice(prefix.length))
      if(!path) {
        res.setHeader('Content-Type','text/html')
        res.end('<!doctype html><link rel="icon" href="data:,"><style>body{margin:0}canvas{display:block}</style><canvas width="768" height="512"></canvas>')
      } else if(path==='luma.js' || path==='luma_bg.wasm' || path==='candidate.js') {
        res.setHeader('Content-Type',path.endsWith('.wasm')?'application/wasm':'text/javascript')
        res.end(path==='candidate.js'?source:readFileSync(join(wasmDir,path)))
      } else {
        if(!path.startsWith('assets/')) throw Error()
        const p=realpathSync(resolve(root,path))
        if(!p.startsWith(join(root,'assets')+sep)) throw Error()
        res.setHeader('Content-Type','application/octet-stream')
        res.end(readFileSync(p))
      }
    } catch {res.writeHead(404).end()}
  })
  server.listen(0,'127.0.0.1')
  await once(server,'listening')
  const url='http://127.0.0.1:'+server.address().port+prefix
  const cli=process.env.PWCLI?[process.env.PWCLI]:['npx','--yes','--package','@playwright/cli@0.1.26','playwright-cli']
  const run=async(...args)=>{
    const {stdout}=await promisify(execFile)(cli[0],[...cli.slice(1),'--session=ai02'+process.pid,...args],
      {timeout:120000,maxBuffer:32*1024*1024})
    if(stdout.includes('### Error')) throw Error(stdout.slice(0,1000))
    return stdout
  }
  const close=async()=>{ server.close(); await run('close') }
  try {
    await run('open','about:blank','--browser','chrome')
    const ready=await run('run-code','page=>('+install.toString()+')(page,'+JSON.stringify(url)+')')
    if(!ready.includes('LUMA_READY')) throw Error('WebGPU açılmadı.')
  } catch(e) { await close(); throw e }
  return {
    async capture(bundle,steps) {
      source=bundle
      const out=await run('run-code','page=>('+take.toString()+')(page,'+steps+','+JSON.stringify(png)+')')
      const match=out.match(/LUMA_DATA(\S+?)END_DATA/)
      if(!match) throw Error('WebGPU raporu alınamadı.')
      return JSON.parse(decodeURIComponent(match[1]))
    },
    close,
  }
}
