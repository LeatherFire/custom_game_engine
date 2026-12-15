// U03 · apply the actual JavaScriptCore packets to WebGPU. Separately,
// check-picking.mjs drives the live web game and the WASM ray test.
import assert from 'node:assert/strict'
import { execFileSync } from 'node:child_process'
import { copyFileSync, mkdirSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { recordDistances } from './distance-web.mjs'

const [dir, out] = process.argv.slice(2)
assert(dir && out, 'node scripts/replay-picking.mjs METAL_DIZINI RAPOR_DIZINI')
mkdirSync(out, { recursive: true })
await recordDistances([dir])
const comparison = execFileSync('target/release/examples/distance_check',
  ['--compare', join(dir,'metal'), join(dir,'web')], { encoding: 'utf8' })
assert.equal(comparison.trim().split('\n').length, 7)

// Average an 11 × 11 interior patch. Reflected light, exposure and TAA can
// change pixel values slightly even when two parts still share the same paint.
const sample = (frame, x, y) => [0,1,2].map(channel => {
  let sum = 0
  for (let j = y-5; j <= y+5; j++)
    for (let i = x-5; i <= x+5; i++) sum += frame[3*(j*1920+i)+channel]
  return Math.round(sum/121)
})
const rows = [['backend','scene','stage','part','x','y','r','g','b']]
const actions = ['original','paint','restore']
for (const backend of ['metal','web']) {
  for (const pair of [false, true]) {
    const positions = pair
      ? [['hood',342,614],['door',668,592],['other_hood',1160,614]]
      : [['hood',543,709],['door',1209,642],['glass',790,492]]
    const reference = new Map()
    for (const [index, stage] of actions.entries()) {
      const file = String(31 + (pair ? 96 : 0) + 32*index).padStart(3, '0') + '.png'
      const pixels = execFileSync('ffmpeg', ['-v','error','-nostdin','-i',join(dir,backend,file),
        '-pix_fmt','rgb24','-f','rawvideo','-'], {maxBuffer: 7e6})
      assert.equal(pixels.length, 1920*1080*3)
      for (const [part,x,y] of positions) {
        const rgb = sample(pixels, x, y)
        const [r,,b] = rgb
        rows.push([backend, pair ? 'pair' : 'single', stage, part, x, y, ...rgb])
        if (!index) reference.set(part,rgb)
        if (part === 'hood' && stage === 'paint') assert(b-r > 60, 'Kaput mavi olmalı')
        else {
          if (part !== 'glass') assert(r-b > 35, part+' kırmızı kalmalı')
          assert(rgb.every((v,c) => Math.abs(v-reference.get(part)[c]) <= 8), part+' renk farkı')
        }
      }
    }
  }
}
writeFileSync(join(out,'colors.tsv'), rows.map(r => r.join('\t')).join('\n')+'\n')
writeFileSync(join(out,'parity.tsv'),comparison)
for (const file of ['stats.tsv','clicks.tsv']) copyFileSync(join(dir,file),join(out,file))
for (const [frame, name] of [['031','original'],['063','metal'],['127','pair-before'],['159','pair']]) {
  copyFileSync(join(dir,'metal',frame+'.png'),join(out,name+'.png'))
}
console.log(comparison)
