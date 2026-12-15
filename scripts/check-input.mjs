// U02 · inspect the real game callback from an isolated Chrome session.
// No bridge, debug API or test instrumentation goes into the player.
import assert from 'node:assert/strict'
import { execFile } from 'node:child_process'
import { once } from 'node:events'
import { writeFileSync } from 'node:fs'
import { createServer } from 'node:http'
import { promisify } from 'node:util'
import { serve } from './dev.mjs'

async function check(page, url) {
  const errors = []
  const results = []
  const expect = (ok, name) => {
    if (!ok) throw Error(name)
    results.push(name)
  }
  page.on('pageerror', e => errors.push(e.message))
  page.on('console', e => { if (e.type() === 'error') errors.push(e.text()) })
  await page.setViewportSize({ width: 960, height: 540 })
  await page.goto(url)
  await page.waitForSelector('body[data-ready="true"]')
  await page.keyboard.press('q')
  await page.waitForSelector('body[data-scene="input"][data-ready="true"]')
  await page.evaluate(() => {
    const tick = globalThis.engineFrame
    globalThis.samples = []
    globalThis.engineFrame = (...args) => {
      const packet = tick(...args)
      samples.push({ args, command: Array.from(packet.slice(0,4)), position: packet[0] === 7 ? Array.from(packet.slice(2,5)) : null })
      return packet
    }
  })
  const frames = async () => page.evaluate(async () => {
    for (let i=0; i<3; i++) await new Promise(requestAnimationFrame)
    return samples.splice(0)
  })
  const scene = () => page.evaluate(() => document.body.dataset.scene)
  const wind = () => page.evaluate(() => document.body.dataset.wind)
  const original = await wind()
  await page.keyboard.down('w')
  await page.keyboard.down('d')
  const held = await frames()
  expect(held.some(s => s.args[6] === 9 && s.position?.[0] > 0 && s.position?.[2] < 0), 'W+D → +X, −Z')
  expect(await scene() === 'input' && await wind() === original, 'W/D kısayol çakışması yok')
  await page.keyboard.up('d')
  await page.keyboard.up('w')
  await frames()
  // Press and release synchronously so no frame can be scheduled between them.
  await page.evaluate(() => {
    for (const type of ['keydown','keyup']) dispatchEvent(new KeyboardEvent(type,{ code:'KeyA' }))
  })
  const tap = await frames()
  expect(tap.filter(s => s.args[6] === 2).length === 1 && tap.at(-1).args[6] === 0, 'Kare arası A yalnız bir kez')
  await page.mouse.move(240,270)
  await page.mouse.down()
  await page.mouse.move(244,270)
  await page.mouse.up()
  const clicks = await frames()
  const point = clicks.filter(s => s.args[9] & 1)
  expect(point.length === 1 && point[0].args[7] === 244/960 && point[0].args[8] === .5 &&
    point[0].position?.[1] > .78 && clicks.every(s => !s.args[2] && !s.args[3]), '4 px tıklama, doğru konum ve zıplama')
  await page.mouse.down()
  await page.mouse.move(249,270)
  const drag = await frames()
  expect(drag.some(s => s.args[9] === 2 && s.args[2] === 5), '5 px sürükleme ve birikmiş kamera farkı')
  await page.mouse.up()
  const up = await frames()
  expect(up.every(s => s.args[9] === 0), 'Sürükleme sonrası tıklama yok')
  await page.keyboard.down('s')
  await page.mouse.down()
  await page.mouse.move(350,310)
  await page.evaluate(() => dispatchEvent(new Event('blur')))
  const blurred = await frames()
  await page.mouse.up()
  await page.keyboard.up('s')
  expect(blurred.at(-1).args.slice(6).join() === '0,-1,-1,0', 'Odak kaybında giriş temiz')
  await frames()
  await page.evaluate(() => {
    const canvas = document.querySelector('canvas')
    for (const type of ['pointerdown','pointercancel','pointerup']) {
      canvas.dispatchEvent(new PointerEvent(type,{ isPrimary:true, pointerId:27, clientX:200, clientY:160, button:0 }))
    }
  })
  expect((await frames()).every(s => s.args[9] === 0), 'İptal edilen basış tıklama üretmedi')
  await page.mouse.move(280,200)
  await page.mouse.down()
  await page.mouse.move(300,205)
  await frames()
  await page.setViewportSize({ width: 1000, height: 560 })
  const resized = await frames()
  await page.mouse.up()
  expect(resized.at(-1).args.slice(7).join() === '-1,-1,0' &&
    (await frames()).every(s => s.args[9] === 0), 'Boyut değişince sürükleme iptal edildi')
  await page.keyboard.press('Shift+w')
  expect(await wind() !== original && await scene() === 'input', 'Shift+W rüzgâr')
  await page.keyboard.press('Shift+d')
  expect(await scene() === 'sea', 'Shift+D koy')
  await page.keyboard.press('q')
  await page.waitForSelector('body[data-scene="input"][data-ready="true"]')
  await page.keyboard.press('Shift+a')
  expect(await scene() === 'ocean', 'Shift+A okyanus')
  await page.keyboard.press('1')
  await page.waitForSelector('body[data-scene="main"][data-ready="true"]')
  await page.keyboard.press('w')
  expect(await wind() === original, 'Eski sahnede W rüzgâr')
  await page.keyboard.press('d')
  expect(await scene() === 'sea', 'Eski sahnede D koy')
  await page.keyboard.press('a')
  expect(await scene() === 'ocean', 'Eski sahnede A okyanus')
  await page.keyboard.press('q')
  await page.waitForSelector('body[data-scene="input"][data-ready="true"]')
  expect((await frames()).every(s => s.args.length === 10), 'Tek oyun çağrısında 10 sayı')
  await page.keyboard.press('Space')
  await page.waitForSelector('body[data-scene="walk"][data-ready="true"]')
  await frames()
  await page.keyboard.down('w')
  const walking = await frames()
  expect(walking.filter(s => s.command.join() === '15,0,0,-1').length === 1 &&
    await scene() === 'walk', 'Çam Geçidi açıldı, W tek hareket komutu gönderdi')
  await page.mouse.move(320,250)
  await page.mouse.down()
  await page.mouse.move(400,260,{steps:3})
  await page.mouse.up()
  await page.mouse.wheel(0,100)
  const orbit = await frames()
  expect(orbit.some(s => s.args[2]) && orbit.some(s => s.args[4]) &&
    orbit.every(s => !s.command.length), 'Yürürken sürükleme ve yakınlaştırma, ek paket yok')
  await page.keyboard.up('w')
  const stopped = await frames()
  expect(stopped.filter(s => s.command.join() === '15,0,0,0').length === 1,
    'Tuş bırakılınca tek durma komutu')
  if (errors.length) throw Error(errors.join('\n'))
  return 'U02-' + encodeURIComponent(JSON.stringify({ results, errors })) + '-end'
}

const server = createServer(serve)
server.listen(0, '127.0.0.1')
await once(server, 'listening')
const cli = process.env.PWCLI ? [process.env.PWCLI] : ['npx','--yes','--package','@playwright/cli@0.1.26','playwright-cli']
async function run(...args) {
  const { stdout } = await promisify(execFile)(cli[0], [...cli.slice(1),'--session=u02'+process.pid,...args], { timeout:90000 })
  if (stdout.includes('### Error')) throw Error(stdout.slice(0,900))
  return stdout
}
try {
  await run('open','about:blank','--browser','chrome')
  const url = 'http://127.0.0.1:'+server.address().port
  const report = await run('run-code', 'page => ('+check.toString()+')(page,'+JSON.stringify(url)+')')
  const result = report.match(/U02-(\S+?)-end/)
  assert(result, 'Eksik tarayıcı sonucu')
  const json = JSON.stringify(JSON.parse(decodeURIComponent(result[1])),null,2)+'\n'
  if (process.argv[2]) writeFileSync(process.argv[2],json)
  console.log(json)
} finally {
  server.close()
  await run('close')
}
