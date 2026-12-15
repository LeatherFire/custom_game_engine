// S01 · Cargo önbelleğindeki sürümleri kullanır. Derleme ve ağ erişimi gerekmez.
import { execFileSync } from 'node:child_process'
import { mkdirSync, readFileSync, readdirSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

const root = fileURLToPath(new URL('../', import.meta.url))
const output = join(root, 'licenses/audio/THIRD-PARTY.txt')
const targets = ['aarch64-apple-darwin', 'wasm32-unknown-unknown']
const crates = new Map()
for (const target of targets) {
  const { packages, resolve } = JSON.parse(execFileSync('cargo', [
    'metadata', '--format-version', '1', '--locked', '--offline', '--filter-platform', target,
  ], { cwd: root, encoding: 'utf8', maxBuffer: 16 << 20 }))
  const deps = new Map(resolve.nodes.map(n => [n.id, n.deps]))
  const byId = new Map(packages.map(p => [p.id, p]))
  const seen = new Set()
  function visit(id) {
    if (seen.has(id)) return
    seen.add(id)
    const p = byId.get(id)
    crates.set(p.name + ' v' + p.version, p)
    for (const dep of deps.get(id)) {
      if (dep.dep_kinds.some(k => k.kind !== 'dev')) visit(dep.pkg)
    }
  }
  visit(deps.get(resolve.root).find(d => d.name === 'kira').pkg)
}

const apache = new Set(['Apache-2.0', 'MIT OR Apache-2.0', 'MIT/Apache-2.0', 'Apache-2.0 OR MIT',
  'BSD-2-Clause OR MIT OR Apache-2.0', 'Zlib OR Apache-2.0 OR MIT'])
function choice(license) {
  if (apache.has(license)) return 'Apache-2.0'
  if (license === '(MIT OR Apache-2.0) AND Unicode-3.0') return 'Apache-2.0 AND Unicode-3.0'
  if (license === 'MIT' || license === 'MPL-2.0') return license
  throw Error('Ses lisansını incele · ' + license)
}

// Bu .crate arşivlerinde ana deponun lisans dosyası yok. Yeni bir sürümde
// bildirimleri ilgili kaynaktan yeniden doğrula. objc2 LICENSE.md, dört MIT
// paketinde OSI metnine yönlendiriyor ve ayrı bir telif satırı vermiyor.
const upstream = new Map([
  ['b0325713c2cf090f980b46246505509f838d48f5', ['tesselode/kira', 'Copyright 2021 Andrew Minnich']],
  ['97c3bb9b2363c0b46ac1633858bf1054fd02a980', ['RustAudio/dasp', 'Copyright 2016 RustAudio Developers']],
])
const objc = new Set([
  'b4167b582b2f75f9a1be75495c41b765344fd03c', '8852b424193ca41602281b3d7540d7c8ed51e49a',
  '7b1abfd750a2cacaea71d6a56ecfb83cb7de560b', '8d214f5477365ffcbcbb7de058c86ed9a518efb7',
  'd7d2fa23ceaa5e6096c923b081040e5d81b3b9df',
])
const lock = readFileSync(join(root, 'Cargo.lock'), 'utf8').split('[[package]]')
const rows = [], texts = []
for (const key of [...crates.keys()].sort()) {
  const { name, version, manifest_path, license, authors } = crates.get(key)
  const dir = dirname(manifest_path)
  const read = file => readFileSync(join(dir, file), 'utf8').replaceAll('\r\n', '\n')
  const selected = choice(license)
  const lines = [key + ' · ' + selected, 'https://crates.io/crates/' + name + '/' + version]
  const include = (file, body = read(file)) => texts.push([key + ' / ' + file, body])
  const files = readdirSync(dir).sort()
  const licenses = files.filter(f => /^LICENSE(?:-(?:APACHE|MIT))?(?:\.txt)?$/.test(f))
  if (!licenses.length) {
    const { git } = JSON.parse(read('.cargo_vcs_info.json'))
    if (objc.has(git.sha1)) {
      lines.push('https://github.com/madsmtm/objc2/blob/' + git.sha1 + '/LICENSE.md')
      if (authors.length) lines.push('Cargo.toml · ' + authors.join(', '))
    } else {
      if (!upstream.has(git.sha1)) throw Error('Eksik lisans dosyası · ' + key)
      const [repo, notice] = upstream.get(git.sha1)
      lines.push('https://github.com/' + repo + '/blob/' + git.sha1 + '/LICENSE-APACHE', notice)
    }
  } else if (selected === 'MPL-2.0') {
    const entry = lock.find(e => e.includes('name = "' + name + '"\nversion = "' + version + '"'))
    const [, hash] = entry.match(/^checksum = "([0-9a-f]{64})"$/m)
    lines.push('Değiştirilmemiş kaynak kodu · Source code under MPL-2.0',
      'https://crates.io/api/v1/crates/' + name + '/' + version + '/download', 'SHA-256 · ' + hash)
    include('LICENSE')
  } else if (selected === 'MIT') {
    include('LICENSE')
    if (name === 'mint') {
      const mit = read('LICENSE')
      texts.push(['MIT · block2, objc2, objc2-encode, objc2-foundation · https://opensource.org/license/MIT',
        mit.slice(mit.indexOf('Permission is hereby granted'))])
    }
  } else {
    if (name === 'cpal') texts.unshift(['Apache-2.0 · ' + key + ' / LICENSE', read('LICENSE')])
    if (selected.includes('Unicode-3.0')) include('LICENSE-UNICODE')
    const copyright = /^Copyright (?:\(c\) |\d).*$/gm
    for (const file of licenses) lines.push(...(read(file).trimStart().replace(/^ +/gm, '').match(copyright) ?? []))
    for (const file of readdirSync(join(dir, 'src'), { recursive: true }).sort()) {
      if (!file.endsWith('.rs')) continue
      const source = read(join('src', file)).replace(/^\/\/ ?/gm, '')
      for (const match of source.matchAll(copyright)) {
        lines.push(match[0].endsWith('See the COPYRIGHT')
          ? source.slice(match.index).split('\n').slice(0, 3).join('\n') : match[0])
      }
    }
  }
  for (const file of files.filter(f => /^NOTICE\b/i.test(f))) include(file)
  rows.push([...new Set(lines)].join('\n'))
}
if (!texts[0][0].startsWith('Apache-2.0') || !texts.some(([title]) => title.startsWith('MIT · '))) {
  throw Error('Eksik ortak ses lisansı')
}
const result = [
  'Luma · Kira ve geçişli ses bağımlılıkları',
  'Hedefler · ' + targets.join(', '),
  'Normal ve derleme bağımlılıkları · ' + rows.length + ' paket\n' +
    'Paket başlığında kullanılan lisans seçeneği belirtilmiştir. Lisans metinleri dizinden sonra yer alır.\n' +
    'Üretim · node scripts/audio-licenses.mjs',
  ...rows, ...texts.map(([title, body]) => '=== ' + title + ' ===\n\n' + body.trimEnd()),
].join('\n\n') + '\n'
if (process.argv.includes('--check')) {
  if (readFileSync(output, 'utf8') !== result) throw Error('Ses lisanslarını güncelle')
} else {
  mkdirSync(dirname(output), { recursive: true })
  writeFileSync(output, result)
}
console.log(rows.length + ' paket · licenses/audio/THIRD-PARTY.txt')
