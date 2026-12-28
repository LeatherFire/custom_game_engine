// One measured sample per frame. All lengths rounded independently to
// millimetres. Do not infer spring motion from the camera or the tyre image.
import assert from 'node:assert/strict'

export function travelSeries(source,doc,baseline){
  const {schema,vehicle,wheel,physicsHz,playbackHz,samples,maxContactErrorM}=source
  assert.deepEqual([schema,vehicle,wheel,physicsHz,playbackHz,samples.length],[1,'kora',4,120,30,600])
  assert(maxContactErrorM>=0 && maxContactErrorM<1e-5)
  const w=doc.nodes.find(n=>n.id===vehicle).vehicle.wheels[wheel-1]
  assert.equal(w.contact,'sphere')
  const spring=w.links.find(l=>l.model.endsWith('-spring.glb'))
  assert(spring && !spring.steer && (spring.mount??'span')==='span')
  const rest=spring.chassis.map((x,i)=>(x-w.center[i]-spring.hub[i])*1e3)
  let maxRebound=0
  for(const [i,s] of samples.entries()){
    const {speedCms,zMm,travelMm,damperMm,loadN,contact,contacts}=s
    assert([speedCms,zMm,travelMm,damperMm,loadN,contacts].every(Number.isInteger))
    assert(contacts>=Number(contact) && contacts<=3+Number(contact))
    assert(loadN>=0 && contact===(loadN>0))
    assert(travelMm<=Math.round(w.raise*1000) && travelMm>=-Math.round(w.drop*1000))
    assert(Math.abs(damperMm-Math.hypot(rest[0],rest[1]-travelMm,rest[2]))<=1)
    if(i){
      assert(zMm<samples[i-1].zMm)
      maxRebound=Math.max(maxRebound,samples[i-1].travelMm-travelMm)
    }
  }
  const steps=samples.map(s=>s.travelMm)
  const min=Math.min(...steps),max=Math.max(...steps)
  const off=a=>a.findIndex(s=>s.zMm< -150000 && !s.contacts)
  const launch=off(samples)
  const impact=samples.findIndex((s,i)=>i>launch && s.contacts)
  const landing=samples.findIndex((s,i)=>i>launch && s.contact)
  const rumble=samples.map(({travelMm,zMm,contact})=>contact && zMm< -99000 && zMm> -128000?travelMm:-Infinity)
  const bump=rumble.indexOf(Math.max(...rumble))
  assert(bump>0 && launch>bump && impact-launch>physicsHz && landing>=impact)
  assert(samples.slice(launch,landing).every(s=>!s.contact && s.loadN===0))
  assert(samples[launch-1].contact && samples[landing].speedCms>2000)
  assert(samples.at(-1).contacts===4 && min< -100 && max>150 && maxRebound<20)
  const delta=(a,i)=>a[i-1].travelMm-a[i].travelMm
  const release=delta(samples,launch)
  assert(release>0 && release<15)
  const prev=baseline.samples
  assert.equal(baseline.physicsHz,physicsHz)
  assert.equal(baseline.wheel,wheel)
  assert.equal(baseline.vehicle,vehicle)
  assert.equal(prev.length,samples.length)
  const old=delta(prev,off(prev))
  assert.equal(old,215)
  console.log('Kora ·',samples.length,'kare · kalkışta',old,'→',release,
    'mm · en hızlı geri açılma',maxRebound,'mm/adım · yük olmayan uçuş',impact-launch,'adım')
  return {physicsHz,playbackHz,min,max,marks:[bump,launch,landing],samples:samples.map(s=>
    [s.speedCms,s.travelMm,s.damperMm,s.loadN,+s.contact,s.contacts])}
}
