// U02 · Replay a single game.js packet stream on Metal and WebGPU.
// Run after building game.js, the production WASM module and distance_check.
import assert from 'node:assert/strict'
import { execFileSync } from 'node:child_process'
import { linkSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { runInNewContext } from 'node:vm'
import { recordDistances } from './distance-web.mjs'

const dir = process.argv[2]
if (!dir) throw Error('Yeni bir çıktı dizini belirtin.')
mkdirSync(dir)
const metal = join(dir, 'metal')
const shots = join(dir, 'samples')
mkdirSync(shots)
const replay = 'target/release/examples/distance_check'
const start = runInNewContext(readFileSync('dist/game.js', 'utf8') + '\n__game.default')
const tick = start('{}', 20)
const dt = Math.fround(1 / 60)
const packets = []
const samples = []
// 32 static frames, W+D, S, A, W+D and two clicks. Let the ball settle.
for (let i = 0; i < 212; ++i) {
  const t = i - 32
  const keys = t < 0 ? 0 : t < 39 ? 9 : t < 84 ? 4 : t < 132 ? 2 : t < 157 ? 9 : 0
  const click = Number(t === 9 || t === 93)
  const packet = tick(dt, Math.fround(i * dt), 0, 0, 0, 0, keys, .5, .5, click)
  const header = Buffer.alloc(8)
  header.writeUInt32LE(packet.length)
  header.writeUInt32LE(1, 4)
  if (i === 31 || (t >= 0 && t % 15 === 0) || t === 179) samples.push(i)
  packets.push(header, Buffer.from(new Uint8Array(packet.buffer, packet.byteOffset, packet.byteLength)))
}
const save = () => writeFileSync(join(dir, 'packets.bin'), Buffer.concat(packets))
save()
execFileSync(replay, ['--record', dir])
execFileSync('ffmpeg', ['-v','error','-nostdin','-framerate','60','-start_number','32',
  '-i',join(metal, '%03d.png'),'-c:v','libx264','-crf','16','-pix_fmt','yuv420p',
  '-movflags','+faststart',join(dir,'controls.mp4')])
// Only read back the sampled frames in Chrome. The packets and time step stay identical.
for (let i = 0; i < packets.length; i += 2) packets[i].writeUInt32LE(0, 4)
for (const index of samples) {
  const png = String(index).padStart(3, '0') + '.png'
  linkSync(join(metal, png), join(shots, png))
  packets[index * 2].writeUInt32LE(1, 4)
}
save()
writeFileSync(join(dir, 'assets.json'), '[]')
await recordDistances([dir])
const report = execFileSync(replay, ['--compare', shots, join(dir, 'web')], { encoding: 'utf8' })
assert.equal(report.trim().split('\n').length, samples.length + 1)
writeFileSync(join(dir, 'motion.tsv'), report)
console.log(report)
