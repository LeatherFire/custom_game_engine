import { execFile } from 'node:child_process'
import { once } from 'node:events'
import { mkdirSync, writeFileSync } from 'node:fs'
import { createServer } from 'node:http'
import { join } from 'node:path'
import { promisify } from 'node:util'
import { serve } from '../dev.mjs'
import { scenes, blocks, enabled } from './metal.mjs'

// Run in a fresh page for every block. Same WASM, host and TS game as the
// player, with a GPU fence instead of a vsync cap. No screenshot in the loop.
async function orbit({ slot, wet, profile, load, staticLod, loadOnly }) {
  const startLoad = load ? performance.now() : 0
  const [{ default: init, create_engine }] = await Promise.all([import('/luma.js'), import('/host.js')])
  await init()
  const canvas = document.querySelector('canvas')
  const engine = await create_engine(canvas)
  if (slot===17) engine.set_streaming(false) // A01, A02 and B01 compare resident source GLBs.
  const { device } = canvas.getContext('webgpu').getConfiguration()
  const errors = []
  device.addEventListener('uncapturederror', event => errors.push(event.error.message))
  const fence = () => device.queue.onSubmittedWorkDone()
  const dt = Math.fround(1 / 60)
  const step = Math.fround(Math.fround(2 * Math.PI) / 180)
  globalThis.selectScene(slot)
  engine.set_water(wet)
  if (staticLod !== undefined) {
    // Build the same index streams in both timed orbits. Only the separate
    // startup comparison omits construction of the extra levels.
    if (loadOnly) engine.set_static_build(staticLod)
    engine.set_static_lod(staticLod)
  }
  const tick = (index, turn) => {
    const packet = globalThis.engineFrame(dt, Math.fround(index * dt), 0, 0, 0, turn)
    engine.tick(packet, 0, 0, 0, turn, dt)
  }

  // Load the GLBs before counting the 32 warmup frames. Do not advance
  // camera, wind or wave time during a fetch.
  const files = []
  let startup
  while (true) {
    const ready = load ? performance.now() : 0
    tick(0, 0)
    const pending = []
    let path
    while ((path = engine.next_asset())) pending.push(path)
    if (!pending.length) {
      // The first tick with all GLBs present also starts the 32-frame warmup.
      // Include fetch and initialization, but not Chrome or HTML startup.
      if (load) {
        await fence()
        const end = performance.now()
        startup = {setup:ready-startLoad, first:end-ready, total:end-startLoad}
      }
      break
    }
    if (files.length + pending.length > 128) throw Error('Unexpected asset count')
    await Promise.all(pending.map(async name => {
      const url = new URL(name, location.origin)
      if (url.origin !== location.origin || !url.pathname.startsWith('/assets/')) throw Error(name)
      const r = await fetch(url)
      if (!r.ok) throw Error(name)
      engine.provide_asset(name, new Uint8Array(await r.arrayBuffer()))
      files.push(name)
    }))
    engine.set_sky_time(0)
  }
  if (!files.length || canvas.width !== 1920 || canvas.height !== 1080) throw Error('Wrong WebGPU setup')
  const meta = {slot, wet, load:startup, files:files.sort(), browser:navigator.userAgent,
    adapter:device.adapterInfo?.vendor, architecture:device.adapterInfo?.architecture}
  if (loadOnly) {
    if (!startup || errors.length || engine.next_asset()) throw Error('Incomplete WebGPU startup ' + errors.join('; '))
    return meta
  }
  for (let i = 1; i < 32; i++) tick(i, 0)
  await fence()
  if (profile && !engine.set_gpu_profiling(true, false)) throw Error('WebGPU timestamp queries unavailable')
  const ns = []
  // Read the extra WASM counters only in the untimed profile run.
  const staticWork = profile && staticLod !== undefined ? Array(15).fill(0) : undefined
  for (let i = 0; i < 180; i++) {
    const start = performance.now()
    tick(32 + i, step)
    await fence()
    ns.push(Math.round((performance.now() - start) * 1e6))
    if (staticWork) {
      const frame = engine.static_lod_work()
      if (frame.length !== staticWork.length) throw Error('Missing static LOD counters')
      for (let j = 0; j < frame.length; j++) staticWork[j] += frame[j]
    }
  }
  let report
  if (profile) {
    for (let i = 0; i < 12; i++) {
      await fence()
      report = engine.benchmark_profile()
      if (report && report.split('\n')[0].split('\t').slice(0, 2).map(Number).reduce((a,b) => a+b) === 180) break
      await new Promise(resolve => setTimeout(resolve, 4))
    }
    if (!report?.startsWith('180\t0\t')) throw Error('Incomplete GPU timestamps: ' + report?.split('\n')[0])
  }
  if (errors.length || engine.next_asset()) throw Error('WebGPU error or late asset ' + errors.join('; '))
  return { ns: profile ? undefined : ns, report, staticWork, ...meta }
}

async function play(page, options, measure) {
  const errors = []
  page.on('pageerror', e => errors.push(e.message))
  page.on('console', m => { if (m.type() === 'error') errors.push(m.text()) })
  await page.setViewportSize({width:1920,height:1080})
  await page.goto(options.origin + '/orbit')
  const result = await page.evaluate(measure, options)
  if (errors.length) throw Error(errors.join('\n'))
  return 'W06-' + encodeURIComponent(JSON.stringify(result)) + '-end'
}

// Every orbit uses a new document, but all blocks share the same browser.
export async function withWebOrbit(measure) {
  const server = createServer((req,res) => {
    if (req.url !== '/orbit') return serve(req,res)
    res.writeHead(200, {'Content-Type':'text/html; charset=utf-8'})
    res.end('<!doctype html><link rel="icon" href="data:,"><style>body{margin:0}</style><canvas width="1920" height="1080"></canvas>')
  })
  server.listen(0,'127.0.0.1')
  await once(server,'listening')
  const origin = 'http://127.0.0.1:' + server.address().port
  const cli = process.env.PWCLI ? [process.env.PWCLI] : ['npx','--yes','--package','@playwright/cli@0.1.26','playwright-cli']
  const session = '--session=water' + process.pid
  const run = async (...args) => {
    const {stdout} = await promisify(execFile)(cli[0],[...cli.slice(1),session,...args],{timeout:100000})
    if (stdout.includes('### Error')) throw Error(stdout.slice(0,1100))
    return stdout
  }
  try {
    await run('open','about:blank','--browser','chrome')
    return await measure(async ({slot, wet, profile, load, staticLod, loadOnly}) => {
      const options = {origin,slot,wet,profile,load,staticLod,loadOnly}
      const data = await run('run-code','page => ('+play.toString()+')(page,'+JSON.stringify(options)+','+orbit.toString()+')')
      const encoded = data.match(/W06-(\S+?)-end/)
      if (!encoded) throw Error('Missing browser result: ' + data.slice(0,300))
      return JSON.parse(decodeURIComponent(encoded[1]))
    })
  } finally {
    server.close()
    await run('close')
  }
}

export async function web(dir, selected = scenes, runs = blocks) {
  mkdirSync(dir, {recursive:true})
  await withWebOrbit(async run => {
    for (const scene of selected) {
      for (const block of runs) {
        const result = await run({slot:13+scenes.indexOf(scene),wet:enabled(block),profile:block.endsWith('profile')})
        writeFileSync(join(dir,scene+'-'+block+'.json'), JSON.stringify(result)+'\n')
        console.log(scene, block, result.report?.split('\n')[0] ?? (result.ns.reduce((a,b)=>a+b)/180e6).toFixed(2)+' ms')
      }
    }
  })
}
