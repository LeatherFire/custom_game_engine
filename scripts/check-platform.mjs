// Run with npm run test:platform. No browser dependency is linked into the engine.
import { execFile, execFileSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import { once } from 'node:events'
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, writeFileSync } from 'node:fs'
import { createServer } from 'node:http'
import { join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { parseArgs, promisify } from 'node:util'
import { serve } from './dev.mjs'

const standard = ['main', 'lantern', 'nature', 'atelier']
const waterViews = new Map([
  ['lake', 'Göl · manzara 00 / su hizası 12 / sığ kıyı 36'],
  ['river', 'Nehir · manzara 00 / su hizası 06 / akıntı 12 / kıyı 36'],
  ['sea', 'Ege Koyu · manzara 00 / dalgalar 06 / tepeden 12 / ıslak kum 36'],
  ['ocean', 'Açık Okyanus · manzara 00 / su hizası 06 / yüksekten 12 / uzak ufuk 36'],
])
const namedViews = new Map([
  ...waterViews,
  ['car', 'Otomobil · yakın 00 / uzak 12 / yeniden yakın 24 / yandan 36'],
  ['valley', 'Dağ Vadisi · manzara 00 / yamaç 06 / kıyı 12 / yüksekten 36'],
])
const phases = ['still', ...Array(12).fill('forward'), ...Array(12).fill('return'),
  ...Array(4).fill('pause'), 'cut', ...Array(7).fill('settle')]
const execute = promisify(execFile)
const run = (file, ...args) => execFileSync(file, args, { stdio: 'inherit' })
const read = path => readFileSync(path, 'utf8')

// Runs in an isolated Playwright CLI session. Wait for the exact frame and
// a paint, never advance the simulation by the wall time of a screenshot.
async function capture(page, { origin, scene, steps, out, dry, staticLod, stream }) {
  const errors = []
  const consoleMessage = m => {
    if (m.type() === 'error') errors.push(m.text())
  }
  const pageError = e => errors.push(String(e))
  page.on('console', consoleMessage)
  page.on('pageerror', pageError)
  try {
    await page.setViewportSize({ width: 1920, height: 1080 })
    await page.goto(origin + '/?capture=1&step=1&scene=' + scene +
      (dry ? '&water=off' : '') + (staticLod ? '' : '&staticLod=off') + (stream ? '' : '&stream=off'))
    for (const [i, step] of steps.entries()) {
      if (i) {
        await page.evaluate(({ input, camera }) => {
          if (camera.length) {
            // Match this frame's native pose without changing the live game.
            const frame = globalThis.engineFrame
            globalThis.engineFrame = (...args) => {
              globalThis.engineFrame = frame
              const packet = frame(...args)
              const next = new Float32Array(packet.length + camera.length)
              next.set(packet)
              next.set(camera, packet.length)
              return next
            }
          }
          dispatchEvent(new CustomEvent('luma-step', { detail: input }))
        }, step)
      }
      await page.waitForSelector('body[data-capture-frame="' + (32 + i) + '"]', { timeout: 25000 })
      if (errors.length) throw Error(errors.join('\n'))
      if (!i) {
        const valid = await page.evaluate(({ name, water, rigid }) => {
          const canvas = document.querySelector('canvas')
          const info = document.body.dataset
          return canvas.width === 1920 && canvas.height === 1080 && devicePixelRatio === 1 &&
            info.scene === name && info.ready === 'true' && info.gi === 'hybrid' && info.profile === 'off' &&
            info.reflections === 'local' && info.glass === 'on' && info.wind === 'on' && info.water === water && info.sky === 'dynamic' &&
            info.lod === 'on' && info.staticLod === rigid && info.occlusion === 'on' &&
            info.impostors === 'on' && info.fog === 'volume' && info.dof === 'off'
        }, { name: scene, water: dry ? 'off' : 'on', rigid: staticLod ? 'on' : 'off' })
        if (!valid) throw Error('Unexpected scene settings or resolution')
      }
      await page.screenshot({ path: out + '/' + scene + '-' + String(i).padStart(2, '0') + '.png' })
    }
    if (errors.length) throw Error(errors.join('\n'))
    return 'Captured ' + scene + ' ' + steps.length
  } finally {
    page.off('console', consoleMessage)
    page.off('pageerror', pageError)
  }
}

export function parseRoute(text, scene) {
  const steps = text.trim().split('\n').map((line, i) => {
    const [index, phase, ...values] = line.split('\t')
    const commands = values.map(Number)
    const camera = commands.slice(4)
    // Lake moves by orbit, all other named routes use explicit native poses.
    const pose = namedViews.has(scene) && (phase === 'cut' ||
      (scene !== 'lake' && (phase === 'forward' || phase === 'return')))
    if (+index !== i || phase !== phases[i] || values.length !== (pose ? 20 : 4) ||
        !commands.every(Number.isFinite) || (pose && (camera[0] !== 6 ||
          camera[15] !== 0 || commands.slice(0, 4).some(v => v !== 0)))) throw Error('Invalid camera path')
    return {input: commands.slice(0, 4), camera}
  })
  if (steps.length !== phases.length) throw Error('Incomplete camera path')
  return steps
}

export async function recordWeb(dir, scenes = standard, dry = false, staticLod = true, stream = true) {
  const steps = parseRoute(read(join(dir, 'route.tsv')), scenes[0])
  await captureFrames(join(dir, 'web'), scenes, steps, { dry, staticLod, stream })
}

export async function captureFrames(out, scenes, steps, { dry = false, staticLod = true, stream = true, handler = serve } = {}) {
  mkdirSync(out)
  return withChrome(handler, async (command, origin) => {
    for (const scene of scenes) {
      const data = JSON.stringify({ origin, scene, steps, out, dry, staticLod, stream })
      const result = await command('run-code', 'page => (' + capture.toString() + ')(page,' + data + ')')
      const marker = 'Captured ' + scene + ' ' + steps.length
      if (!result.includes(marker)) throw Error(result.slice(0, 600))
      console.log('WebGPU ·', marker)
    }
  })
}

export async function withChrome(handler, visit) {
  const server = createServer(handler)
  server.listen(0, '127.0.0.1')
  await once(server, 'listening')
  const origin = 'http://127.0.0.1:' + server.address().port
  const session = 'luma' + process.pid
  const cli = process.env.PWCLI ? [process.env.PWCLI] : ['npx', '--yes', '--package', '@playwright/cli@0.1.26', 'playwright-cli']
  const command = async (...args) => {
    const { stdout } = await execute(cli[0], [...cli.slice(1), '--session', session, ...args], { timeout: 120000 })
    if (stdout.includes('### Error')) throw Error(stdout.slice(0, 900))
    return stdout
  }
  try {
    await command('open', 'about:blank', '--browser', 'chrome')
    return await visit(command, origin)
  } finally {
    server.close()
    await command('close')
  }
}

function verifyBuild(binary, wasm) {
  const sources = readdirSync('src', { recursive: true }).filter(p => p.endsWith('.wgsl')).sort()
  for (const file of [binary, wasm]) {
    const bytes = readFileSync(file)
    const missing = sources.filter(p => !bytes.includes(readFileSync(join('src', p))))
    if (missing.length) throw Error('Shader source mismatch in ' + file + ' · ' + missing.join(', '))
  }
  return sources.length
}

export function summarize(rows) {
  const moving = rows.filter(r => r.phase === 'forward' || r.phase === 'return' || r.phase === 'cut')
  const mean = (values, key) => values.reduce((a,r) => a + r[key], 0) / values.length
  if (rows.length !== phases.length || rows.some((r,i) =>
    r.frame !== i || r.phase !== phases[i] || r.scene !== rows[0].scene)) {
    throw Error('Eksik veya sırasız kare')
  }
  for (const row of rows) {
    const values = [row.mae, row.gt3, row.gt10, row.gt32]
    if (row.frame) values.push(row.temporal, row.lag)
    if (values.some(value => !Number.isFinite(value) || value < 0) ||
        row.gt3 > 1920 * 1080 || row.gt3 < row.gt10 || row.gt10 < row.gt32) {
      throw Error('Geçersiz ölçüm · ' + row.scene + ' ' + row.frame)
    }
  }
  const lagged = moving.find(r => r.mae >= r.lag)
  if (lagged) throw Error('Kare sırasını kontrol edin · ' + lagged.scene + ' ' + lagged.frame)
  return {
    still: rows[0].mae,
    rgb: mean(rows, 'mae'),
    temporal: mean(rows.slice(1), 'temporal'),
    worst: rows.reduce((a,r) => r.mae > a.mae ? r : a).frame,
    counts: [3, 10, 32].map(limit => rows.reduce((n,r) => n + r['gt' + limit], 0)),
  }
}

export function review(dir, scenes = standard, bank = false) {
  const [header, ...lines] = read(join(dir, 'metrics.tsv')).trimEnd().split('\n')
  const keys = header.split('\t')
  const details = read(join(dir, 'details.jsonl')).trimEnd().split('\n')
  if (lines.length !== scenes.length * phases.length || details.length !== lines.length) throw Error('Eksik ölçüm')
  const rows = lines.map((line, i) => {
    const fields = line.split('\t')
    const frame = Object.fromEntries(keys.map((key,j) => {
      if (key === 'scene' || key === 'phase') return [key, fields[j]]
      if ((key === 'temporal' || key === 'lag') && fields[j] === '' && fields[1] === '0') return [key, null]
      if (!fields[j] || !Number.isFinite(+fields[j])) throw Error('Geçersiz ölçüm · ' + key)
      return [key, +fields[j]]
    }))
    const [markers, metal, web] = JSON.parse(details[i])
    const peak = Math.max(...metal.map((v,c) => Math.abs(v - web[c])))
    if (peak !== frame.peak || markers.length !== Math.min(frame.gt3, 4096)) throw Error('Piksel kaydı uyuşmuyor')
    return { ...frame, markers, metal, web }
  })
  const data = {}
  for (const scene of scenes) {
    const frames = rows.filter(r => r.scene === scene)
    const stats = summarize(frames)
    data[scene] = {frames,stats}
    console.log(scene, '· RGB', stats.rgb.toFixed(6), '· hareket', stats.temporal.toFixed(6),
      '· en yüksek ortalama fark', stats.worst, '· eşikleri aşanlar', stats.counts.join('/'))
  }
  const out = join(dir, 'review')
  // The archived comparison viewer has four fixed tabs. Named routes have
  // their own raw pairs, contact sheets and metrics, without that viewer.
  const view = bank ? 'Dağ Vadisi · manzara 00 / kıyı 06 / su hizası 12 / yakın plan 36'
    : namedViews.get(scenes[0])
  if (view) {
    console.log(view, '·', join(dir, 'metrics.tsv'))
    return data[scenes[0]]
  }
  writeFileSync(join(out, 'frames.js'), 'const captures = ' + JSON.stringify(data) + '\n')
  copyFileSync('output/platform/index.html', join(out, 'index.html'))
  console.log('Karşılaştırma ·', join(out, 'index.html'))
}

export function platformArgs(args) {
  const { values } = parseArgs({args, options: {
    scene: {type: 'string'}, 'no-build': {type: 'boolean'}, dry: {type: 'boolean', default: false},
    bank: {type: 'boolean'},
  }})
  if (values.bank && values.scene !== 'valley') throw Error('--bank yalnızca --scene valley ile kullanılabilir')
  if ((values.scene !== undefined && !namedViews.has(values.scene)) || (values.dry && !waterViews.has(values.scene))) {
    throw Error('Seçenekler · [--scene ' + [...namedViews.keys()].join('|') + '] [--no-build] · --dry yalnızca su sahnelerinde')
  }
  return values
}

// Check that the entire comparison, including all repeat runs for LOD,
// uses exactly the same code, shaders and assets.
export function platformBuild(skipBuild) {
  if (process.platform !== 'darwin') throw Error('Metal ölçümü için macOS gerekir.')
  process.chdir(fileURLToPath(new URL('../', import.meta.url)))
  process.env.CARGO_BUILD_JOBS ??= '2'
  const target = JSON.parse(execFileSync('cargo', ['metadata', '--locked', '--format-version=1', '--no-deps'])).target_directory
  const executable = 'release/examples/platform_check'
  const binary = join(target, executable)
  const wasm = join(target, 'wasm32-unknown-unknown/release/luma_engine.wasm')
  const local = '.tools/wasm-bindgen'
  if (!skipBuild) {
    run(process.execPath, 'scripts/bundle.mjs')
    run('cargo', 'build', '--locked', '--release', '--example', 'platform_check')
    run('cargo', 'build', '--locked', '--release', '--lib', '--target', 'wasm32-unknown-unknown')
    run(existsSync(local) ? local : 'wasm-bindgen', '--target', 'web', '--out-dir', 'dist', '--out-name', 'luma', wasm)
  }
  const shaderCount = verifyBuild(binary, 'dist/luma_bg.wasm')
  const hash = path => createHash('sha256').update(readFileSync(path)).digest('hex')
  const models = readdirSync('assets', { recursive: true }).filter(p => p.endsWith('.glb')).sort()
  const files = ['dist/game.js', 'dist/host.js', 'web/app.js', 'dist/luma.js', 'dist/luma_bg.wasm', binary,
    ...models.map(model => join('assets', model))]
  const hashes = files.map(hash)
  return { binary, verify(dir) {
    if (files.some((f,i) => hash(f) !== hashes[i])) throw Error('Build changed during capture')
    const records = files.map((f,i) => hashes[i] + '  ' + (f===binary ? 'target/'+executable : f))
    writeFileSync(join(dir, 'build.txt'), [shaderCount + ' WGSL', ...records].join('\n') + '\n')
  }}
}

async function main() {
  const values = platformArgs(process.argv.slice(2))
  const scenes = values.scene ? [values.scene] : standard
  const args = values.scene ? ['--' + values.scene] : []
  if (values.bank) args.push('--bank')
  const { binary, verify } = platformBuild(values['no-build'])
  mkdirSync('output/playwright', { recursive: true })
  const dir = mkdtempSync('output/playwright/platform-frames-' + (values.dry ? 'dry-' : values.bank ? 'bank-' : ''))
  console.log('Kayıtlar ·', dir)
  run(binary, '--record', dir, ...args, ...(values.dry ? ['--dry'] : []))
  await recordWeb(dir, scenes, values.dry)
  verify(dir)
  run(binary, '--compare', dir, ...args)
  review(dir, scenes, values.bank)
}
if (process.argv[1] === fileURLToPath(import.meta.url)) await main()
