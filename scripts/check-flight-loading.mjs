// Regression for capture time advancing while other models are still downloading.
import assert from 'node:assert/strict'
import { execFileSync } from 'node:child_process'
import { mkdirSync, mkdtempSync, renameSync, writeFileSync } from 'node:fs'
import { join, resolve } from 'node:path'
import { captureFrames } from './check-platform.mjs'
import { serve } from './dev.mjs'

mkdirSync('output/playwright', { recursive: true })
const root = mkdtempSync(resolve('output/playwright/flight-load-'))
const metal = join(root, 'metal')
mkdirSync(metal)
execFileSync('target/release/luma-engine', ['--scene', 'flight', '--capture', join(metal, '031.png')])
const results = ['delay_ms\tframe\tmae\tpeak\tgt3\tgt10\tgt32\ttemporal_mae']
for (const ms of [0, 700]) {
  const out = join(root, 'web' + ms)
  let requested = false
  const handler = (req, res) => {
    if (req.url !== '/assets/nature/lakebed.glb') return serve(req, res)
    requested = true
    setTimeout(() => serve(req, res), ms)
  }
  await captureFrames(out, ['flight'], [{input:[0,0,0,0], camera:[]}], {handler})
  assert(requested, 'Göl modeli istenmedi')
  renameSync(join(out, 'flight-00.png'), join(out, '031.png'))
  const comparison = execFileSync('target/release/examples/distance_check', ['--compare', metal, out], { encoding:'utf8' })
  const [,row] = comparison.trim().split('\n')
  const [frame,mae] = row.split('\t')
  assert.equal(frame, '31')
  assert(Number(mae) >= 0 && Number(mae) < .05, ms + ' ms · ' + row)
  results.push(ms + '\t' + row)
}
writeFileSync(join(root, 'loading.tsv'), results.join('\n') + '\n')
console.log(results.join('\n'))
console.log(root)
