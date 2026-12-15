import test from 'node:test'
import assert from 'node:assert/strict'
import { timing, profile, plantWork } from './water/report.mjs'
import { enabled, blocks } from './water/metal.mjs'

test('Su ölçümü iki ters sırada yapılır, GPU sayaçları ayrı turlarda açılır', () => {
  assert.deepEqual(blocks.filter(b => !b.endsWith('profile')).map(enabled), [false,true,true,false])
  assert.deepEqual(blocks.filter(b => b.endsWith('profile')).map(enabled), [false,true])
})

test('Ana kamera ve güneş için çizilen bitkileri ayrı tutar', () => {
  const rows = 'Plant triangles · camera · 28/82\nPlant triangles · sun · 99/103\n' +
    'Indexed plant draws · 180-frame totals · 9 camera · 17 sun'
  assert.deepEqual(plantWork(rows,'lake'), [28,9,99,17])
  assert.throws(() => plantWork('','sea'))
  assert.deepEqual(plantWork('','ocean'), [0,0,0,0])
})

test('p95 tüm tur çiftinden hesaplanır, grafik kare sırasını korur', () => {
  const first = Array.from({length:180}, (_,i) => (360-i)*1e6)
  const second = Array.from({length:180}, (_,i) => (180-i)*1e6)
  const run = timing(first,second)
  assert.equal(run.mean,180.5)
  assert.equal(run.p95,342)
  assert.equal(run.frames[0],360)
  assert.equal(run.frames[359],1)
  assert.throws(() => timing(first,second.slice(1)))
  assert.throws(() => timing(first,second.with(4,0)))
})

test('GPU süreleri iki platformda da tüm karelere göre sıralanır', () => {
  const metal = 'GPU aralığı · 180 kare ölçüldü · 0 atlandı · ortalama 7.000 ms · p95 9.000 ms\n' +
    'GI ışınları           0.500    2.000     2.000   0.700   45\n' +
    'Su yüzeyi             1.000    1.000     1.500   2.000  180\n'
  const web = '180\t0\t7\t9\nSu yüzeyi\t1\t1\t1.5\t2\t180\nGI ışınları\t0.5\t2\t2\t0.7\t45'
  const result = profile(metal,'metal')
  assert.deepEqual(profile(web,'web'),result)
  assert.equal(result.stages[0].label,'Su yüzeyi')
  assert.equal(result.stages[1].active,45)
  assert.throws(() => profile(web.replace('180\t0','179\t1'),'web'))
  assert.throws(() => profile(metal.replace('180 kare','179 kare'),'metal'))
  assert.throws(() => profile(web.replace('0.7','NaN'),'web'))
})
