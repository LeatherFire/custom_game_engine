// These counts cover the entire window lifetime, including reconfiguration,
// startup and visibility changes. Never substitute them for presentedTime.
import assert from 'node:assert/strict'

export function linkStats(stderr) {
  const starts=[...stderr.matchAll(/^LUMA_DISPLAY_LINK=([\d.]+)$/gm)]
  const queues=[...stderr.matchAll(/^LUMA_LINK_QUEUE capacity=(\d+) peak=(\d+)$/gm)]
  assert(!queues.length || queues.length===starts.length,'Missing queue limit sample')
  const stops=[...stderr.matchAll(/^LUMA_LINK_END updates=(\d+) delivered=(\d+) expired=(\d+) timeout=(\d+) scheduled=(\d+) late=(\d+) closed=(\d+)$/gm)]
  assert(starts.length && starts.length===stops.length,'Missing CAMetalDisplayLink start/stop')
  const sessions=stops.map((row,i)=>{
    const [updates,delivered,expired,timeout,scheduled,late,closed]=row.slice(1).map(Number)
    const queue=queues.length?{capacity:Number(queues[i][1]),peak:Number(queues[i][2])}:{}
    return {latency:Number(starts[i][1]),...queue,updates,delivered,expired,timeout,scheduled,late,closed}
  })
  checkLink(sessions)
  return sessions
}

export function checkLink(sessions) {
  assert(sessions.some(s=>s.scheduled>0),'No CAMetalDisplayLink frames')
  for(const s of sessions){
    assert(Object.values(s).every(n=>Number.isSafeInteger(n)&&n>=0))
    assert.equal(s.latency,2)
    assert.equal(s.closed,1)
    assert.equal(s.capacity,sessions[0].capacity)
    if(s.capacity!==undefined){
      assert.equal(s.capacity,2)
      assert(s.peak<=s.capacity && (!s.scheduled || s.peak))
    }
    assert(s.updates>=s.delivered+s.expired && s.delivered>=s.scheduled && s.scheduled>=s.late)
  }
}
