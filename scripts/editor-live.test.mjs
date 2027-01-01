import {test} from 'node:test'
import assert from 'node:assert/strict'
import {displayTiming,driveIntervals,summarize} from './vehicles/editor-live.mjs'

test('H15 · Fizik için iki yüzey alma arasındaki süre korunur',()=>{
  const frames=[
    {phase:'park',time:10000,focus:true,us:[1000,5000,2000,2000]},
    {phase:'drive',time:30000,focus:true,us:[0,18000,1500,500]},
    {phase:'brake',time:306000,focus:true,us:[0,269000,2000,5000]}
  ]
  assert.deepEqual(driveIntervals(frames),[22000,271000])
  assert.throws(()=>driveIntervals(frames.slice(1)))
  assert.throws(()=>driveIntervals([frames[0],frames[2],frames[1]]))
  frames[1].focus=false
  assert.throws(()=>driveIntervals(frames))
})

test('H15 · Sunulamayan yüzey ve eksik ölçüm FPS içinde sayılmaz',()=>{
  const data=[10000,20000,0,null,60000,70000]
      .map((presentedUs,i)=>({presentedUs,time:i*10000+3000}))
  assert.deepEqual(displayTiming(data),{
    shown:4,duplicates:0,zero:1,missing:1,fps:50,medianMs:10,p95Ms:40,maxMs:40,over33ms:1,over50ms:0,worst32fps:null,
    medianSubmitToDisplayMs:7,p95SubmitToDisplayMs:17
  })
  assert.throws(()=>displayTiming(data.reverse()),/non-monotonic/i)
})

test('H15 · Aynı sunum anı iki kez FPS sayılmaz, ters sıra reddedilir',()=>{
  const data=[10000,20000,null,20000,30000]
    .map((presentedUs,i)=>({presentedUs,time:i*4000}))
  const d=displayTiming(data)
  assert.equal(d.shown,3)
  assert.equal(d.duplicates,1)
  assert.equal(d.missing,1)
  assert.equal(d.fps,100)
  assert.equal(d.medianSubmitToDisplayMs,14)
  assert.throws(()=>displayTiming(data.reverse()),/non-monotonic/i)
})

test('H15 · Tam 30 Hz taramada mikrosaniye yuvarlaması takılma sayılmaz',()=>{
  const data=Array.from({length:50},(_,i)=>({presentedUs:Math.round((i+1)*1e6/30),time:i*33333}))
  const exact=displayTiming(data)
  assert.equal(exact.worst32fps,30)
  assert.equal(exact.over33ms,0)
  data.at(-1).presentedUs+=100000
  const dropped=displayTiming(data)
  assert.equal(dropped.over33ms,1)
  assert.equal(dropped.over50ms,1)
  assert.equal(dropped.worst32fps,27.43)
})

test('H15 · Kısa pencerede tekleme görünür kalır, bitmemiş evreyi reddeder',()=>{
  const trace=Array.from({length:25},(_,i)=>({
    phase:'edit',age:200000*(i+1),us:[0,197500,0,2500,0,0],viewport:[0,0,640,480],focus:true,speed:0
  }))
  const [slow]=summarize(trace,true).rows
  assert.equal(slow.worst32fps,null)
  assert.equal(slow.over33ms,21)
  assert.equal(slow.fps,5)
  assert.throws(()=>summarize(trace.slice(0,-1),true),/incomplete/)
})

test('H16 · Metal ekran bağlantısında yüzey ömrü ve iş sayıları tutarlı kalır',async()=>{
  const {linkStats}=await import('./live/link-stats.mjs')
  const line='LUMA_DISPLAY_LINK=2.0\nLUMA_LINK_END updates=6 delivered=4 expired=1 timeout=0 scheduled=4 late=1 closed=1\n'
  const config=line.replace('delivered=4','delivered=0').replace('scheduled=4 late=1','scheduled=0 late=0')
  assert.deepEqual(linkStats(config+line)[1],{
    latency:2,updates:6,delivered:4,expired:1,timeout:0,scheduled:4,late:1,closed:1
  })
  const limited=line.replace('LUMA_LINK_END','LUMA_LINK_QUEUE capacity=2 peak=2\nLUMA_LINK_END')
  assert.equal(linkStats(limited)[0].peak,2)
  assert.throws(()=>linkStats(limited.replace('peak=2','peak=3')))
  assert.throws(()=>linkStats(limited+line))
  assert.throws(()=>linkStats(config))
  assert.throws(()=>linkStats('LUMA_DISPLAY_LINK=2.0\n'))
  for(const wrong of ['closed=0','expired=3','scheduled=5','late=5','delivered=3']){
    assert.throws(()=>linkStats(line.replace(new RegExp(wrong.slice(0,-1)+'[0-9]'),wrong)))
  }
})
