// U03 · Record only the live callback in an isolated Chrome session.
// Run after building the game and WASM. No test hooks are installed in the player.
import assert from 'node:assert/strict'
import { execFile } from 'node:child_process'
import { once } from 'node:events'
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { createServer } from 'node:http'
import { resolve } from 'node:path'
import { promisify } from 'node:util'
import { serve } from './dev.mjs'

async function check(page, { url, screenshot, glass, door }) {
  const errors = [], results = []
  page.on('pageerror', e => errors.push(e.message))
  page.on('console', e => { if (e.type() === 'error') errors.push(e.text()) })
  await page.setViewportSize({ width: 1920, height: 1080 })
  await page.goto(url + '/?scene=car')
  await page.waitForSelector('body[data-scene="car"][data-ready="true"]')
  await page.evaluate(() => {
    const canvas = document.querySelector('canvas')
    if (devicePixelRatio !== 1 || canvas.width !== 1920 || canvas.height !== 1080 ||
        !canvas.getContext('webgpu').getConfiguration()) throw Error('1920 × 1080 WebGPU gerekli')
    const tick = globalThis.engineFrame
    globalThis.samples = []
    globalThis.engineFrame = (...args) => {
      const packet = tick(...args)
      samples.push({ args, packet: Array.from(packet) })
      return packet
    }
  })
  const frames = (count = 3) => page.evaluate(async n => {
    for (let i = 0; i < n; i++) await new Promise(requestAnimationFrame)
    return samples.splice(0)
  }, count)
  const hood = [543, 709]
  const click = async (pixel, node, name, paint) => {
    const [x, y] = pixel
    await page.mouse.click(x, y)
    const batch = await frames()
    const clicks = batch.filter(s => s.args[9] & 1)
    if (clicks.length !== 1 || batch.some(s => s.args[2] || s.args[3] ||
        (!(s.args[9] & 1) && (s.args.length !== 10 || s.packet.length)))) {
      throw Error('Tek tıklama bekleniyordu ' + JSON.stringify({ pixel, clicks }))
    }
    const { args, packet } = clicks[0]
    const hit = args[10] ?? null
    const expected = node === null ? null : '2:' + node + ':' + name
    const color = paint ? [0, Math.fround(95 / 255), Math.fround(184 / 255)] : [0, 0, 0]
    const command = expected ? [13, 2, node, Number(paint), 0, 0, 0, 0, 0, ...color, 0, 0, 0, 0] : []
    if (args.length !== (expected ? 11 : 10) || args[7] !== x / 1920 || args[8] !== y / 1080 ||
        args[9] !== 1 || hit !== expected || JSON.stringify(packet) !== JSON.stringify(command)) {
      throw Error('Beklenmeyen isabet veya komut ' + JSON.stringify({ pixel, expected, hit, args, packet }))
    }
    results.push({ pixel, hit, packet })
  }
  await frames()
  await click(hood, 44, 'BodyHood', true)
  const stable = await frames(34)
  if (stable.length < 32 || stable.some(s => s.args.length !== 10 || s.args[9] || s.packet.length)) {
    throw Error('Kaput boyandıktan sonra 32 kararlı kare gerekli')
  }
  await page.screenshot({ path: screenshot })
  await click(glass, 1, 'BodyWindshield', true)
  await click(door, 65, 'BodyDoorLColor1', true)
  // The scene selector now owns the top-left corner. A click on its label
  // cannot leak to scene.pick(), but the empty canvas below it must still hit null.
  await page.mouse.click(20, 20)
  await page.keyboard.press('Escape')
  if ((await frames()).some(s => (s.args[9] & 1) || s.packet.length)) {
    throw Error('Sahne menüsündeki tıklama oyuna sızdı')
  }
  await click([20, 90], null)
  await click(hood, 44, 'BodyHood', false)
  await click(glass, 1, 'BodyWindshield', false)
  await click(door, 65, 'BodyDoorLColor1', false)
  await page.mouse.move(...hood)
  await page.mouse.down()
  await page.mouse.move(hood[0] + 12, hood[1])
  const drag = await frames()
  await page.mouse.up()
  const up = await frames()
  if (!drag.some(s => s.args[9] === 2 && s.args[2] === 12) || up.at(-1)?.args[9] !== 0 ||
      [...drag, ...up].some(s => s.args.length !== 10 || (s.args[9] & 1) || s.packet.length)) {
    throw Error('Sürükleme yalnızca kamerayı hareket ettirmeli')
  }
  if (errors.length) throw Error(errors.join('\n'))
  const report = { scene: 'car', width: 1920, height: 1080, stableFrames: stable.length,
    screenshot: 'web.png', results, drag: { dx: 12, hit: null, packet: [] }, errors }
  return 'U03-' + encodeURIComponent(JSON.stringify(report)) + '-end'
}

const [dir, ...numbers] = process.argv.slice(2)
assert(dir && [0, 4].includes(numbers.length), 'node scripts/check-picking.mjs DIZIN [camX camY kapiX kapiY]')
const points = numbers.length ? numbers.map(Number) : [790, 492, 1209, 642]
assert(points.every((n, i) => Number.isInteger(n) && n >= 0 && n < (i % 2 ? 1080 : 1920)), 'Geçersiz piksel')
mkdirSync(dir, { recursive: true })
const screenshot = resolve(dir, 'web.png')
const server = createServer(serve)
server.listen(0, '127.0.0.1')
await once(server, 'listening')
const cli = process.env.PWCLI ? [process.env.PWCLI] : ['npx','--yes','--package','@playwright/cli@0.1.26','playwright-cli']
async function run(...args) {
  const { stdout } = await promisify(execFile)(cli[0], [...cli.slice(1),'--session=u03'+process.pid,...args], { timeout: 90000 })
  if (stdout.includes('### Error')) throw Error(stdout.slice(0, 1200))
  return stdout
}
try {
  await run('open', 'about:blank', '--browser', 'chrome')
  const options = { url: 'http://127.0.0.1:' + server.address().port, screenshot,
    glass: points.slice(0, 2), door: points.slice(2) }
  const output = await run('run-code', 'page => (' + check.toString() + ')(page,' + JSON.stringify(options) + ')')
  const result = output.match(/U03-(\S+?)-end/)
  assert(result, 'Eksik tarayıcı sonucu')
  const png = readFileSync(screenshot)
  assert.equal(png.readUInt32BE(16), 1920)
  assert.equal(png.readUInt32BE(20), 1080)
  const json = JSON.stringify(JSON.parse(decodeURIComponent(result[1])), null, 2) + '\n'
  writeFileSync(resolve(dir, 'browser.json'), json)
  console.log(json)
} finally {
  server.close()
  await run('close')
}
