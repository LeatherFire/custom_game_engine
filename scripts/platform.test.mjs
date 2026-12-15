import { test } from 'node:test'
import { strict as assert } from 'node:assert'
import { readFileSync } from 'node:fs'
import { parseRoute, platformArgs, summarize } from './check-platform.mjs'

test('dry platform captures require a named water scene and preserve no-build', () => {
  assert.equal(platformArgs([]).dry, false)
  assert.throws(() => platformArgs(['--dry']), /--scene/)
  assert.throws(() => platformArgs(['--scene', 'main', '--dry']), /--scene/)
  for (const scene of ['lake', 'river', 'sea', 'ocean']) {
    assert.equal(platformArgs(['--scene', scene]).dry, false)
    assert.deepEqual({ ...platformArgs(['--scene', scene, '--no-build', '--dry']) },
      { scene, 'no-build': true, dry: true })
  }
})

const sequence = () => Array.from({length:37}, (_,frame) => ({
  frame, scene:'forest', phase:frame === 0 ? 'still' : frame <= 12 ? 'forward' : frame <= 24 ? 'return'
    : frame <= 28 ? 'pause' : frame === 29 ? 'cut' : 'settle',
  mae:frame === 11 ? 3 : 1, lag:frame ? 20 : null,
  temporal:frame ? 2 : null, gt3:3, gt10:2, gt32:0,
}))

test('bank route keeps the valley scene and cannot combine with dry capture', () => {
  assert.deepEqual({ ...platformArgs(['--scene','valley','--bank','--no-build']) },
    {scene:'valley',bank:true,'no-build':true,dry:false})
  assert.throws(() => platformArgs(['--bank']), /--scene valley/)
  assert.throws(() => platformArgs(['--scene','river','--bank']), /--scene valley/)
  assert.throws(() => platformArgs(['--scene','valley','--bank','--dry']), /--dry/)
})

test('valley accepts the 37 native steps without combining a camera pose with orbit input', () => {
  assert.deepEqual({ ...platformArgs(['--scene','valley','--no-build']) },
    {scene:'valley', 'no-build':true, dry:false})
  assert.throws(() => platformArgs(['--scene','valley','--dry']), /--dry/)
  const rows = sequence().map(({frame, phase}) => {
    const pose = (frame > 0 && frame <= 24) || frame === 29
      ? [6,0,frame,2,3,0,0,0,0,1,1,1,0,1,50,0] : []
    return [frame,phase,0,0,0,0,...pose].join('\t')
  })
  const parse = lines => parseRoute(lines.join('\n'), 'valley')
  const steps = parse(rows)
  assert.equal(steps.length, 37)
  assert.equal(steps[12].camera[2], 12)
  assert.equal(steps[29].camera[2], 29)
  assert.deepEqual(steps[36].camera, [])
  assert.throws(() => parse(rows.with(12, '12\tforward\t0\t0\t0\t0')), /Invalid/)
  assert.throws(() => parse(rows.with(12, rows[12].replace('forward\t0', 'forward\t1'))), /Invalid/)
  assert.throws(() => parse(rows.slice(0, 36)), /Incomplete/)
})

test('platform report separates the still, frame differences and pixel counts', () => {
  assert.deepEqual(summarize(sequence()), {
    still:1, rgb:39/37, temporal:2, worst:11, counts:[111,74,0],
  })
})

test('platform report fails on missing, reordered and delayed frames', () => {
  const rows = sequence()
  assert.throws(() => summarize(rows.slice(1)), /Eksik/)
  assert.throws(() => summarize([...rows].reverse()), /sırasız/)
  rows[29].lag = rows[29].mae
  assert.throws(() => summarize(rows), /forest 29/)
})

test('platform report rejects wrong phases, empty comparisons and invalid totals', () => {
  const rows = sequence()
  for (const bad of [{phase:'cut'}, {scene:'other'}, {lag:null}, {temporal:NaN}, {gt10:4}, {gt3:1e7}]) {
    const edited = rows.with(1, {...rows[1], ...bad})
    assert.throws(() => summarize(edited))
  }
})

test('offline platform viewer matches all 148 measured pairs', () => {
  const read = name => readFileSync(new URL('../output/platform/' + name, import.meta.url), 'utf8').trimEnd()
  const data = JSON.parse(read('frames.js').replace(/^const captures = /, ''))
  const [head, ...rows] = read('metrics.tsv').split('\n').map(line => line.split('\t'))
  assert.deepEqual(Object.keys(data), ['main','lantern','nature','atelier'])
  assert.equal(rows.length, 148)
  for (const {frames,stats} of Object.values(data)) {
    assert.deepEqual(summarize(frames), stats)
    for (const row of frames) {
      const values = rows.shift()
      for (const [i,key] of head.entries()) {
        const expected = ['scene','phase'].includes(key) ? values[i] : values[i] === '' ? null : +values[i]
        assert.equal(row[key], expected, row.scene + ' ' + row.frame + ' ' + key)
      }
      assert.equal(Math.max(...row.metal.map((v,c) => Math.abs(v-row.web[c]))), row.peak)
      assert.equal(row.markers.length, Math.min(row.gt3, 4096))
    }
  }
})
