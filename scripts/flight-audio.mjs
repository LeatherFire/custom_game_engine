// S01 · Turna Göleti. Bütün sesler burada, çevrimdışı ve sabit tohumlarla üretilir.
import assert from 'node:assert/strict'
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs'

import {sound,encode,inspect} from './sound-kit.mjs'

const { sqrt } = Math
const directory = new URL('../assets/audio/', import.meta.url)
const check = process.argv.includes('--check')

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

if (!check) mkdirSync(directory,{recursive:true})
for (const [name, synth, target, channels, seconds] of [
  ['wings',wings,-23.5,1,2], ['water',water,-37,2,9.75], ['wind',wind,-40,2,10.25]
]) {
  const file = new URL(name+'.wav',directory)
  const bytes = encode(synth(),target)
  const {time}=inspect(name,bytes,target,channels,seconds)
  if (name==='wings') assert(time>.58 && time<.85,'Flight vuruşuyla uyumsuz tepe.')
  if (check) assert(bytes.equals(readFileSync(file)),name+'.wav dosyasını node scripts/flight-audio.mjs ile yenile.')
  else writeFileSync(file,bytes)
}
