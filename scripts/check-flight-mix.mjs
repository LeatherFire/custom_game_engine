// Tek bir kayıt üzerinde zamanlama ipucu. Aygıt gecikmesi ölçülmez.
import { execFileSync } from 'node:child_process'
import assert from 'node:assert/strict'

const path = 'output/sound/flight.mp4'
const pcm = execFileSync('ffmpeg',['-v','error','-i',path,'-vn','-ac','1','-ar','24000','-f','s16le','pipe:1'])
const db = energy => (10 * Math.log10(energy)).toFixed(2)
const window = 480
assert.ok(pcm.length >= 2*6*24000)
console.log('start_s\tend_s\trms_dbfs\tpeak_window_start_s\tpeak_20ms_rms_dbfs')
for (let half = 0; half < 12; half++) {
  const power = []
  for (let j = 0; j < 25; j++) {
    let sum = 0
    for (let i = 0; i < window; i++) {
      const sample = pcm.readInt16LE(2 * ((half*25+j)*window+i)) / 32768
      sum += sample*sample
    }
    power.push(sum/window)
  }
  const peak = Math.max(...power)
  console.log([half/2,(half+1)/2,db(power.reduce((a,b) => a+b)/25),
    (half/2 + power.indexOf(peak)*.02).toFixed(2),db(peak)].join('\t'))
}
