// S01 · Turna Göleti. Bütün sesler burada, çevrimdışı ve sabit tohumlarla üretilir.
import assert from 'node:assert/strict'
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs'

const { PI, abs, cos, exp, log10, max, min, round, sin, sqrt } = Math
const rate = 48_000
const frames = seconds => round(rate * seconds)
const tau = 2 * PI
const db = amplitude => 20 * log10(amplitude)
const directory = new URL('../assets/audio/', import.meta.url)
const check = process.argv.includes('--check')

// Her sesin kendi rastgele dizisi var. Başka bir katmanı değiştirmek fazını etkilemez.
function sound(seconds, channels, seed) {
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
  return { tracks, seconds, random, range, wash, bubble }
}

function wings() {
  const s = sound(2,1,0x8dc76fa3)
  const { wash, range } = s
  // Flight klibinde uçlar 0,16 sn'de tepeye çıkar. En hızlı iniş 0,65 sn,
  // alt dönüş 1,13 sn. Omuz ve uç tüyleri aynı anda hava itmez.
  wash(.586,.36,.38, 310,.75,.50, 0,.078)
  wash(.693,.29,.37, 149,.82,.86)
  wash(.741,.238,.32, 97,.91,.38)
  wash(.791,.17,.29, 226,.73,.40, 0,.046)
  wash(.692,.32,.35, 680,.65,.38, 0,.035)
  wash(.814,.26,.37, 1380,.81,.21, 0,.022)
  // Kanat açılırken tüyler sırayla birbirine sürtünür. Daha sessiz ve
  // geniş dönüşte ince sürtünmeler, kuvvetli vuruşta kalın hava sesi baskın.
  wash(1.604,.397,.408, 474,.74,.211, 0,.054)
  wash(1.688,.262,.348, 1060,.63,.133, 0,.038)
  wash(1.633,.293,.371, 210,.91,.135)
  wash(1.741,.21,.253, 2250,.81,.072, 0,.018)
  for (const [center,width,strength] of [[.16,.08,.14],[.65,.21,.86],[.865,.15,1],[1.066,.072,.36],[1.646,.235,.46]]) {
    for (let i=0; i<27; ++i) {
      const t = center + (range(-1,1)+range(-1,1))*width*.62
      const pitch = range(930,4270)
      wash(t, range(.003,.028),range(.014,.081), pitch,range(.95,2.6),
        strength*range(.036,.125)*sqrt(2300/pitch))
    }
  }
  return s
}

function water() {
  const s = sound(9.75,2,0x63db9941)
  const { wash, range, random, bubble } = s
  // Uzaktaki kıyı tek bir noktadan gelmez. Düşük ve orta frekanslı küçük
  // dalgalar ile daha yakındaki düzensiz çalkantılar ayrı katmanlarda.
  for (const pan of [-1,0,1]) {
    for (let i=0; i<6; ++i) {
      const t = i*s.seconds/6 + range(-.3,.3)
      wash(t,2,2.6, 310,.66,.11,pan,.22)
      wash(t+.16,2.4,1.9, 1300,.52,.077,pan,.084)
    }
  }
  // Köpükte yoğun, kıyı çekilirken seyrek damlalar. Yüksek kabarcıklar
  // kısa yaşar. Her dalgacığın çarptığı yer ve genişliği farklı.
  function spray(t, pan, level, span) {
    for (let i=0; i<84; ++i) {
      const pitch = 430*2**range(-.38,3.3)
      const dt = span*random()**1.45
      bubble(t+dt,pitch,level*range(.07,1.1)*sqrt(1050/pitch),
        pan+range(-.12,.12))
    }
  }
  for (let t=0; t<s.seconds; t+=range(.14,.36)) {
    const pan = range(-.84,.84), a = range(.12,.45)
    const length = range(.16,.48)
    wash(t,.09,length,range(330,1050),.92,a,pan,.026)
    wash(t+.04,.11,length,range(1700,3650),.79,a*.4,pan,.017)
    spray(t-.06,pan,a,length)
  }
  for (const [t,pan] of [[.23,.27],[1.44,-.67],[3.36,.72],[4.23,.27],[5.99,-.36],[7.65,.60],[9.18,-.76]]) {
    const a = range(.43,.69)
    wash(t,.39,.68,range(130,245),.99,a*.62,pan,.061)
    wash(t+.12,.17,.52,range(470,860),.84,a*.79,pan,.037)
    wash(t+.14,.22,.82,range(1870,3300),.69,a*.4,pan,.025)
    for (let i=0; i<4; ++i) {
      const p = pan+range(-.092,.092), beat=t+range(.025,.42)
      spray(beat,p,a,.15)
      bubble(beat,range(225,580),range(.94,1.69),p)
    }
  }
  return s
}

function wind() {
  const s = sound(10.25,2,0x1cebc15a)
  const { wash, range } = s
  // Yumuşak, geniş bir orman uğultusu ve korunun bir yanından diğerine
  // geçen esintiler. Yükseklerdeki ince yaprak sesi ayrı yönde yayılır.
  for (const pan of [-1,0,1]) {
    for (let i=0; i<4; ++i) {
      const t = i*s.seconds/4 + range(-.7,.7)
      wash(t,3.2,4,range(135,235),.73,.25,pan,.39)
      wash(t+.51,2.7,3.8,range(430,810),.66,.145,pan,.18)
      wash(t-.18,2.5,3.3,range(1240,2550),.67,.062,pan,.095)
    }
  }
  for (const [t,pan,level] of [[.45,.69,.63],[2.58,-.44,.98],[6.03,.65,.82],[7.9,-.87,.46]]) {
    wash(t,1.9,2.3,range(100,165),1.18,level*.37,pan,.39)
    wash(t+.37,1.5,2.1,range(236,530),.88,level*.46,pan,.26)
    wash(t+.65,1.8,1.52,range(900,1550),.77,level*.15,pan,.127)
    for (let j=0; j<40; ++j) {
      const drift=range(-1,1)
      wash(t+.49+drift,.11,range(.14,.47),range(1640,5280),range(.8,1.7),
        level*range(.015,.063),pan*(.41-drift*.36)+range(-.21,.21),range(.008,.036))
    }
  }
  return s
}

// PCM16, düşük anlamlı bayt önce yazılır. Stereo kanalların doğal dengesi korunur.
function encode({tracks}, target) {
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
function inspect(name, bytes, target, channels, seconds) {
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
  if (name==='wings') assert(time>.58 && time<.85,'Flight vuruşuyla uyumsuz tepe.')
  console.log(name, seconds+' sn', rms.toFixed(2)+' dBFS RMS', peak && db(peak).toFixed(2)+' dBFS tepe',
    time.toFixed(3)+' sn', 'döngü adımı', join.toFixed(2))
}

if (!check) mkdirSync(directory,{recursive:true})
for (const [name, synth, target, channels, seconds] of [
  ['wings',wings,-23.5,1,2], ['water',water,-37,2,9.75], ['wind',wind,-40,2,10.25]
]) {
  const file = new URL(name+'.wav',directory)
  const bytes = encode(synth(),target)
  inspect(name,bytes,target,channels,seconds)
  if (check) assert(bytes.equals(readFileSync(file)),name+'.wav dosyasını node scripts/flight-audio.mjs ile yenile.')
  else writeFileSync(file,bytes)
}
