// N02 · Metal ve macOS sistem yazı tipleri. Girdi check-transitions.mjs çıktısıdır.
import assert from 'node:assert/strict'
import { execFileSync } from 'node:child_process'
import { mkdirSync, readFileSync, readdirSync, linkSync, writeFileSync } from 'node:fs'
import { join, resolve } from 'node:path'

const binary = 'target/release/examples/distance_check'
assert(process.argv.length === 3, 'node scripts/transition-video.mjs DİZİN')
const root = resolve(process.argv[2]), out = join(root, 'video')
const controls = readFileSync(join(root, 'commands.tsv'), 'utf8').trim().split('\n').slice(1)
  .map(row => row.split('\t')).filter(row => row[0] === '100000')
assert.deepEqual(controls.map(row => row[4]), ['Glide', 'Flight', 'Glide', 'Flight'])
const [a,b,c,d] = controls.map(row => Number(row[1]))
assert(controls.every(row => row[5] === '0.35' && row[6] === '0'))
mkdirSync(out)

for (const mode of ['cut', 'smooth']) {
  const source = join(root, '100000', mode)
  const dest = join(out, mode)
  mkdirSync(dest)
  // Yalnızca kaydetme bayrağını değiştir. Zaman, giriş ve kamera aynı kalsın.
  const packets = readFileSync(join(source, 'packets.bin'))
  for (let i = 0; i < packets.length; i += 8 + packets.readUInt32LE(i) * 4) packets.writeUInt32LE(1, i+4)
  writeFileSync(join(dest, 'packets.bin'), packets)
  execFileSync(binary, ['--record', dest], {stdio:'inherit'})
  const subset = join(dest, 'subset')
  mkdirSync(subset)
  const frames = readdirSync(join(source, 'metal')).filter(name => name.endsWith('.png'))
  for (const name of frames) linkSync(join(dest, 'metal', name), join(subset, name))
  const table = execFileSync(binary, ['--compare', subset, join(source,'metal')], {encoding:'utf8'})
  writeFileSync(join(out, 'replay-' + mode + '.tsv'), table)
  const rows = table.trim().split('\n').slice(1).map(row => row.split('\t'))
  assert(rows.length === frames.length && rows.every((r,i) => +r[1] < .05 && (!i || +r[6] < .1)))
}

const labels = [
  ['Anlık geçiş',36,24,31,'white',true],
  ['0 sn','924-tw',27,26,'0xB9CAD3'],
  ['Yumuşak geçiş',996,24,31,'0x9DEED6',true],
  ['0,35 sn','1884-tw',27,26,'0x9DEED6'],
  ['LUMA    /    TURNA GÖLETİ',36,1039,19,'0xA5BAC7',true],
  ['Yarı hızda oynatım','1884-tw',1037,22,'0xA5BAC7'],
  ['Hedef   /   Kanat çırpma','(w-tw)/2',1036,23,'white',true,
    `lt(n,${a})+between(n,${b},${c-1})+gte(n,${d})`],
  ['Hedef   /   Süzülme','(w-tw)/2',1036,23,'0x9DEED6',true,
    `between(n,${a},${b-1})+between(n,${c},${d-1})`],
].map(([text,x,y,size,color,bold,when]) => {
  const font = '/System/Library/Fonts/Supplemental/Arial' + (bold ? ' Bold' : '') + '.ttf'
  return `drawtext=fontfile='${font}':text='${text}':x=${x}:y=${y}:fontsize=${size}:fontcolor=${color}`
    + (when ? `:enable='${when}'` : '')
})
const crop = 'crop=960:940:748:0'
const filters = [
  `[0:v]${crop}[a];[1:v]${crop}[b];[a][b]hstack`,
  'pad=1920:1080:0:80:color=0x0E181F',
  'drawbox=x=959:y=80:w=2:h=940:color=0x0E181F:t=fill',
  ...labels,
]
execFileSync('ffmpeg', ['-loglevel', 'error', '-nostdin',
  ...['cut', 'smooth'].flatMap(mode => ['-framerate','30','-i',join(out,mode,'metal','%03d.png')]),
  '-filter_complex', filters.join(','), '-an', '-c:v','libx264', '-crf','16','-preset','veryfast',
  '-threads','4','-movflags','+faststart','-pix_fmt','yuv420p',join(out,'compare.mp4'),
], {stdio:'inherit'})
