// Read a returned report as data. Never import its scripts or trust summary text.
import { readFileSync, statSync } from 'node:fs'
import { fileURLToPath } from 'node:url'
import { budget, parseReport, scenes } from './metrics.mjs'

const baseline = new URL('../../output/mac-metal.html', import.meta.url)
const order = ['main','lantern','nature','lantern','nature','main','nature','main','lantern']
const begin = '<script type="text/plain" id="raw">'
const bad = () => { throw Error('Ölçüm tablosu geçersiz. Özgün Luma.html veya olcum.tsv dosyasını kullanın.') }

export function readTable(source) {
  const text = source.trim()
  if (text.startsWith('schema\t')) return text
  const parts = text.split(begin)
  if (parts.length !== 2 || !parts[1].includes('</script>')) bad()
  const body = parts[1].split('</script>',1)[0].replace(/[\r\n\t ]/g,'')
  const table = Buffer.from(body,'base64')
  if (!body || table.toString('base64') !== body) bad()
  return table.toString('utf8').trim()
}

export function measurement(source) {
  const table = readTable(source)
  if (/[^\x20-\x7e\r\n\t]/.test(table)) bad()
  const report = parseReport(table)
  const {meta} = report
  if (!/^Mac[a-zA-Z]*\d+,\d+$/.test(meta.model) ||
      !/^\d+(?:\.\d+)*$/.test(meta.os)) bad()
  // Confirm the interleaved runs produced by Measure.command, before grouping by scene.
  const rows = table.split(/\r?\n/).filter(line=>line.startsWith('run\t'))
  let previous = ''
  for (const [i,line] of rows.entries()) {
    const [,scene,,stamp,,,a,,,b,frames] = line.split('\t')
    if (scene !== order[i] || stamp < previous ||
        new Date(stamp).toISOString() !== stamp.replace(/Z$/,'.000Z')) bad()
    if (![a,b].every(s=>/^\d+(?:\.\d+)?$/.test(s)) ||
        !frames.split(',').every(n=>/^[1-9]\d*$/.test(n))) bad()
    previous = stamp
  }
  return report
}

const fmt = (n,decimals=2) => n.toFixed(decimals).replace('.',',')
export function review(report, reference) {
  const {meta, target, data} = report
  const files = {app:'Uygulama',game:'TS paketi',lantern:'Fener GLB'}
  const mismatch = Object.keys(files).filter(k=>meta[k] !== reference.meta[k])
  const runs = Object.values(data).flatMap(s=>s.runs)
  const range = (key, unit='') => {
    const points = runs.flatMap(r=>[r['start'+key],r['end'+key]])
    if (points.includes('-')) return 'eksik'
    return [...new Set([Math.min(...points),Math.max(...points)])].map(n=>unit+fmt(n,key==='Load'?2:0)).join('–')
  }
  const power = [...new Set(runs.flatMap(r=>[r.startPower,r.endPower]))].join(' / ')
  const low = {'0':'kapalı','1':'açık','-':'bilinmiyor'}[meta.lowPower]
  const lines = [
    [meta.model,...new Set([meta.cpu,meta.gpu]),'macOS '+meta.os,'Metal · Quality · 1920 × 1080'].join(' · '),
    target ? 'Cihaz kaydı M1 MacBook ile eşleşiyor.' : 'M1 MacBook ölçümü bekleniyor.',
    mismatch.length ? 'Referansla dosya farkı var · '+mismatch.map(k=>files[k]).join(', ') :
      'Uygulama, TS paketi ve fener özeti referansla eşleşiyor.',
    'Güç '+power+' · pil '+range('Battery','%')+' · düşük güç modu başlangıçta '+low+
      ' · sistem yükü '+range('Load')+' · '+meta.cores+' mantıksal çekirdek',
  ]
  for (const [name,label] of Object.entries(scenes)) {
    const s = data[name]
    const timing = fmt(s.fps,1)+' FPS · '+fmt(s.mean)+' ms · p95 '+fmt(s.p95)+' ms'
    const over = s.over+'/'+s.total+' kare 60 FPS bütçesini aştı'
    lines.push('',label+' · '+timing+' · '+over,
      'Tur ortalamaları · '+s.runs.map(r=>fmt(r.mean)).join(' / ')+' ms')
  }
  lines.push('',data.main.mean > budget ?
    'Temel sahne ortalaması 60 FPS bütçesini aşıyor.' :
    'Temel sahne ortalaması 60 FPS bütçesi içinde.',
    'Cihaz bilgisi ve dosya özetleri raporun beyanıdır. D06 ve D07 elle değerlendirilir.')
  return lines.join('\n')
}

function load(file) {
  const info = statSync(file)
  if (!info.isFile() || info.size > 1024 * 1024) bad()
  return measurement(readFileSync(file,'utf8'))
}
if (process.argv[1] === fileURLToPath(import.meta.url)) {
  try {
    if (process.argv.length < 3 || process.argv.length > 5)
      throw Error('Kullanım · npm run bench:review -- Luma.html [referans.html]')
    console.log(review(load(process.argv[2]),load(process.argv[3] || baseline)))
  } catch (error) {
    console.error(error.code ? 'Ölçüm veya referans dosyası okunamadı.' : error.message)
    process.exitCode = 1
  }
}
