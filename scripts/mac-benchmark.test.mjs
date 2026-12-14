import { test } from 'node:test'
import { strict as assert } from 'node:assert'
import { readFileSync } from 'node:fs'
import { stats, parseReport } from './mac/metrics.mjs'
import { measurement, readTable, review } from './mac/review.mjs'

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

const html = readFileSync(new URL('../output/mac-metal.html', import.meta.url),'utf8')
const table = readTable(html)
test('review reads only the raw table and recomputes results without running received scripts', () => {
  const annotated = '<script>throw Error("do not run")</script>999 FPS'+html
  assert.deepEqual(measurement(annotated), measurement(table.replaceAll('\n','\r\n')))
  const summary = review(measurement(annotated),measurement(table))
  assert.match(summary,/M1 MacBook ölçümü bekleniyor/)
  assert.match(summary,/özeti referansla eşleşiyor/)
  assert.doesNotMatch(summary,/999 FPS/)
  const ref = measurement(table)
  for (const scene of Object.values(ref.data)) {
    assert.ok(summary.includes(scene.over+'/540 kare'))
    assert.ok(summary.includes(scene.fps.toFixed(1).replace('.',',')+' FPS'))
  }
})

test('review keeps device match separate from the build hashes and 60 FPS budget', () => {
  const ref = measurement(table)
  const device = table.replaceAll(ref.meta.cpu,'Apple M1').replace(ref.meta.model,'MacBookAir10,1')
  const slow = device.split('\n').map(line=>{
    if (!line.startsWith('run\tmain\t')) return line
    const row = line.split('\t')
    row[10] = Array(180).fill(16666667).join(',')
    return row.join('\t')
  }).join('\n')
  for (const [key,label] of [['app','Uygulama'],['game','TS paketi'],['lantern','Fener GLB']]) {
    const summary = review(measurement(slow.replace(ref.meta[key],'d'.repeat(64))),ref)
    assert.ok(summary.includes('Cihaz kaydı M1 MacBook ile eşleşiyor.'))
    assert.ok(summary.includes('Referansla dosya farkı var · '+label))
    assert.ok(summary.includes('Temel sahne ortalaması 60 FPS bütçesini aşıyor.'))
  }
})

test('review rejects malformed encoding, multiple raw slots, swapped or partial runs and terminal codes', () => {
  const rows = table.split('\n')
  const first = rows.findIndex(row=>row.startsWith('run\t'))
  const reordered = [...rows]
  reordered[first] = rows[first+1]
  reordered[first+1] = rows[first]
  const stamp = rows[first].split('\t')[3]
  const duration = rows[first].split('\t').at(-1).split(',')[0]
  for (const edited of [
    '', html+html, html.replace('id="raw">','id="raw">!'),
    table.replace(duration+',',''), table.replace(duration,'1e7'),
    table.replace(stamp,'2099-01-01T00:00:00Z'), table.replace(stamp,'2026-12-14'),
    table.replace('cpu\t','cpu\t\x1b[31m'), reordered.join('\n'),
    rows.slice(0,-1).join('\n'),
  ]) assert.throws(()=>measurement(edited),/geçersiz/)
})
