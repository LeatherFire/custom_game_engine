import assert from 'node:assert/strict'
import {execFile} from 'node:child_process'
import {existsSync, readFileSync, readdirSync, writeFileSync} from 'node:fs'
import {join, relative, resolve} from 'node:path'
import {promisify} from 'node:util'
import {fileURLToPath} from 'node:url'
import {sha} from '../diagnostics/compile.mjs'
import {json,text} from './project.mjs'
import {serve} from './run.mjs'

// Gerçek dağıtımı yeni Chrome oturumunda çalıştır. Deney amaçlı WASM dışa aktarımlarını kullanma.
export async function play(page, url, base, lamp=true) {
  const errors = [], requests = []
  page.on('pageerror',e=>errors.push(String(e)))
  page.on('console',m=>{ if(m.type()==='error') errors.push(m.text()) })
  page.on('response',r=>{
    if (!r.ok()) errors.push(r.url()+' · '+r.status())
    if (r.url().startsWith(url)) requests.push(r.url().slice(url.length))
  })
  await page.setViewportSize({width:960,height:600})
  const start = Date.now()
  await page.goto(url)
  await page.waitForFunction(lamp=>document.querySelector('#status').hidden &&
    (!lamp || performance.getEntriesByType('resource').some(r=>r.name.endsWith('/assets/paint.png'))),lamp)
  const readyMs = Date.now()-start
  const check = await page.evaluate(async()=>{
    const canvas = document.querySelector('canvas')
    const gpu = canvas.getContext('webgpu').getConfiguration()
    if (!gpu) throw Error('WebGPU hazır değil')
    const wait = async n=>{ for(let i=0;i<n;i++) await new Promise(requestAnimationFrame) }
    await wait(32)
    await gpu.device.queue.onSubmittedWorkDone()
    return {width:canvas.width,height:canvas.height,format:gpu.format,title:document.title,
      chrome:navigator.userAgent.match(/Chrome\/[\d.]+/)?.[0]}
  })
  await page.screenshot({path:base+'-start.png'})
  await page.keyboard.down('d')
  await page.evaluate(async()=>{ for(let i=0;i<24;i++) await new Promise(requestAnimationFrame) })
  await page.keyboard.up('d')
  await page.screenshot({path:base+'-move.png'})
  if(errors.length) throw Error(errors.join('\n'))
  return 'J01-'+encodeURIComponent(JSON.stringify({...check,readyMs,requests,errors}))+'-end'
}

export async function chrome(job) {
  const cli = process.env.PWCLI ? [process.env.PWCLI] : ['npx','--yes','--package','@playwright/cli@0.1.26','playwright-cli']
  const run = async (...args) => {
    const {stdout} = await promisify(execFile)(cli[0],[...cli.slice(1),'--session=j01'+process.pid,...args],{timeout:120000})
    if (stdout.includes('### Error')) throw Error(stdout.slice(0,1200))
    return stdout
  }
  try {
    await run('open','about:blank','--browser','chrome')
    return await job(run)
  } finally { await run('close') }
}

function contents(dir) {
  const list = {}
  for (const item of readdirSync(dir,{recursive:true,withFileTypes:true})) {
    if (item.isDirectory()) continue
    assert(item.isFile())
    const path = join(item.parentPath,item.name)
    const bytes = readFileSync(path)
    list[relative(dir,path)] = {bytes:bytes.length,sha256:sha(bytes)}
  }
  return list
}

export async function review(work) {
  const {projects,timings} = JSON.parse(text(join(work,'projects.json')))
  const proof = join(work,'proof')
  const data = {}
  for (const [lang,{name,id,web,app}] of Object.entries(projects)) {
    assert(!existsSync(join(work,name)))
    const dir = join(work,web)
    const server = await serve(dir)
    const base = join(proof,lang+'-play')
    const url = 'http://127.0.0.1:' + server.address().port + '/'
    try {
      const result = await chrome(run=>run('run-code','page=>('+play.toString()+')(page,'+JSON.stringify(url)+','+JSON.stringify(base)+')'))
      const encoded = result.match(/J01-(\S+?)-end/)
      if (!encoded) throw Error(result.slice(0,750))
      const browser = JSON.parse(decodeURIComponent(encoded[1]))
      for (const key of ['start','move']) browser[key] = sha(readFileSync(base+'-'+key+'.png'))
      const wasm = new WebAssembly.Module(readFileSync(join(dir,lang==='rust'?'game_bg.wasm':'luma_bg.wasm')))
      const probes = WebAssembly.Module.exports(wasm).filter(e=>/diagnostic|game_snapshot|audio_trace|physics_trace/.test(e.name))
      assert.deepEqual(probes,[])
      assert.doesNotMatch(text(join(dir,'game.js')), /diagnostic|sourceMappingURL|__diagnosticFactory/)
      data[lang] = {id,name,...timings[lang],browser,probes,app:contents(join(work,app)),web:contents(dir)}
    } finally { server.close() }
  }
  writeFileSync(join(proof,'packages.json'),json(data))
}
if (process.argv[1]===fileURLToPath(import.meta.url)) await review(resolve(process.argv[2]))
