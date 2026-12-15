// H09. Host IDs are exact for GPU work and Metal feedback. Chrome's layer
// reporter has its own IDs. Never pair WebGPU feedback with host array indices.
import assert from 'node:assert/strict'

export function metalGaps(host, origin, duration) {
  const frames = host.filter(r=>r.presented>0 && r.presented>=origin && r.presented<origin+duration)
    .sort((a,b)=>a.presented-b.presented)
  const gaps = new Map()
  for (let i=1; i<frames.length; i++) {
    const gap = frames[i].presented-frames[i-1].presented
    assert(gap>0)
    gaps.set(frames[i].id, +gap.toFixed(5))
  }
  return gaps
}

// The status is sampled after submit, the draw decision before submit.
// Keep those two events distinct, even if the callback arrives in between.
export function probeEvents(rows) {
  let current
  return rows.map((r,i)=>{
    assert.equal(r.id,i)
    const prev = rows[i-1]
    assert([0,1,2,3].includes(r.status))
    assert(!(r.record && r.reuse) && r.bytes<=64*1024*1024)
    if (r.grid) assert(r.changed)
    if (r.changed) current = undefined
    if (prev) assert.equal(r.serial,prev.serial+r.record)
    if (r.record) {
      assert(!current && r.bytes>0)
      current = {serial:r.serial, record:i}
    }
    if (r.status || r.reuse) assert.equal(current?.serial,r.serial)
    const ack = r.status===2 && current.ack===undefined
    if (ack) current.ack=i
    const first = r.reuse && current.first===undefined
    if (r.reuse) {
      assert(r.samples>0 && current.ack<=i && r.status===2)
      if (first) current.first=i
    }
    const mode = r.grid ? 'grid' : r.record ? 'record' :
      r.reuse ? first ? 'first' : r.center ? 'center' : 'steady' :
      r.status===3 ? 'rejected' : current && current.first===undefined && r.live ? 'waiting' : 'other'
    return {...r,mode,ack:+ack,first:+first,recordId:current?.record}
  })
}
