import { test } from 'node:test'
import { strict as assert } from 'node:assert'
import { readFileSync } from 'node:fs'
import { stats, parseReport } from './mac/metrics.mjs'

function input() {
  const meta = {
    schema:'Luma-Metal-1', profile:'Quality-1920x1080-32-180', cpu:'Apple M1', gpu:'Apple M1',
    model:'MacBookAirTest', cores:8, lowPower:0, os:'test',
    app:'a'.repeat(64), game:'b'.repeat(64), lantern:'c'.repeat(64),
  }
  const rows = Object.entries(meta)
  for (const run of [1,2,3]) {
    for (const scene of ['main','lantern','nature']) {
      const frames = Array(180).fill(scene === 'nature' ? 25000000 : 10000000)
      frames[10] = 20000000
      rows.push(['run',scene,run,'2026-12-14T16:00:00Z','AC','43','1.28','AC','42','2.05',frames.join(',')])
    }
  }
  return rows.map(row => row.join('\t')).join('\n')
}

test('frame budget uses unrounded durations, the nearest-rank p95 and total time', () => {
  const samples = [...Array(19).fill(10), 30]
  const before = [...samples]
  assert.deepEqual(stats(samples), {mean:11, fps:1000/11, p95:10, over:1, total:20, peak:30})
  assert.deepEqual(samples,before)
  assert.equal(stats([16.666666,16.666667]).over, 1)
})

test('report keeps the three scenes apart and only identifies the matching MacBook', () => {
  const text = input()
  const report = parseReport(text)
  assert.equal(report.target,true)
  assert.equal(report.data.main.total,540)
  assert.equal(report.data.main.over,3)
  assert.equal(report.data.main.runs[2].time[10],20)
  assert.equal(report.data.nature.over,540)
  for (const other of ['Apple M1 Pro','Apple M3 Pro','Apple M1 Max']) {
    assert.equal(parseReport(text.replaceAll('Apple M1',other)).target,false)
  }
  assert.equal(parseReport(text.replace('MacBookAirTest','MacminiTest')).target,false)
  assert.equal(parseReport(text.replace('gpu\tApple M1','gpu\tOther')).target,false)
})

test('report refuses incomplete samples, wrong profile, duplicated runs and invalid power readings', () => {
  const text=input()
  for (const edited of [
    text.split('\n').slice(0,-1).join('\n'), text.replace('10000000,',''),
    text.replace('10000000,','0,'), text.replace('1920x1080','1280x720'),
    text.replace('main\t2','main\t1'), text.replace('43\t','101\t'),
    text.replace('main\t1','main\t01'), text.replace('cores\t8','cores\tInfinity'),
    text.replace('1.28','NaN'), text.replace('AC\t','Error\t'),
    text.replace('nature','unknown'), text+'\ncpu\tApple M1',
  ]) assert.throws(()=>parseReport(edited), /geçersiz/)
})

test('report template keeps a single raw data slot and does not load network resources', () => {
  const template = readFileSync(new URL('./mac/report.html', import.meta.url),'utf8')
  assert.equal(template.split('<!--LUMA_DATA-->').length,2)
  assert.equal(template.split('/* LUMA_METRICS */').length,2)
  assert.doesNotMatch(template, /<script[^>]+src=|<link[^>]+href=|\bfetch\s*\(/i)
})

test('the bundled measurement has nine complete runs and no personal paths or battery ID', () => {
  const html = readFileSync(new URL('../output/mac-metal.html', import.meta.url),'utf8')
  const embedded = html.match(/<script type="text\/plain" id="raw">([\s\S]+?)<\/script>/)
  assert.ok(embedded)
  const table = Buffer.from(embedded[1].trim(), 'base64').toString('utf8')
  assert.doesNotMatch(table, /\/Users\/|InternalBattery|serialnumber|id=/i)
  const {meta, target, data} = parseReport(table)
  assert.equal(meta.gpu,'Apple M3 Pro')
  assert.equal(target,false)
  for (const [name,scene] of Object.entries(data)) {
    const frames = table.split('\n').filter(row => row.startsWith('run\t'+name+'\t'))
      .flatMap(row => row.split('\t').at(-1).split(',').map(Number))
    assert.equal(frames.length,540)
    assert.equal(scene.total,540)
    assert.equal(scene.over,frames.filter(ns => ns*60 > 1e9).length)
  }
})
