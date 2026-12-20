// Yalnız deneyin bilinen dosyalarını rastgele bir yerel bağlantı noktasından sun.
import {createServer} from 'node:http'
import {execFile} from 'node:child_process'
import {once} from 'node:events'
import {readFileSync} from 'node:fs'
import {resolve} from 'node:path'
import {promisify} from 'node:util'

async function capture(page, {url,path,packet,out,wind}) {
  const errors = []
  const onError = e => errors.push(String(e))
  page.on('pageerror',onError)
  try {
    await page.setViewportSize({width:768,height:512})
    await page.goto(url)
    const data = await page.evaluate(async ({path,packet})=>{
      const {default:init,create_engine} = await import('/luma.js')
      await init()
      const canvas=document.querySelector('canvas')
      const engine=await create_engine(canvas)
      const {device}=canvas.getContext('webgpu').getConfiguration()
      const gpuErrors=[]
      device.addEventListener('uncapturederror',e=>gpuErrors.push(e.error.message))
      await device.queue.onSubmittedWorkDone()
      const bytes=new Float32Array(packet), dt=Math.fround(1/60)
      const start=performance.now()
      for(let i=0;i<8;i++) {
        engine.tick(i ? new Float32Array() : bytes,0,0,0,0,dt)
        const files=[]
        for(let p; (p=engine.next_asset()); ) files.push(p)
        if(!files.length) break
        await Promise.all(files.map(async f=>{
          const res=await fetch('/'+f)
          if(res.ok) engine.provide_asset(f,new Uint8Array(await res.arrayBuffer()))
          else engine.asset_failed(f)
        }))
      }
      await device.queue.onSubmittedWorkDone()
      const ms=performance.now()-start
      const report=JSON.parse(engine.model_report(path))
      globalThis.later=async()=>{
        for(let n=1;n<32;n++) engine.tick(new Float32Array(),0,0,0,0,dt)
        await device.queue.onSubmittedWorkDone()
      }
      globalThis.done=()=>{engine.free();device.destroy();return gpuErrors}
      return {report,ms:+ms.toFixed(3)}
    },{path,packet})
    if (data.report.status!=='error') {
      await page.screenshot({path:out+'.png'})
      if(wind) {
        await page.evaluate(()=>globalThis.later())
        await page.screenshot({path:out+'-31.png'})
      }
    }
    errors.push(...await page.evaluate(()=>globalThis.done()))
    if(errors.length) throw Error(errors.join('\n'))
    return 'Q03-'+encodeURIComponent(JSON.stringify(data))+'-end'
  } finally {page.off('pageerror',onError)}
}

export async function web(rows, files, out, buildDir='.tools/q03/web') {
  const server=createServer((req,res)=>{
    const path=decodeURIComponent(req.url.slice(1))
    res.setHeader('Cache-Control','no-store')
    if(!path) {
      res.setHeader('Content-Type','text/html')
      res.end('<!doctype html><link rel="icon" href="data:,"><style>body{margin:0}canvas{display:block}</style><canvas width="768" height="512"></canvas>')
    } else if(path==='luma.js' || path==='luma_bg.wasm') {
      res.setHeader('Content-Type',path.endsWith('.js')?'text/javascript':'application/wasm')
      res.end(readFileSync(resolve(buildDir,path)))
    } else if(files.has(path)) {
      res.end(readFileSync(files.get(path)))
    } else res.writeHead(404).end()
  })
  server.listen(0,'127.0.0.1')
  await once(server,'listening')
  const url='http://127.0.0.1:'+server.address().port
  const cli=process.env.PWCLI?[process.env.PWCLI]:['npx','--yes','--package','@playwright/cli@0.1.26','playwright-cli']
  const run=async(...args)=>{
    const {stdout}=await promisify(execFile)(cli[0],[...cli.slice(1),'--session=models'+process.pid,...args],{timeout:120000,maxBuffer:2**22})
    if(stdout.includes('### Error')) throw Error(stdout.slice(0,1700))
    return stdout
  }
  try {
    await run('open','about:blank','--browser','chrome')
    for(const row of rows) {
      const options={url,path:row.path,packet:row.packet,out:resolve(out,row.id+'-web'),wind:row.kind==='wind'}
      const result=await run('run-code','page=>('+capture.toString()+')(page,'+JSON.stringify(options)+')')
      const match=result.match(/Q03-(\S+?)-end/)
      if(!match) throw Error(result.slice(0,600))
      row.web=JSON.parse(decodeURIComponent(match[1]))
      console.log('WebGPU',row.id,row.web.report.status,row.web.ms,'ms')
    }
  } finally {
    server.close()
    await run('close')
  }
}
