// Deterministic filtered noise, wrapped envelopes and 48 kHz PCM for Luma demos.
import assert from 'node:assert/strict'
const { PI, abs, cos, exp, log10, max, min, round, sin, sqrt } = Math
const rate = 48_000
const frames = seconds => round(rate * seconds)
const tau = 2 * PI
const db = amplitude => 20 * log10(amplitude)
// Her sesin kendi rastgele dizisi var. Başka bir katmanı değiştirmek fazını etkilemez.
export function sound(seconds, channels, seed) {
  const count = frames(seconds)
  const tracks = Array.from({length: channels}, () => new Float64Array(count))
  const random = () => {
    seed ^= seed << 13
    seed ^= seed >>> 17
    seed ^= seed << 5
    return (seed >>> 0) / 4294967296
  }
  const range = (a,b) => a + (b-a)*random()

  // İki bant geçiren süzgeçle her dokuyu kendi frekans aralığına yerleştir.
  // Aynı üreteç kısa tüy sesinden birkaç saniyelik esintiye kadar kullanılır.
  function texture(n, hz, q) {
    const angle = tau*hz/rate
    const alpha = sin(angle)/(2*q), b = alpha/(1+alpha)
    const c = 2*cos(angle)/(1+alpha), d = (alpha-1)/(alpha+1)
    const data = new Float64Array(n)
    let x1=0, x2=0, y1=0, y2=0, z1=0, z2=0, energy=0
    for (let i = -frames(3*q/hz); i<n; ++i) {
      const x = random() - random()
      const y = b*(x-x2) + c*y1 + d*y2
      const z = b*(y-y2) + c*z1 + d*z2
      x2=x1; x1=x; y2=y1; y1=y; z2=z1; z1=z
      if (i>=0) {
        data[i] = z
        energy += z*z
      }
    }
    return { data, rms: sqrt(energy/n) }
  }

  // Dikişi sönümleyip sessizleştirmeden süreyi aşan sesleri döngünün başına taşı.
  function place(start, n, amplitude, pan, sample) {
    let k = ((frames(start) % count) + count) % count
    const left = channels === 1 ? 1 : sqrt((1-pan)/2)
    const right = channels === 1 ? 0 : sqrt((1+pan)/2)
    for (let i=0; i<n; ++i) {
      const value = amplitude*sample(i)
      tracks[0][k] += value*left
      if (channels > 1) tracks[1][k] += value*right
      if (++k === count) k=0
    }
  }

  // Tepeye kadar ve tepeden sonra ayrı süreler. Aralıklı türbülans için
  // rastgele genlik noktalarını sürekli eğimle birleştir.
  function wash(peak, before, after, hz, q, amplitude, pan=0, flutter=0) {
    const n = frames(before+after), rise = frames(before)
    const { data, rms } = texture(n, hz, q)
    const stride = max(1, frames(flutter))
    let mod=1, step=0, a=0, b=range(.35,1.65)
    place(peak-before,n,amplitude/rms,pan,i => {
      if (flutter) {
        if (i%stride === 0) {
          a=b; b=range(.35,1.65); step=0
        }
        const t = step++/stride
        mod = a + (b-a)*t*t*(3-2*t)
      }
      const phase = i<rise ? i/rise : (n-i)/(n-rise)
      return data[i]*mod*(.5-.5*cos(PI*phase))
    })
  }

  // Küçük hava kabarcığının kısa ve hafifçe tizleşen sönümlü rezonansı.
  function bubble(start, hz, amplitude, pan) {
    const life = range(.007,.019)*sqrt(850/hz)
    const w = tau*hz/rate, slope = w*range(.022,.118)/frames(life)
    const damping = exp(-1/frames(life)), attack = exp(-1/frames(.00045))
    let phase=0, fade=1, edge=1
    place(start,frames(7*life),amplitude,pan,i => {
      phase += w + slope*i
      fade *= damping
      edge *= attack
      return sin(phase)*(1-edge)*fade
    })
  }
  return { tracks, seconds, random, range, wash, bubble, place }
}

// PCM16, düşük anlamlı bayt önce yazılır. Stereo kanalların doğal dengesi korunur.
export function encode({tracks}, target) {
  const n = tracks[0].length, channels = tracks.length
  const pcm = Buffer.alloc(44+2*n*channels)
  pcm.write('RIFF')
  pcm.writeUInt32LE(pcm.length-8,4)
  pcm.write('WAVEfmt ',8)
  pcm.writeUInt32LE(16,16)
  pcm.writeUInt16LE(1,20)
  pcm.writeUInt16LE(channels,22)
  pcm.writeUInt32LE(rate,24)
  pcm.writeUInt32LE(rate*channels*2,28)
  pcm.writeUInt16LE(channels*2,32)
  pcm.writeUInt16LE(16,34)
  pcm.write('data',36)
  pcm.writeUInt32LE(pcm.length-44,40)
  let power=0
  for (const track of tracks) {
    const avg = track.reduce((a,b)=>a+b,0)/n
    for (let i=0; i<n; ++i) {
      track[i] -= avg
      power += track[i]**2
    }
  }
  const scale = 10**(target/20)/sqrt(power/(n*channels))
  let offset = 44
  for (let i=0; i<n; ++i) {
    for (const track of tracks) {
      const x = round(track[i]*scale*32768)
      assert(abs(x)<32768, 'PCM16 aralığı aşıldı.')
      pcm.writeInt16LE(x,offset)
      offset += 2
    }
  }
  return pcm
}

// Dikişte son örnekle ilkinin aynı olması gerekmez. Adımın kanaldaki
// tipik örnek farkına göre sıçramadığını ve tepenin klibe uyduğunu sına.
export function inspect(name, bytes, target, channels, seconds) {
  const n = frames(seconds)
  assert.equal(bytes.length,44+2*n*channels)
  assert.equal(bytes.readUInt32LE(24),rate)
  assert.equal(bytes.readUInt16LE(22),channels)
  let peak=0, time=0, power=0, cross=0, join=0
  const at = (i,ch) => bytes.readInt16LE(44+2*(channels*i+ch))/32768
  for (let ch=0; ch<channels; ++ch) {
    let sum=0, steps=0, bias=0
    for (let i=0; i<n; ++i) {
      const x = at(i,ch)
      if (abs(x)>peak) { peak=abs(x); time=i/rate }
      sum += x*x
      bias += x
      if (i>0) steps += (x-at(i-1,ch))**2
      if (ch===1) cross += x*at(i,0)
    }
    power += sum
    join = max(join,abs(at(n-1,ch)-at(0,ch))/sqrt(steps/(n-1)))
    assert(abs(bias/n)<1/32768 && abs(db(sqrt(sum/n))-target)<.5,name)
  }
  const rms = db(sqrt(power/(n*channels)))
  assert(abs(rms-target)<.01 && join<5 && peak<1,name)
  if (channels===2) assert(abs(2*cross/power)<.95, 'Stereo kanallar çok benzer.')
  console.log(name, seconds+' sn', rms.toFixed(2)+' dBFS RMS', peak && db(peak).toFixed(2)+' dBFS tepe',
    time.toFixed(3)+' sn', 'döngü adımı', join.toFixed(2))
  return {peak,time,rms,join}
}
