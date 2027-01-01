import assert from 'node:assert/strict'
import { test } from 'node:test'
import { readFileSync } from 'node:fs'
import { checkReflectionMasks, intervals, pacing, gpuFrames, stageStats } from './live/stats.mjs'
import { startChromeTrace } from './live/chrome-trace.mjs'
import { metalGaps, probeEvents } from './live/probe-events.mjs'
import { instrument } from './live/page.mjs'

test('hareket eden yansımada yalnız kayıtlı boş yüzler atlanabilir', () => {
  const row = {moved:63, drawn:17, kept_empty:46}
  for (const web of [false,true]) {
    checkReflectionMasks({moved:63,drawn:63}, web)
    checkReflectionMasks(row, web)
    assert.throws(()=>checkReflectionMasks({moved:63,drawn:17}, web))
    assert.throws(()=>checkReflectionMasks({...row,moved:0}, web))
    assert.throws(()=>checkReflectionMasks({...row,kept_empty:47}, web))
  }
  for (const key of ['cold','posed','prior','changed','fallback']) {
    assert.throws(()=>checkReflectionMasks({...row,[key]:2}))
  }
})

test('yalnız iki ucu da pencere içinde olan sunum aralıklarını sayar', () => {
  const points = intervals([100,50,0,115,-1,200,220],200)
  assert.deepEqual(points,[[50,50],[100,50],[115,15]])
  const s = pacing(points)
  assert.equal(s.p95,50)
  assert.equal(s.slow,0)
  assert.equal(s.missed,4)
  assert.equal(s.fps,1000/(115/3))
  assert.equal(pacing(intervals([0,8.33,33.33],40)).missed,0)
  assert.throws(()=>intervals([0,0],100))
  assert.throws(()=>intervals([0],100))
})

test('eksik GPU örneği ve kullanılmayan geçiş ayrı değerlendirilir', () => {
  const host = [0,1,2].map(id=>({id,route:id*25}))
  const raw = ['3\t1\t1','2\t17\tA\t12\t10','2\t17\tB\t9\t8','---',
    '3\t1\t0','0\t20\tA\t16\t14'].join('\n')
  const frames = gpuFrames(raw,host)
  assert.deepEqual(frames.map(r=>r.id),[2,0])
  assert.deepEqual(frames.map(f=>f.route),[50,0])
  assert.deepEqual(stageStats(frames),[
    {name:'A',active:2,ms:14,p95:16,estimate:12},
    {name:'B',active:1,ms:4.5,p95:9,estimate:4},
  ])
  assert.throws(()=>gpuFrames(raw.split('---')[0],host))
  assert.throws(()=>gpuFrames(raw+'\n0\t20\tA\t16\t14',host))
})

async function chrome(loss=false) {
  const listeners = new Map()
  const on = (key,fn) => { listeners.set(key,fn); return ()=>listeners.delete(key) }
  const mark = (ts,name) => ({ts,pid:21,cat:'blink.user_timing',ph:'I',name:'luma-live-'+name})
  const event = (ts,ph,id,pid=21) => ({ts,pid,cat:'disabled-by-default-devtools.timeline.frame',
    name:'PipelineReporter',ph,id2:{local:id},args:{frame_reporter:{state:'STATE_PRESENTED_ALL',layer_tree_host_id:1}}})
  const value = [mark(0,'ready'),event(10,'b',1),event(20,'e',1),event(30,'b',1),mark(40,'start'),
    event(41,'b',2),event(45,'e',1),event(45,'e',2),event(49,'b',4,77),event(50,'e',4,77),
    event(51,'b',1),event(65,'e',1),mark(70,'end')]
  value.push({...mark(49,'start'),name:'luma-frame-19'},
    {...event(50,'I',1),name:'DrawFrame',args:{frameSeqId:32,frameId:2**54,url:'ignored'}})
  const stop = await startChromeTrace(command=>{
    if (command==='Tracing.end') {
      listeners.get('Tracing.dataCollected')({value})
      listeners.get('Tracing.tracingComplete')({dataLossOccurred:loss})
    }
  },on)
  return stop()
}

test('Chrome yinelenen sunumları birleştirir, farklı süreçleri ve kayıplı izleri eler', async () => {
  const trace = await chrome()
  assert(trace.valid)
  assert.equal(trace.firstReadyFeedbackMs,.02)
  assert.equal(trace.duplicateReports,1)
  assert.deepEqual(trace.presentMs,[.005,.025])
  assert(!(await chrome(true)).valid)
})

test('Chrome izinde güvenli kimlikler ve oyun işaretleri ayrı kalır', async () => {
  const previous=process.env.LUMA_FRAME_IDS
  try {
    process.env.LUMA_FRAME_IDS='1'
    const trace=await chrome()
    assert.deepEqual(trace.links.marks,[{host:19,us:9}])
    assert.deepEqual(trace.links.events,[{name:'DrawFrame',ph:'I',us:10,frameSeqId:32}])
    assert.deepEqual(trace.presentMs,[.005,.025])
    assert.equal(trace.drawFrames,1)
  } finally {
    if (previous===undefined) delete process.env.LUMA_FRAME_IDS
    else process.env.LUMA_FRAME_IDS=previous
  }
})

test('tanı noktaları web oyuncusuyla eşleşir', () => {
  const source = readFileSync('web/app.js','utf8')
  assert(instrument(source,[],false).includes('live.begin(engine'))
  assert.throws(()=>instrument(source+source,[],false))
})

test('Metal sunumları gerçek zaman sırasıyla ve bitiş karesinin kimliğiyle eşlenir', () => {
  const host=[95,118,-1,101,144,0,150].map((presented,id)=>({id,presented}))
  assert.deepEqual([...metalGaps(host,100,50)],[[1,17],[4,26]])
  assert.throws(()=>metalGaps([...host,{id:7,presented:118}],100,50))
})

test('bölge kayması eski kaydı düşürür, onay ile ilk çizim ayrı kalır', () => {
  const rows = [
    {grid:1,changed:1,serial:0},
    {record:1,status:1,serial:1},
    {grid:1,changed:1,serial:1},
    {record:1,status:1,serial:2},
    {status:2,serial:2},
    {status:2,serial:2,reuse:1,samples:33},
    {status:2,serial:2,reuse:1,samples:33,center:1},
    {status:2,serial:2,reuse:1,samples:33},
  ].map((row,id)=>({id,record:0,reuse:0,status:0,bytes:512,live:3,...row}))
  const events=probeEvents(rows)
  assert.deepEqual(events.map(r=>r.mode),['grid','record','grid','record','waiting','first','center','steady'])
  assert.deepEqual(events.filter(r=>r.ack).map(r=>r.id),[4])
  assert.equal(events[5].recordId,3)
  assert.throws(()=>probeEvents(rows.with(4,{...rows[4],serial:1})))
  assert.throws(()=>probeEvents(rows.with(5,{...rows[5],status:1})))
})

test('taşmış bir listenin yanıtı onay veya yeniden kullanım olarak sayılmaz', () => {
  const record={id:0,serial:1,record:1,reuse:0,status:1,live:10,bytes:512}
  const rejected={...record,id:1,record:0,status:3}
  const [_,event]=probeEvents([record,rejected])
  assert.equal(event.mode,'rejected')
  assert.equal(event.ack,0)
  assert.throws(()=>probeEvents([record,{...rejected,reuse:1,samples:30}]))
})
