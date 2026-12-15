// U04 · Replay the production walk demo on Metal and WebGPU with identical time and key edges.
import assert from 'node:assert/strict'
import { execFileSync } from 'node:child_process'
import { linkSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { runInNewContext } from 'node:vm'
import { recordDistances } from './distance-web.mjs'

const dir = process.argv[2]
if (!dir) throw Error('Yeni bir çıktı dizini belirtin.')
mkdirSync(dir)
const metal = join(dir, 'metal'), shots = join(dir, 'samples')
mkdirSync(shots)
const replay = process.env.LUMA_IMAGE_BUILD
  ? join(process.env.LUMA_IMAGE_BUILD, 'distance_check') : 'target/release/examples/distance_check'
const start = runInNewContext(readFileSync('dist/game.js', 'utf8') + '\n__game.default')
const tick = start('{}', 21)
const dt = Math.fround(1 / 60)
const packets = []
const preview = process.argv.includes('--preview')
const orbit = process.argv.includes('--orbit')
const samples = process.env.LUMA_PREVIEW_FRAMES ? JSON.parse(process.env.LUMA_PREVIEW_FRAMES)
  : orbit ? [31, 65, 105, 125, 140, 150, 158, 167, 176, 187, 200, 215, 264] : [31, 66, 87, 98, 119, 141, 169, 228, 284, 325, 368, 401, 464, 505, 546]
if (process.env.LUMA_PREVIEW_FRAMES || process.env.LUMA_IMAGE_BUILD) assert(preview)
assert(samples.at(-1)===(orbit?264:546) && samples.every((n,i)=>Number.isInteger(n) && n>(samples[i-1]??-1)))
const view = new Float32Array((samples.at(-1) + 1) * 4)
const ease = i => (1 - Math.cos(Math.PI * Math.max(0, Math.min(1, (i-38)/202)))) / 2
const assets = new Set(['assets/animation/walker.glb'])
// W to the sundial, hold through contact, slide diagonally, turn back, stop.
for (let i = 0; i <= samples.at(-1); ++i) {
  const keys = orbit || i < 48 ? 0 : i < 330 ? 1 : i < 395 ? 9 : i < 452 ? 4 : i < 505 ? 6 : 0
  if (orbit) {
    const delta = ease(i) - ease(i-1)
    view[i*4] = -delta * 488
    view[i*4+1] = -delta * 16
  }
  const packet = tick(dt, Math.fround(i * dt), view[i*4], view[i*4+1], 0, 0, keys)
  if (i === 0) {
    for (let p = 0; p < packet.length;) {
      const tag = packet[p], n = packet[p + 15]
      const offset = p + 16 + ((tag & 16) ? 3 : 0)
      if ((tag & ~16) === 5) assets.add(Buffer.from(packet.subarray(offset, offset + n)).toString())
      p = offset + n
    }
  }
  const header = Buffer.alloc(8)
  header.writeUInt32LE(packet.length)
  header.writeUInt32LE(Number(!preview || samples.includes(i)), 4)
  packets.push(header, Buffer.from(new Uint8Array(packet.buffer, packet.byteOffset, packet.byteLength)))
}
const save = () => writeFileSync(join(dir, 'packets.bin'), Buffer.concat(packets))
save()
if (orbit) writeFileSync(join(dir, 'view.bin'), Buffer.from(view.buffer))
writeFileSync(join(dir, 'assets.json'), JSON.stringify([...assets]))
execFileSync(replay, ['--record', dir], { stdio: 'inherit' })
if (preview) process.exit(0)
execFileSync('ffmpeg', ['-v','error','-nostdin','-framerate','60','-start_number','32',
  '-i',join(metal, '%03d.png'),'-c:v','libx264','-crf','16','-pix_fmt','yuv420p',
  '-movflags','+faststart',join(dir,orbit ? 'orbit.mp4' : 'walk.mp4')])
for (let i = 0; i < packets.length; i += 2) packets[i].writeUInt32LE(0, 4)
for (const index of samples) {
  const png = String(index).padStart(3, '0') + '.png'
  linkSync(join(metal, png), join(shots, png))
  packets[index * 2].writeUInt32LE(1, 4)
}
save()
await recordDistances([dir])
const report = execFileSync(replay, ['--compare', shots, join(dir, 'web')], { encoding: 'utf8' })
assert.equal(report.trim().split('\n').length, samples.length + 1)
writeFileSync(join(dir, 'motion.tsv'), report)
console.log(report)
