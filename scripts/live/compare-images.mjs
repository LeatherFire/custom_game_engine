// H06 · Reuse the exact inputs from scripts/walk-motion.mjs DIR --preview [--orbit].
// --capture DIR [DIR ...] records the installed dist/luma_bg.wasm, in order.
// --compare BEFORE AFTER writes one TSV row per paired WebGPU screenshot.
import assert from 'node:assert/strict'
import { execFileSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import { existsSync, readFileSync, readdirSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { recordDistances } from '../distance-web.mjs'

const sha = bytes => createHash('sha256').update(bytes).digest('hex')
const hash = path => sha(readFileSync(path))
const shots = dir => readdirSync(dir).filter(file => /^\d+\.png$/.test(file)).sort()
const width = 1920, height = 1080

function inputs(dir) {
  const files = ['packets.bin','assets.json']
  if (existsSync(join(dir,'view.bin'))) files.push('view.bin')
  const assets = JSON.parse(readFileSync(join(dir,'assets.json'),'utf8'))
  assert(assets.includes('assets/animation/walker.glb'), 'Çam Geçidi paketleri gerekli')
  assert(assets.every(p => p.startsWith('assets/') && !p.includes('..')))
  return Object.fromEntries([
    ...files.map(name => [name,hash(join(dir,name))]),
    ...assets.map(name => [name,hash(name)]),
  ])
}

async function capture(dirs) {
  for (const dir of dirs) {
    assert(!existsSync(join(dir,'web')), 'Önceki WebGPU çekimi korunuyor · ' + dir)
    const input = inputs(dir)
    const expected = shots(join(dir,'metal'))
    assert(expected.length > 1, 'Önce Metal önizlemesi gerekli')
    const wasm = hash('dist/luma_bg.wasm')
    // Every engine.tick, including frames with no screenshot, waits on
    // GPUQueue.onSubmittedWorkDone. No simulation steps during PNG capture.
    await recordDistances([dir])
    assert.equal(hash('dist/luma_bg.wasm'),wasm,'Çekim sırasında WASM değişti')
    assert.deepEqual(shots(join(dir,'web')),expected,'Metal ve WebGPU kareleri farklı')
    writeFileSync(join(dir,'web-images.json'),JSON.stringify({ wasm, input, frames:expected },null,2)+'\n')
  }
}

function decode(dir, name, platform) {
  const png = readFileSync(join(dir,platform,name))
  assert.equal(png.readUInt32BE(16), width)
  assert.equal(png.readUInt32BE(20), height)
  const rgba = execFileSync('ffmpeg', ['-v','error','-nostdin','-threads','1','-i','pipe:0',
    '-frames:v','1','-threads','1','-pix_fmt','rgba','-f','rawvideo','pipe:1'],
    { input:png, maxBuffer:9 << 20 })
  assert.equal(rgba.length,width * height * 4)
  return rgba
}

function compare(before, after, platform='web', strict=true) {
  const read = dir => {
    const record = JSON.parse(readFileSync(join(dir,'web-images.json'),'utf8'))
    assert.deepEqual(record.frames,shots(join(dir,'web')),'Çekimden sonra kare kümesi değişti')
    assert.deepEqual(record.input,inputs(dir))
    assert.deepEqual(record.frames,shots(join(dir,platform)))
    return record
  }
  const a = read(before), b = read(after)
  assert.deepEqual(a.input,b.input,'Kare paketleri, kamera veya sahne varlıkları farklı')
  assert.deepEqual(a.frames,b.frames,'Eşlenmiş kareler gerekli')
  assert(a.frames.length > 1)
  const rows = [['frame','mae_rgb','peak_rgba','changed_pixels','gt3','gt10','gt32','sha256_rgba_before','sha256_rgba_after','temporal_mae_rgb']]
  let changed = 0, oldLeft, oldRight
  for (const name of a.frames) {
    const left = decode(before,name,platform), right = decode(after,name,platform)
    let sum = 0, peak = 0, count = 0, gt3 = 0, gt10 = 0, gt32 = 0
    if (!left.equals(right)) for (let i = 0; i < left.length; i += 4) {
      const r = Math.abs(left[i]-right[i]), g = Math.abs(left[i+1]-right[i+1])
      const b = Math.abs(left[i+2]-right[i+2]), alpha = Math.abs(left[i+3]-right[i+3])
      const error = Math.max(r,g,b,alpha)
      sum += r+g+b
      peak = Math.max(peak,error)
      if (error) count++
      if (error > 3) gt3++
      if (error > 10) gt10++
      if (error > 32) gt32++
    }
    // Compare signed changes over consecutive *sampled* frames, in RGB levels.
    let temporal = 0
    if (oldLeft) for (let i=0; i<left.length; i++) {
      if ((i&3)!==3) temporal += Math.abs((left[i]-oldLeft[i])-(right[i]-oldRight[i]))
    }
    const delta = oldLeft ? (temporal/(width*height*3)).toFixed(9) : 'NA'
    oldLeft = left
    oldRight = right
    changed += count
    rows.push([parseInt(name,10),(sum/(width*height*3)).toFixed(9),peak,count,gt3,gt10,gt32,sha(left),sha(right),delta])
  }
  for (const column of [7,8]) {
    assert(new Set(rows.slice(1).map(row => row[column])).size > 1, 'Tüm görüntüler aynı, hareket doğrulanamadı')
  }
  console.log(rows.map(row => row.join('\t')).join('\n'))
  console.error(platform,'·',a.frames.length,'kare çifti ·',changed,'farklı piksel')
  if (strict && changed) process.exitCode = 1
}

const [action,...dirs] = process.argv.slice(2)
if (action === '--capture' && dirs.length) await capture(dirs)
else if (action === '--compare' && dirs.length === 2) compare(...dirs)
else if (action==='--report' && dirs.length===3 && ['web','metal'].includes(dirs[0])) {
  // Repeated baseline renders can differ. Report *all* deltas including
  // 1/255, so that the review can compare the control and the candidate.
  compare(dirs[1],dirs[2],dirs[0],false)
} else throw Error('Beklenen --capture DİZİN ... / --compare ESKİ YENİ / --report web|metal ESKİ YENİ')
