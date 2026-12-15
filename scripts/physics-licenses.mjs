// Derleme için gereken iki hedefin Cargo önbelleği dolduktan sonra çevrimdışı çalışır.
import { execFileSync } from 'node:child_process'
import { mkdirSync, readFileSync, readdirSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

const root = fileURLToPath(new URL('../', import.meta.url))
const output = join(root, 'licenses/physics/THIRD-PARTY.txt')
const targets = ['aarch64-apple-darwin', 'wasm32-unknown-unknown']
function cargo(cmd, ...args) {
  return execFileSync('cargo', [cmd, '--locked', '--offline', ...args], {
    cwd: root, encoding: 'utf8', maxBuffer: 16 * 1024 * 1024,
  })
}

// metadata tek başına isteğe bağlı paketleri de içerebiliyor. Gerçek bağımlılık
// ağacını cargo tree ile seç, yerel yolları ve lisansları metadata'dan oku.
const crates = new Map()
for (const target of targets) {
  const { packages } = JSON.parse(cargo('metadata', '--filter-platform', target, '--format-version', '1'))
  const tree = cargo('tree', '-p', 'rapier3d-f64', '--target', target, '--edges', 'normal,build', '--prefix', 'none')
  for (const line of tree.trim().split('\n')) {
    const key = line.split(' (')[0]
    if (crates.has(key)) continue
    const matches = packages.filter(p => p.name + ' v' + p.version === key)
    if (matches.length !== 1) throw Error('Paket bulunamadı veya belirsiz: ' + key)
    crates.set(key, matches[0])
  }
}

// “OR” sunan paketlerde ortak Apache metnini tercih et. Yeni bir koşulun
// sessizce atlanmaması için yalnızca incelenmiş ifadeleri kabul et.
function choice(license) {
  if (['Apache-2.0', 'MIT OR Apache-2.0', 'Apache-2.0 OR MIT', 'MIT/Apache-2.0',
    'Zlib OR Apache-2.0 OR MIT'].includes(license)) return 'Apache-2.0'
  if (license === '(MIT OR Apache-2.0) AND Unicode-3.0') return 'Apache-2.0 AND Unicode-3.0'
  if (license === 'MIT' || license === 'Unlicense OR MIT') return 'MIT'
  if (license === 'Zlib') return license
  throw Error('Lisansı incele: ' + license)
}

// Bu sürümlerde ana deponun lisansı .crate arşivine girmiyor.
// Yeni bir sürümde kaynak dosyayı tekrar incelemeden bildirimleri kullanma.
const external = new Map([
  ['475caa3ff4646fd9a796b67d14116256f4962bc7', ['LICENSE', 'Copyright 2020 Sébastien Crozet']],
  ['3383f51cbbe9af70565427e7a66c605e1557c1fc', ['LICENSE', 'Copyright 2020 Sébastien Crozet']],
  ['8271551172eb6fa4cba47369aedd93790c623df9', ['LICENSE-APACHE']],
  ['72ca121d1c0f835e1a3bb975d45fd1b115da1b95', ['LICENSE-APACHE']],
])
const rows = []
const texts = []
// matrixmultiply 0.3.11 bildirimindeki özgün yazımı da koru.
const copyright = /^(?:Copyright|Copyirhgt) (?:\(c\) |\d).*$/gm
for (const key of [...crates.keys()].sort()) {
  const { name, version, manifest_path, license, repository } = crates.get(key)
  const dir = dirname(manifest_path)
  const read = file => readFileSync(join(dir, file), 'utf8').replaceAll('\r\n', '\n')
  const include = (file, body = read(file)) => {
    texts.push([key + ' / ' + file, body])
  }
  const selected = choice(license)
  const lines = [key + ' · ' + selected, 'https://crates.io/crates/' + name + '/' + version]
  const files = readdirSync(dir).sort()
  if (selected.startsWith('Apache')) {
    const licenses = files.filter(f => /^LICENSE(?:-(?:APACHE|MIT))?(?:\.txt)?$/.test(f))
    if (licenses.length === 0) {
      const { git } = JSON.parse(read('.cargo_vcs_info.json'))
      if (!external.has(git.sha1)) throw Error('Kaynak lisansını incele: ' + key)
      const [filename, ...notices] = external.get(git.sha1)
      lines.push(repository + '/blob/' + git.sha1 + '/' + filename, ...notices)
    }
    for (const file of licenses) lines.push(...(read(file).replace(/^ +/gm, '').match(copyright) ?? []))
    for (const file of readdirSync(join(dir, 'src'), { recursive: true }).sort()) {
      if (!file.endsWith('.rs')) continue
      // Bazı Rust projesi üstbilgileri üç satıra yayılır.
      const source = read(join('src', file)).replace(/^\/\/ ?/gm, '')
      for (const match of source.matchAll(copyright)) {
        const line = match[0]
        lines.push(line.endsWith('See the COPYRIGHT')
          ? source.slice(match.index).split('\n').slice(0, 3).join('\n') : line)
      }
    }
    if (name === 'static_assertions') texts.unshift(['Apache-2.0 · ' + key + ' / LICENSE-APACHE', read('LICENSE-APACHE')])
    if (selected.includes('Unicode-3.0')) include('LICENSE-UNICODE')
  } else {
    include(files.find(f => /^LICENSE(?:-MIT)?(?:\.txt)?$/.test(f)))
  }
  for (const file of files.filter(f => /^NOTICE\b/i.test(f))) include(file)

  // Üç Parry dosyasının ortak V-HACD bildirimi ve libm'in ek izinleri.
  if (name === 'parry3d-f64') {
    const file = 'src/transformation/vhacd/vhacd.rs'
    include(file, read(file).match(/^\/\/ >.*$/gm).join('\n').replace(/^\/\/ > ?/gm, ''))
  }
  if (name === 'libm') {
    for (const math of ['exp2', 'acos', 'exp', 'k_tan', 'cbrt']) {
      const file = 'src/math/' + math + '.rs'
      const header = read(file).split('\n\n')[0]
      include(file, header.split('\n/* ' + math + '(')[0])
    }
  }
  rows.push([...new Set(lines)].join('\n'))
}

if (!texts[0][0].startsWith('Apache-2.0')) throw Error('Ortak Apache-2.0 metni eksik')
const result = [
  'Luma · Rapier 3D ve geçişli bağımlılıkları',
  'Hedefler · ' + targets.join(', '),
  'Normal ve derleme bağımlılıkları · ' + rows.length + ' paket\n' +
    'Paket başlığında kullanılan lisans seçeneği belirtilmiştir.\n' +
    'Ortak Apache-2.0 metni dizinden sonra yer alır.\n' +
    'Üretim · node scripts/physics-licenses.mjs',
  ...rows,
  ...texts.map(([title, body]) => '=== ' + title + ' ===\n\n' + body.trimEnd()),
].join('\n\n') + '\n'

if (process.argv.includes('--check')) {
  if (readFileSync(output, 'utf8') !== result) throw Error('Fizik lisanslarını güncelle')
} else {
  mkdirSync(dirname(output), { recursive: true })
  writeFileSync(output, result)
}
console.log(rows.length + ' paket · licenses/physics/THIRD-PARTY.txt')
