// Run after npm run test:platform -- --scene lake with the same current dist/.
// The browser is timing live render intervals, not serialized GPU completions.
import { execFile } from 'node:child_process'
import { once } from 'node:events'
import { readFileSync } from 'node:fs'
import { createHash } from 'node:crypto'
import { createServer } from 'node:http'
import { fileURLToPath } from 'node:url'
import { promisify } from 'node:util'
import { serve } from './dev.mjs'

process.chdir(fileURLToPath(new URL('../', import.meta.url)))
const exec = promisify(execFile)
const session = 'lumalake' + process.pid
const cli = process.env.PWCLI ? [process.env.PWCLI] : ['npx','--yes','--package','@playwright/cli@0.1.26','playwright-cli']
const command = async (...args) => {
  const { stdout } = await exec(cli[0], [...cli.slice(1), '--session', session, ...args], { timeout: 90000 })
  if (stdout.includes('### Error')) throw Error(stdout.slice(0, 1600))
  return stdout
}

async function measure(page, {origin, water, profile}) {
  const errors = []
  const log = msg => { if (msg.type() === 'error') errors.push(msg.text()) }
  const error = e => errors.push(String(e))
  page.on('console', log)
  page.on('pageerror', error)
  try {
    await page.setViewportSize({width:1920,height:1080})
    await page.goto(origin + '/?scene=lake&water=' + water)
    await page.bringToFront()
    await page.waitForSelector('body[data-ready=true][data-scene=lake]', {timeout:30000})
    if (errors.length) throw Error(errors.join('\n'))
    const result = await page.evaluate(async ({water,profile}) => {
      const canvas = document.querySelector('canvas'), panel = document.querySelector('#gpu-profile')
      const ready = document.body.dataset
      const defaults = { water, ready:'true', scene:'lake', wind:'on', sky:'dynamic', gi:'hybrid',
        reflections:'local', fog:'volume', lod:'on', impostors:'on', occlusion:'on', dof:'off', glass:'on' }
      for (const [key,value] of Object.entries(defaults)) {
        if (ready[key] !== value) throw Error('Unexpected setting ' + key + '=' + ready[key])
      }
      const version = navigator.userAgent.match(/(?:Headless)?Chrome\/[0-9.]+/)?.[0] ?? 'Chrome'
      const engine = globalThis.engineFrame
      const queue = GPUQueue.prototype, submit = queue.submit
      const screen = GPUCanvasContext.prototype, texture = screen.getCurrentTexture
      let ticks = 0, draws = 0, submissions = 0, moved = false, hidden = false
      const visibility = () => { hidden ||= document.hidden }
      document.addEventListener('visibilitychange', visibility)
      globalThis.engineFrame = function(dt,t,x,y,z,k) {
        ticks++
        moved ||= !!(x || y || z || k)
        return engine(dt,t,x,y,z,k)
      }
      queue.submit = function(batch) {
        if (batch?.length) submissions++
        return submit.call(this,batch)
      }
      screen.getCurrentTexture = function() {
        const frame = texture.call(this)
        if (this.canvas === canvas) draws++
        return frame
      }
      const validate = mode => {
        if (hidden || document.hidden || moved || ready.scene !== 'lake' || ready.ready !== 'true' ||
            ready.water !== water || ready.profile !== mode || canvas.width !== 1920 || canvas.height !== 1080 ||
            devicePixelRatio !== 1 || !document.getElementById('status').hidden) {
          throw Error('Scene, camera, visibility, dimensions or loading state changed during sample')
        }
      }
      const raf = () => new Promise(resolve => requestAnimationFrame(resolve))
      let timer
      try {
        return await Promise.race([new Promise((_, reject) => {
          timer = setTimeout(() => reject(Error('Live rendering timed out')),30000)
        }), (async () => {
          // Never include loading, pipeline creation or at least 40 warmup RAFs.
          for (let i=0; i<40; i++) { await raf(); validate('off') }
          let previous = await raf()
          const intervals = []
          for (let i=0; i<60; i++) {
            const a = ticks, b = draws, c = submissions
            const now = await raf()
            validate('off')
            if (ticks !== a+1 || draws !== b+1 || submissions <= c || now <= previous) {
              throw Error('Frame ' + i + ' failed tick/draw/submit checks: ' + [ticks-a,draws-b,submissions-c,now-previous])
            }
            intervals.push(now-previous)
            previous = now
          }
          const result = {version, intervals}
          if (profile) {
            // Enable the existing live HUD on a warm scene, strictly after timing.
            window.dispatchEvent(new KeyboardEvent('keydown',{code:'KeyH'}))
            window.dispatchEvent(new KeyboardEvent('keyup',{code:'KeyH'}))
            if (panel.dataset.state === 'unsupported') return {...result, gpu:'unsupported'}
            for (let i=0; i<160; i++) {
              await raf()
              validate('on')
              const count = parseInt(panel.querySelector('.summary span').textContent,10)
              if (panel.dataset.state !== 'ready' || !(count >= 32)) continue
              const span = panel.querySelector('strong').textContent
              const rows = [...panel.querySelectorAll('li:not([hidden])')]
                .filter(li => li.firstElementChild.textContent.startsWith('Göl '))
                .map(li => [...li.children].map(el=>el.textContent).filter(Boolean).join(' '))
              return {...result, gpu:{count,span,rows}}
            }
            throw Error('GPU timestamps enabled but no 32-frame report')
          }
          return result
        })()])
      } finally {
        clearTimeout(timer)
        globalThis.engineFrame = engine
        queue.submit = submit
        screen.getCurrentTexture = texture
        document.removeEventListener('visibilitychange',visibility)
      }
    }, {water,profile})
    if (errors.length) throw Error(errors.join('\n'))
    return 'LUMAWEB=' + encodeURIComponent(JSON.stringify(result))
  } finally {
    page.off('console', log)
    page.off('pageerror', error)
    await page.goto('about:blank')
  }
}

const server = createServer(serve)
server.listen(0, '127.0.0.1')
await once(server,'listening')
const origin = 'http://127.0.0.1:' + server.address().port
const hash = () => ['dist/luma_bg.wasm','dist/game.js','web/app.js','assets/nature/lakebed.glb']
  .reduce((h,p)=>h.update(readFileSync(p)),createHash('sha256')).digest('hex')
const stats = timings => {
  const mean = timings.reduce((a,b)=>a+b,0)/timings.length
  const p95 = [...timings].sort((a,b)=>a-b)[Math.ceil(timings.length*.95)-1]
  return mean.toFixed(2)+' ms · p95 '+p95.toFixed(2)+' ms · '+(1000/mean).toFixed(1)+' kare/sn'
}
const runs = process.argv.includes('--quick') ? ['off','on'] : ['off','on','on','off']
const samples = {off:[],on:[]}
const label = {on:'açık', off:'kapalı'}
try {
  const before = hash()
  await command('open','about:blank','--browser','chrome')
  for (const [i,water] of runs.entries()) {
    const config = {origin,water,profile:i>=runs.length-2}
    const text = await command('run-code', 'page => (' + measure.toString() + ')(page,' + JSON.stringify(config) + ')')
    const data = text.match(/LUMAWEB=(%7B[^"\s]+?%7D)(?=["\s]|$)/)?.[1]
    if (!data) throw Error(text.slice(0,1100))
    const {version,intervals,gpu} = JSON.parse(decodeURIComponent(data))
    if (hash() !== before) throw Error('Build changed during capture')
    if (!i) {
      console.log(version + ' · canlı WebGPU 1920×1080 · varsayılan göl kamerası · rüzgâr ve bulutlar açık')
      console.log('Profil kapalı · 40 ısınma, 60 rAF aralığı/tur · sahne adımı, tuval ve GPU gönderimi doğrulandı')
    }
    samples[water].push(...intervals)
    console.log('Tur '+(i+1)+' · su '+label[water]+' · '+stats(intervals))
    if (gpu === 'unsupported') console.log('  WebGPU zaman damgaları desteklenmiyor.')
    else if (gpu) {
      console.log('  Ayrı canlı GPU profili · '+gpu.count+' kare · '+gpu.span+' · ilk 8 aşamadaki göl geçişleri '+(gpu.rows.join(', ')||'yok'))
    }
  }
  for (const [key,values] of Object.entries(samples)) {
    console.log('Toplam '+values.length+' aralık · su '+label[key]+' · '+stats(values))
  }
  console.log('Ekran yenilemesi ve tarayıcı zamanlaması dahildir. GPU geçiş süreleri örtüşebilir.')
} finally {
  server.close()
  await command('close')
}
