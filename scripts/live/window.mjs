// One validated time window for both H01 and paired comparisons.
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { createHash } from 'node:crypto'
import { numbers, intervals } from './stats.mjs'

const names = {idle:'Bekleme',approach:'Yaklaşma',stairs:'Basamaklar',terrace:'Teras',contact:'Temas',
  slide:'Duvar boyunca',turn:'Dönüş',return:'Geri yürüyüş',settle:'Yavaşlama',orbit:'Kamera turu',rest:'Duruş'}
const route = readFileSync('scripts/live/route.tsv','utf8')
export const phases = []
for (const line of route.trim().split('\n').slice(1)) {
  const [end,key,mask,x] = line.split('\t')
  const start = phases.at(-1)?.end ?? 0
  assert(names[key] && +end>start)
  phases.push({start,end:+end,name:names[key],key,mask:+mask,x:+x})
}
const duration = phases.at(-1).end
export const active = r => r.route>=0 && r.route<duration
export const phase = t => phases.find(p=>t>=p.start && t<p.end)

export function readWindow(name, raw) {
  const web = name.startsWith('web-')
  const meta = JSON.parse(raw['run.json'])
  const trace = web && JSON.parse(raw['trace.json'])
  assert.equal(meta.name,name)
  assert.equal(meta.hashes['scripts/live/route.tsv'],createHash('sha256').update(route).digest('hex'))
  const host = numbers(raw['host.tsv'])
  const memory = numbers(raw['rss.tsv'])
  const live = host.filter(active)
  assert.equal(host.length,meta.submissions)
  assert(host.at(-1).route>=duration && live[0].route===0 && memory.length>=40)
  assert(Math.abs(host.reduce((n,r)=>n+r.dx,0)-phases.reduce((n,p)=>n+p.x,0))<.01)
  for (const [i,r] of host.entries()) {
    assert(r.id===i && r.start<=(r.acquired??r.scripted) && (r.acquired??r.start)<=r.scripted &&
      r.scripted<=r.rendered && r.rendered<=r.submitted && (!i || r.start>=host[i-1].submitted))
    assert.equal(r.keys,phase(r.route)?.mask??0)
  }
  if (web) {
    assert(trace.valid && !trace.dataLossOccurred && trace.durationMs>=duration && trace.firstReadyFeedbackMs>=0)
    assert.equal(trace.presentMs.length,meta.presentations)
  } else {
    assert.equal(host.filter(r=>r.presented>0).length,meta.presentations)
    assert(!live.some(r=>r.presented<0),'Missing live Metal callbacks')
  }
  const origin = web ? trace.start : live[0].acquired
  const presented = web ? trace.presentMs : host.filter(r=>r.presented>0).map(r=>r.presented-origin)
  const points = intervals(presented,duration)
  assert(points[0][0]-points[0][1]<250 && points.at(-1)[0]>duration-250)
  return {meta,trace,host,memory,live,origin,presented,points}
}
