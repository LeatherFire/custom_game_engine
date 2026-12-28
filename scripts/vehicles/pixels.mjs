// Recompute the pixel observations in the two driving reports. Deliberately
// separate from npm check so normal source checks need neither ffmpeg nor a GPU.
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {join} from 'node:path'
import {cluster,measureCluster,checkCluster,checkWheel} from './dial.mjs'
import {compareLamps,windshield} from './lamps.mjs'
import {panelPixels} from './browser.mjs'
import {badges,checkSeat,compareSeat} from './seat.mjs'

const base='output/vehicles'
const sedan=join(base,'regent')
const read=path=>JSON.parse(readFileSync(path,'utf8'))
const old=read(join(sedan,'old-camera.json'))
for(const lang of ['ts','rust']){
  const camera=join(sedan,'old-camera-'+lang)
  const before={badge:cluster(camera+'-driver.png').badge,fast:cluster(camera+'-speed.png').badge}
  assert.deepEqual(before,old[lang])
  const prefix=join(sedan,lang+'-web')
  const current=read(prefix+'.json')
  const after=measureCluster(prefix)
  checkCluster(after)
  assert.deepEqual(after,current.cluster)
  assert.deepEqual(panelPixels(prefix),current.panels)
  const seat=read(join(sedan,lang+'-seat.json'))
  assert.deepEqual(badges(join(sedan,lang+'-seat.png')),seat.frames.map(f=>f.badge))
  console.log(lang,'· WebGPU · 32 örnekte en çok',checkSeat(seat).toFixed(2),'px')
  const offset=({badge,fast})=>Math.hypot(badge.x-fast.x,badge.y-fast.y).toFixed(2)
  console.log(lang,'· WebGPU ·',offset(before),'→',offset(after),'px')
}
const centre=cluster(join(sedan,'wheel-neutral.png')).badge
const inverted=cluster(join(sedan,'wheel-inverted.png')).badge
assert(Math.abs(inverted.angle)<8)
const angle=checkWheel(centre,inverted)
assert(Math.abs(angle)>160)
assert.throws(()=>checkWheel(centre,centre),assert.AssertionError)
console.log('Rust · WebGPU · amblem ekseni',inverted.angle,'° · göbek açısı',angle.toFixed(1),'°')
const predicted=read(join(sedan,'predicted-seat.json'))
assert.deepEqual(badges(join(sedan,'predicted-seat.png')),predicted.frames.map(f=>f.badge))
compareSeat(predicted,read(join(sedan,'ts-seat.json')))
const blocked=windshield(join(sedan,'before-glass.png'))
const clear=windshield(join(sedan,'regent-driver.png'))
assert.deepEqual(clear,read(join(sedan,'windshield.json')))
assert.deepEqual(blocked.rect,clear.rect)
assert(blocked.dark>3000 && clear.dark<100)
console.log('Ön cam · Metal ·',blocked.dark,'→',clear.dark)
const [oldStop]=compareLamps(join(sedan,'before'),['brake'])
assert(oldStop.white[0]>5000)
console.log('İlk fren lambası · Metal ·',oldStop)
for(const id of ['regent','coupe','kora']){
  for(const platform of ['','-web']){
    const prefix=join(id==='regent'?sedan:base,id+platform+'-lamps')
    const counts=compareLamps(prefix)
    assert.deepEqual(counts,read(prefix+'.json').map(({red,white,floor})=>({red,white,floor})))
    console.log(id,platform?'WebGPU':'Metal','· fren',counts[1],'· geri',counts[2])
  }
}
