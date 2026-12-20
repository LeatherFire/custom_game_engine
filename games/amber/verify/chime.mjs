// Özgün cam tınısı, örnek kütüphanesi kullanmaz.
import {writeFileSync} from 'node:fs'
const hz=48000, samples=28800
const file=Buffer.alloc(44+samples*2)
file.write('RIFF')
file.writeUInt32LE(file.length-8,4)
file.write('WAVEfmt ',8)
file.writeUInt32LE(16,16)
file.writeUInt16LE(1,20)
file.writeUInt16LE(1,22)
file.writeUInt32LE(hz,24)
file.writeUInt32LE(2*hz,28)
file.writeUInt16LE(2,32)
file.writeUInt16LE(16,34)
file.write('data',36)
file.writeUInt32LE(samples*2,40)
for(let i=0;i<samples;i++){
  const t=i/hz,p=t*2*Math.PI*659.25
  const chime=Math.sin(p)+.48*Math.sin(p*1.5)+.22*Math.sin(p*3.01)*Math.exp(-7*t)
  const gain=(1-Math.exp(-260*t))*Math.exp(-7*t)*Math.min(1,(samples-i-1)/1000)
  file.writeInt16LE(Math.round(10500*gain*chime),44+i*2)
}
writeFileSync(new URL('../assets/audio/amber.wav',import.meta.url),file)
