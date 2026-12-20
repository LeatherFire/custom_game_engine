// node scripts/package-rust.mjs PROJE [--app|--web]
// Cargo projeleri yerel kod çalıştırır. Yalnız güvendiğiniz projeleri derleyin.
import { execFileSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import {
  copyFileSync, lstatSync, mkdirSync, mkdtempSync, readFileSync, readdirSync,
  realpathSync, renameSync, rmSync, writeFileSync,
} from 'node:fs'
import { dirname, join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'

const [source, mode] = process.argv.slice(2)
if (!source || source.startsWith('-') || process.argv.length > 4 ||
    ![undefined, '--app', '--web'].includes(mode)) {
  throw Error('node scripts/package-rust.mjs PROJE [--app|--web]')
}
const app = mode !== '--web'
const web = mode !== '--app'
if (app && process.platform !== 'darwin') throw Error('Uygulama paketi macOS gerektirir.')
const root = fileURLToPath(new URL('../', import.meta.url))
const stat = path => lstatSync(path, { throwIfNoEntry: false })
const text = path => readFileSync(path, 'utf8')
if (!stat(resolve(source))?.isDirectory()) throw Error('Normal bir oyun dizini seçin.')
const project = realpathSync(source)
// Ayrı Cargo.lock ve cdylib çıktıları motorun rlib dosyasını ezmemeli.
const target = join(project, 'target')
const options = { cwd: project, env: { ...process.env, CARGO_TARGET_DIR: target } }
const run = (tool, ...args) => execFileSync(tool, args, { ...options, stdio: 'inherit' })

// Her bileşeni ayrı denetle. Ara dizin bir bağlantıysa dosyaya ulaşma.
function file(base, name) {
  let current = base
  const parts = name.split('/')
  for (const [i, part] of parts.entries()) {
    if (!/^[\p{L}\p{N}_-][\p{L}\p{N}._ -]*$/u.test(part) || /[. ]$/.test(part)) {
      throw Error('Geçersiz dosya adı · ' + name)
    }
    current = join(current, part)
    const info = stat(current)
    if (!(i === parts.length - 1 ? info?.isFile() : info?.isDirectory())) {
      throw Error('Eksik dosya veya geçersiz bağlantı · ' + current)
    }
  }
  return current
}

const { title, assets } = JSON.parse(text(file(project, 'Game.json')))
if (typeof title !== 'string' || !/^[\p{L}\p{N}][\p{L}\p{N} _-]{0,79}$/u.test(title) ||
    title !== title.trim() || !Array.isArray(assets)) {
  throw Error('Game.json için geçerli bir title ve assets dizisi gerekiyor.')
}
const resources = new Map()
const unique = new Set()
for (const path of assets) {
  if (typeof path !== 'string' || !path.startsWith('assets/')) throw Error('Varlıklar assets/ altında olmalı.')
  const key = path.normalize('NFC').toLowerCase()
  if (unique.has(key)) throw Error('Yinelenen varlık · ' + path)
  unique.add(key)
  resources.set(path, file(project, path))
}
resources.set('NOTICE.md', file(project, 'NOTICE.md'))
for (const path of ['licenses/audio/THIRD-PARTY.txt', 'licenses/physics/THIRD-PARTY.txt']) {
  resources.set(path, file(root, path))
}
const manifest = file(project, 'Cargo.toml')
file(project, 'Cargo.lock')
const metadata = JSON.parse(execFileSync('cargo', [
  'metadata', '--locked', '--format-version=1', '--no-deps',
], { ...options, encoding: 'utf8' }))
const pkg = metadata.packages.find(p => p.manifest_path === manifest)
const valid = name => typeof name === 'string' && /^[A-Za-z0-9][A-Za-z0-9_-]*$/.test(name)
const lib = pkg?.targets.find(t => t.crate_types.includes('cdylib'))?.name
if (!valid(pkg?.name) || (web && !valid(lib)) ||
    (app && !pkg.targets.some(t => t.kind.includes('bin') && t.name === pkg.name))) {
  throw Error('Cargo paketinin adını, aynı adlı bin ve cdylib hedeflerini kontrol edin.')
}
const identifier = 'local.luma.' + pkg.name.replaceAll('_', '-')
const dist = join(project, 'dist')
if (!stat(dist)) mkdirSync(dist)
if (!stat(dist)?.isDirectory()) throw Error('dist normal dizin olmalı.')

function copyResources(dir) {
  for (const [name, src] of resources) {
    const dest = join(dir, name)
    mkdirSync(dirname(dest), { recursive: true })
    copyFileSync(src, dest)
  }
}

function buildApp(dir) {
  run('cargo', 'build', '--locked', '--release', '--bin', pkg.name)
  const contents = join(dir, 'Contents')
  mkdirSync(join(contents, 'MacOS'), { recursive: true })
  copyFileSync(file(target, 'release/' + pkg.name), join(contents, 'MacOS', pkg.name))
  copyResources(join(contents, 'Resources'))
  const version = pkg.version.split(/[-+]/)[0]
  const plist = join(contents, 'Info.plist')
  writeFileSync(plist, JSON.stringify({
    CFBundleName: title, CFBundleIdentifier: identifier, CFBundleExecutable: pkg.name,
    CFBundlePackageType: 'APPL', CFBundleShortVersionString: version, CFBundleVersion: version,
    CFBundleInfoDictionaryVersion: '6.0', NSHighResolutionCapable: true,
  }))
  run('plutil', '-convert', 'xml1', plist)
  run('codesign', '--force', '--sign', '-', '--timestamp=none', dir)
  run('codesign', '--verify', '--strict', dir)
}

function buildWeb(dir) {
  const html = text(file(root, 'web/rust/index.html'))
  if (!html.includes('__GAME_TITLE__')) throw Error('Web şablonunda oyun adı yok.')
  const wasm = 'wasm32-unknown-unknown'
  run('cargo', 'build', '--locked', '--release', '--lib', '--target', wasm)
  mkdirSync(dir)
  run(join(root, '.tools/wasm-bindgen'), '--target', 'web', '--out-name', 'game', '--out-dir', dir,
    file(target, wasm + '/release/' + lib + '.wasm'))
  writeFileSync(join(dir, 'index.html'), html.replaceAll('__GAME_TITLE__', title))
  copyFileSync(file(root, 'web/rust/player.js'), join(dir, 'player.js'))
  copyResources(dir)
}

// İmzalı paketin dışında bir üretim kaydı sakla. Sonradan eklenen, değişen
// veya başka bir projeye ait dosyaların üzerine otomatik yazma.
function receipt(dir) {
  if (!stat(dir)?.isDirectory()) throw Error('Çıktı dizini geçersiz · ' + dir)
  function inspect(path) {
    return readdirSync(path).sort().map(name => {
      const item = join(path, name)
      const info = stat(item)
      if (info.isDirectory()) return [name, inspect(item)]
      if (!info.isFile()) throw Error('Geçersiz paket dosyası · ' + item)
      return [name, createHash('sha256').update(readFileSync(item)).digest('hex')]
    })
  }
  return JSON.stringify({ package: pkg.name, files: inspect(dir) })
}
const outputs = []
if (app) outputs.push([title + '.app', buildApp])
if (web) outputs.push(['web', buildWeb])
function checkOutput(name) {
  const dir = join(dist, name)
  const record = join(dist, '.' + name + '.luma.json')
  if (!stat(dir) && !stat(record)) return
  if (!stat(record)?.isFile() || text(record) !== receipt(dir)) {
    throw Error('Mevcut çıktı bu projeye ait değil veya değiştirilmiş · ' + dir)
  }
}
for (const [name] of outputs) checkOutput(name)
const stage = mkdtempSync(join(dist, '.luma-'))
const moves = []
function move(from, to) {
  renameSync(from, to)
  moves.push([from, to])
}
let preserve = false
try {
  for (const [name, build] of outputs) {
    const dir = join(stage, name)
    build(dir)
    writeFileSync(join(stage, '.' + name + '.luma.json'), receipt(dir))
  }
  for (const [name] of outputs) {
    checkOutput(name)
    for (const part of [name, '.' + name + '.luma.json']) {
      const dest = join(dist, part)
      if (stat(dest)) move(dest, join(stage, 'old-' + part))
      move(join(stage, part), dest)
    }
  }
} catch (error) {
  preserve = true
  for (const [from, to] of moves.reverse()) renameSync(to, from)
  preserve = false
  throw error
} finally {
  if (!preserve) rmSync(stage, { force: true, recursive: true })
  else console.error('Önceki kopyalar saklandı · ' + stage)
}
for (const [name] of outputs) console.log('Hazır · ' + join(dist, name))
