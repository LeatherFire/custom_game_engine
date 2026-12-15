import assert from 'node:assert/strict'
import { test } from 'node:test'
import { readFileSync } from 'node:fs'
import { intervals, pacing, gpuFrames, stageStats } from './live/stats.mjs'
import { startChromeTrace } from './live/chrome-trace.mjs'
import { instrument } from './live/page.mjs'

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

test('tanı noktaları web oyuncusuyla eşleşir', () => {
  const source = readFileSync('web/app.js','utf8')
  assert(instrument(source,[],false).includes('live.begin(engine'))
  assert.throws(()=>instrument(source+source,[],false))
})
