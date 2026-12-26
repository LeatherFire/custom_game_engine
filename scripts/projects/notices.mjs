// J01 · Proje kilidini ve seçilen hedefin normal bağımlılıklarını kullan.
// Araçların, testlerin ve makroların kendi bağımlılıkları oyuna bağlanmıyor.
import { execFileSync } from 'node:child_process'
import { mkdirSync, readdirSync, writeFileSync } from 'node:fs'
import { dirname, join, resolve } from 'node:path'
import { engine, stat, text } from './project.mjs'

const label = p => p.name + ' v' + p.version
const registry = 'registry+https://github.com/rust-lang/crates.io-index'

function dependencies(root, target, editor) {
  const cargo = (...args) => execFileSync('cargo', [...args, '--locked', ...(editor ? ['--features', 'editor'] : [])], {
    cwd: root, encoding: 'utf8', maxBuffer: 32 << 20,
    env: { ...process.env, CARGO_TARGET_DIR: join(root, 'target') },
  })
  const { packages } = JSON.parse(cargo('metadata', '--format-version=1', '--filter-platform', target))
  const rows = cargo('tree', '--target', target, '--prefix', 'none', '--edges', 'normal,no-proc-macro')
  const active = new Map()
  for (const row of rows.trimEnd().split('\n')) {
    const name = row.split(' (')[0]
    const matches = packages.filter(p => label(p) === name)
    if (matches.length !== 1) throw Error('Cargo paketi bulunamadı veya belirsiz · ' + name)
    const [p] = matches
    if (p.manifest_path === join(engine, 'Cargo.toml')) continue
    if (p.manifest_path === join(root, 'Cargo.toml')) continue
    if (p.source !== registry) throw Error('Harici Cargo kaynağını ve lisansını inceleyin · ' + name)
    active.set(name, p)
  }
  return active
}

// Bu sürümlerin .crate arşivlerinde lisans yok veya dosya bir üst dizine
// işaret ediyor. İncelenen kaynakları kendi revizyonlarıyla sınırla.
const gfx = 'Copyright (c) 2021 The gfx-rs developers'
const sheldon = 'Copyright (c) Steven Sheldon'
const upstream = new Map([
  ['03f1b535ca2356d4d490540e76480b0116cf7d7f', ['LICENSE.MIT', gfx]],
  ['0c978d0d46c7eaf68f6d1ecf2ea1bd03a96b7c47', ['LICENSE.MIT', gfx]],
  ['4fc083f1c6d6784577e38b0ee8dbd344481e2fd2', ['LICENSE.txt', sheldon]],
  ['5237cbf081d04ef75a1f6a207b4018e7c1ae7438', ['LICENSE.txt', sheldon]],
  ['e282618be4c3a3b9542957e0c8540e9588472ce8', ['LICENSE.txt', sheldon]],
  ['82d6c7a5b75dc0c71c3f46f87bb6c16a476f7748', ['Cargo.toml', sheldon]],
  ['642ea4a4a5853a21b55b05c34832a5f1bb1af61c', ['Cargo.toml', sheldon]],
  ['d9a3e539642bd90e07df458d226b19cdfa606863', ['LICENSE', 'Copyright (c) 2020 Steven Sheldon']],
])
// Bu iki eski arşivde .cargo_vcs_info.json da bulunmuyor.
const revisions = new Map([
  ['block v0.1.6', '642ea4a4a5853a21b55b05c34832a5f1bb1af61c'],
  ['malloc_buf v0.0.6', 'd9a3e539642bd90e07df458d226b19cdfa606863'],
])

function notice(p, mit) {
  const name = label(p)
  const dir = dirname(p.manifest_path)
  const files = readdirSync(dir).sort()
  const read = file => {
    const path = join(dir, file)
    const body = stat(path)?.isFile() && text(path).trim()
    if (!body) throw Error('Bildirim okunamadı · ' + name)
    return body
  }
  const bodies = []
  const lines = ['https://crates.io/crates/' + p.name + '/' + p.version]
  const review = () => { throw Error('Paket lisansını inceleyin · ' + name + ' · ' + p.license) }
  let license = p.license
  if (typeof license !== 'string') review()
  if (!license) review()
  if (license === 'CC0-1.0') {
    lines.push('https://creativecommons.org/publicdomain/zero/1.0/')
  } else if (/^[\w.-]+(?:(?: OR |\/)[\w.-]+)*$/.test(license) && license.split(/ OR |\//).includes('MIT')) {
    license = 'MIT'
    const file = files.find(f => /^LICENSE[-.]MIT(?:\.(txt|md))?$/i.test(f)) ??
      files.find(f => /^LICENSE(?:\.(txt|md))?$/i.test(f))
    const body = file && read(file)
    if (/Permission is hereby granted/i.test(body ?? '')) {
      bodies.push(body)
    } else {
      const revision = revisions.get(name) ?? (files.includes('.cargo_vcs_info.json') &&
        JSON.parse(read('.cargo_vcs_info.json')).git.sha1)
      if (!upstream.has(revision) || !mit) review()
      const [source, copyright] = upstream.get(revision)
      lines.push(p.repository.replace(/^http:/, 'https:') + '/blob/' + revision + '/' + source, copyright)
      bodies.push(mit)
    }
    if (p.name === 'tracing-core') bodies.push(read('src/spin/LICENSE'))
  } else if (['Apache-2.0', 'Zlib', 'Apache-2.0 AND MIT'].includes(license)) {
    bodies.push(read('LICENSE'))
    if (license === 'Apache-2.0 AND MIT') bodies.push(read('LICENSE-LIBM-MIT'))
  } else if (license === 'BSD-3-Clause OR Apache-2.0') {
    license = 'BSD-3-Clause'
    bodies.push(read('LICENSE.md'))
  } else review()
  for (const f of files.filter(f => /^(NOTICE|COPYRIGHT)\b/i.test(f))) bodies.push(read(f))
  return { lines: [name + ' · ' + license, ...lines], bodies }
}

// Her iki oyuncuya bağlı 15 paket ve dört yazı tipi. Bazı .crate
// arşivlerinde metin bulunmadığı için bildirimdeki revizyonu da doğrula.
function uiNotices(active) {
  const body = text(join(engine, 'licenses/ui/THIRD-PARTY.txt')).trim()
  const packages = new Set()
  for (const [,name,license,revision] of body.matchAll(
    /^([\w-]+ v\S+) · (.+)\nhttps:\/\/crates\.io\/crates\/[^\n]+\nhttps:\/\/github\.com\/[^\n]+\/tree\/([a-f0-9]{40})$/gm
  )) {
    const p = active.get(name)
    const source = p && join(dirname(p.manifest_path), '.cargo_vcs_info.json')
    if (!p || !stat(source)?.isFile() || JSON.parse(text(source)).git.sha1 !== revision ||
        !p.license?.replace('(MIT OR Apache-2.0)', 'Apache-2.0').split(' OR ').includes(license)) {
      throw Error('Arayüz bağımlılığını ve lisansını yeniden inceleyin · ' + name)
    }
    packages.add(name)
  }
  if (packages.size !== 15) throw Error('Arayüz paket listesi eksik veya değişmiş.')
  return {packages, body}
}

export function writeNotices(root, platform, dir, {editor=false, bundle=false}={}) {
  const target = platform === 'web' ? 'wasm32-unknown-unknown' : 'aarch64-apple-darwin'
  const active = dependencies(resolve(root), target, editor)
  const ui = uiNotices(active)
  // Mevcut ses ve fizik bildirimleri ayrıca taşınıyor. Yalnız sürüm de
  // eşleşiyorsa o belgedeki paket kaydına başvur.
  const existing = new Map()
  if (editor) {
    const file = 'Editor-Licenses.txt'
    const body = text(join(dir, file))
    for (const [name, revision] of [
      ['egui-winit v0.32.3', 'af96e0373c18477b77236e2bfc89735af007b1c2'],
      ['web-time v1.1.0', '2d200ded30bbcab66f6a4bfa277ac546685728db'],
    ]) {
      const pkg = active.get(name)
      if (pkg?.license !== 'MIT OR Apache-2.0' || !body.includes(name + ' · ') ||
          JSON.parse(text(join(dirname(pkg.manifest_path), '.cargo_vcs_info.json'))).git.sha1 !== revision) {
        throw Error('Editör bağımlılığını ve lisansını yeniden inceleyin · ' + name)
      }
      existing.set(name, name + ' · Apache-2.0 · ' + file)
    }
  }
  let mit
  for (const group of ['audio', 'physics']) {
    const file = 'licenses/' + group + '/THIRD-PARTY.txt'
    const contents = text(join(engine, file))
    const ref = bundle ? 'Luma-' + (group === 'audio' ? 'Audio' : 'Physics') + '-Licenses.txt' : file
    if (bundle && contents !== text(join(dir, ref))) throw Error('Eksik paket bildirimi · ' + ref)
    mit ??= contents.match(/^=== MIT · block2,.*? ===\n\n([\s\S]+?)\n\n=== /m)?.[1]
    for (const [, name, license] of contents.matchAll(/^([\w-]+ v\S+) · (.+)$/gm)) {
      existing.set(name, name + ' · ' + license + ' · ' + ref)
    }
  }
  const rows = [text(join(engine,'NOTICE')).trim(), text(join(engine,'LICENSE')).trim(), 'Luma · ' + target + ' · ' + active.size + ' normal Cargo bağımlılığı']
  const texts = new Map()
  for (const name of [...active.keys()].sort()) {
    if (ui.packages.has(name)) continue
    if (existing.has(name)) {
      rows.push(existing.get(name))
      continue
    }
    const { lines, bodies } = notice(active.get(name), mit)
    for (const body of bodies) {
      if (!texts.has(body)) texts.set(body, texts.size + 1)
      lines.push('[' + texts.get(body) + ']')
    }
    rows.push(lines.join(' '))
  }
  for (const [body, id] of texts) rows.push('=== [' + id + '] ===\n\n' + body)
  rows.push(ui.body)
  mkdirSync(join(dir, 'licenses'), { recursive: true })
  writeFileSync(join(dir, 'licenses/runtime.txt'), rows.join('\n\n') + '\n', { flag: 'wx' })
}
