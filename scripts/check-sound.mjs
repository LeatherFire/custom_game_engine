// S01 · Aynı oyun paketlerini ses aygıtı ve GPU açmadan iki hedefte işle.
import assert from 'node:assert/strict'
import { execFile, execFileSync } from 'node:child_process'
import { once } from 'node:events'
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { createServer } from 'node:http'
import { join, resolve } from 'node:path'
import { promisify } from 'node:util'
import { addFrame, bundle, dir, distances, inspect, platforms, save } from './check-flight.mjs'
import { serve } from './dev.mjs'

const routes = [['follow',180], ['fixed',1200], ['film',360]]
const keys = new Map([[36,-1],[45,1],[78,-1],[115,1]])
const samples = 48_000 / 60

function packets({ createScene, flight }, route, distance, frames) {
  const tick = createScene(scene => flight(scene, distance, false, route === 'film'), '{}')
  const parts = []
  // Son kamera komutu takip kamerasının yerini alır. Her iki uzaklıkta
  // geniş komutla dinleyicinin aynı yerel konumunu koru.
  const x = distance*.6, z = distance*-.8
  const points = [x,1.4,z+25, x,1.4,z]
  const camera = Float32Array.of(16|6,0,...points,0,1,1,1,0,1,34,0,...points.map(v => v-Math.fround(v)))
  for (let i=0; i<frames; i++) {
    const key = route === 'follow' ? keys.get(i) ?? 0 : 0
    // Match examples/timelapse.rs exactly, including its f32 clock.
    const dt = Math.fround(1/60)
    let packet = tick(dt, Math.fround(i*dt), 0,0,0,key)
    if (!i) inspect(packet,false)
    if (route === 'fixed') packet = Float32Array.of(...packet,...camera)
    addFrame(parts,packet,false)
  }
  return Buffer.concat(parts)
}

// Bu işlev tarayıcıda çalışır. Örnekler CLI metnine dönüştürülmeden geri döner.
async function trace(count) {
  const wasm = await import('/luma.js')
  await (wasm.default ?? wasm.init)()
  async function bytes(path) {
    const response = await fetch(path)
    if (!response.ok) throw Error(path)
    return new Uint8Array(await response.arrayBuffer())
  }
  const sounds = await Promise.all(['wings','water','wind'].map(name => bytes('/assets/audio/'+name+'.wav')))
  for (let i=0; i<count; i++) {
    const data = wasm.sound_trace(await bytes('/'+i+'/packets.bin'),...sounds)
    if (!(data instanceof Float32Array)) throw Error('Float32Array bekleniyor')
    const sent = await fetch('/'+i+'/web.f32', { method:'PUT', body:data })
    if (!sent.ok) throw Error('Ses çıktısı alınamadı · '+i)
  }
  return 'S01-ok'
}

async function browser(runs) {
  const server = createServer(async (req,res) => {
    if (req.url === '/') return res.end('<!doctype html><link rel="icon" href="data:,">')
    const match = req.url.match(/^\/(\d+)\/(packets\.bin|web\.f32)$/)
    if (!match) return serve(req,res)
    const run = runs[+match[1]]
    if (!run) return res.writeHead(404).end()
    if (match[2] === 'packets.bin') return res.end(readFileSync(join(run.path,'packets.bin')))
    const expected = run.frames*samples*2*4
    if (req.method !== 'PUT' || +req.headers['content-length'] !== expected) return res.writeHead(400).end()
    try {
      const chunks = []
      for await (const chunk of req) chunks.push(chunk)
      writeFileSync(join(run.path,'web.f32'),Buffer.concat(chunks),{flag:'wx'})
      res.writeHead(204).end()
    } catch (error) {
      console.error(error)
      res.writeHead(500).end()
    }
  })
  server.listen(0,'127.0.0.1')
  await once(server,'listening')
  const origin = 'http://127.0.0.1:'+server.address().port
  const cli = process.env.PWCLI ? [process.env.PWCLI] : ['npx','--yes','--package','@playwright/cli@0.1.26','playwright-cli']
  async function run(...args) {
    const { stdout } = await promisify(execFile)(cli[0],[...cli.slice(1),'--session=sound'+process.pid,...args],{timeout:180000})
    if (stdout.includes('### Error')) throw Error(stdout.slice(0,1400))
    return stdout
  }
  try {
    await run('open','about:blank','--browser','chrome')
    const command = 'async page => { await page.goto("'+origin+'"); return page.evaluate('+trace.toString()+','+runs.length+') }'
    assert((await run('run-code',command)).includes('S01-ok'),'WASM ses ölçümü tamamlanmadı.')
  } finally {
    server.close()
    await run('close')
  }
}

function analyze(root,runs) {
  const levels = [['route','distance_m','platform','frames','samples_per_channel','peak','rms_left','rms_right']]
  const comparisons = [['route','first','second','mae','peak_delta','rms_delta']]
  const streams = new Map(), errors = []
  const number = value => value.toPrecision(9)
  for (const {route,distance,path,frames} of runs) for (const platform of platforms) {
    const file = join(path,platform+'.f32'), raw = readFileSync(file)
    assert.equal(raw.length,frames*samples*2*4,file)
    const data = new Float32Array(raw.buffer,raw.byteOffset,raw.length/4)
    streams.set(route+platform+distance,data)
    let peak = 0
    const energy = [0,0]
    for (let i=0; i<data.length; i++) {
      peak = Math.max(peak,Math.abs(data[i]))
      energy[i%2] += data[i]**2
    }
    const rms = energy.map(v => Math.sqrt(v/(data.length/2)))
    levels.push([route,distance,platform,frames,data.length/2,...[peak,...rms].map(number)])
    if (!(peak<1 && rms.every(v=>v>0))) errors.push(file+' · taşma, sessiz kanal veya geçersiz örnek')
  }
  function compare(route,first,second) {
    const a = streams.get(route+first), b = streams.get(route+second)
    let sum=0, peak=0, power=0
    for (let i=0; i<a.length; i++) {
      const delta = Math.abs(a[i]-b[i])
      sum += delta
      peak = Math.max(peak,delta)
      power += delta*delta
    }
    const mae = sum/a.length
    comparisons.push([route,first,second,...[mae,peak,Math.sqrt(power/a.length)].map(number)])
    if (!(mae<=1e-4)) errors.push([route,first,second,'MAE',mae].join(' · '))
  }
  for (const [route] of routes) {
    for (const p of platforms) compare(route,p+'0',p+'100000')
    for (const d of distances) compare(route,'metal'+d,'web'+d)
  }
  save(join(root,'levels.tsv'),levels)
  save(join(root,'summary.tsv'),comparisons)
  console.table(comparisons.slice(1))
  assert(!errors.length,errors.join('\n'))
}

assert.equal(process.argv.length,3,'node scripts/check-sound.mjs DİZİN')
const root = resolve(process.argv[2]), runs = [], code = await bundle()
for (const [route,frames] of routes) for (const distance of distances) {
  const path = dir(root,distance,route)
  mkdirSync(path,{recursive:true})
  writeFileSync(join(path,'packets.bin'),packets(code,route,distance,frames),{flag:'wx'})
  execFileSync('target/release/examples/sound_check',[path],{stdio:'inherit'})
  runs.push({route,distance,path,frames})
}
await browser(runs)
analyze(root,runs)
