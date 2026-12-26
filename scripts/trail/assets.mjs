// Model yerleşimi yalnız oluşturma sırasında gölün gerçek üçgenleriyle eşleştirilir.
// Yazılan TS projesi çalışma anında başka bir oyundan dosya istemez.
import {groundAt} from '../../game/lake.ts'

export function banks() {
  let seed=320712
  const random=()=>((seed=(Math.imul(seed,1664525)+1013904223)>>>0)/2**32)
  const rows=[]
  const fixed=n=>+n.toFixed(4)
  function put(name,x,z,scale,depth) {
    const y=groundAt(x,z)
    rows.push([name,...[x,y-depth,z,scale,random()*Math.PI*2].map(fixed)])
  }
  for(let i=0;i<306;i++) {
    const angle=random()*Math.PI*2,r=24.6+random()*19
    const x=.89*r*Math.sin(angle),z=r*Math.cos(angle)
    if(groundAt(x,z)<.06 || (z>19 && Math.abs(x)<5.1)) continue
    const gap=x>-12 && x<3 && z<-20 ? .36 : .75
    put('pine',x,z,.29+random()*gap,.13)
  }
  for (let i=0;i<102;i++) {
    const z=-37-random()*44
    put('pine',(random()-.5)*(35-z),z,.19+random()*.36,.2)
  }
  for (const [x,z,s] of [[-3.4,24.6,1.22],[3.7,25.8,1.09],[4.95,26.3,.86],
    [-4.7,25.7,.76],[-3.3,27.7,.94],[5.35,22.65,.8],[12.7,14.6,.58],
    [14.2,15.4,.7],[15.5,15.9,.65],[-12.65,4.25,.75],[-14,5.9,.9],[-15.4,4.7,1]]) {
    put('pine',x,z,s,.06)
  }
  for(let i=0;i<100;i++) {
    const a=random()*Math.PI*2,r=22.5+random()*4.5
    const x=.89*r*Math.sin(a),z=r*Math.cos(a)
    if(groundAt(x,z)>-.52 && (z<19 || Math.abs(x)>4.6)) put('stone',x,z,.61+random()*1.54,.23)
  }
  for(const [x,z,s] of [[3.9,22.4,1.72],[-4.9,22,1.65],[11.95,14.3,1.58],[-12.6,4.2,1.15],
    [3.1,25.15,.68],[-3.6,25,.79],[6.3,20.1,1.32],[-4.5,21.33,1.03]]) put('stone',x,z,s,.19)
  for(let i=0;i<200;i++) {
    const x=(2.24+random()*5)*(i%2?-1:1),z=21.6+random()*7.5
    if(groundAt(x,z)<.015) continue
    put(i%5===0?'flower':i%3===0?'fern':'grass',x,z,.84+random()*1.26,.03)
  }
  return 'export const banks: readonly [string, number, number, number, number, number][] = [\n'+
    rows.map(r=>'  '+JSON.stringify(r)).join(',\n')+'\n]\n'
}

// Kısa tahta vuruşları ve taban sürtünmesi. İki ayağın çekirdekleri ve rezonansı farklı.
export function footstep(right) {
  const rate=48000, n=Math.round(rate*.28)
  const wave=Buffer.alloc(44+2*n)
  wave.write('RIFF')
  wave.writeUInt32LE(wave.length-8,4)
  wave.write('WAVEfmt ',8)
  wave.writeUInt32LE(16,16)
  wave.writeUInt16LE(1,20)
  wave.writeUInt16LE(1,22)
  wave.writeUInt32LE(rate,24)
  wave.writeUInt32LE(2*rate,28)
  wave.writeUInt16LE(2,32)
  wave.writeUInt16LE(16,34)
  wave.write('data',36)
  wave.writeUInt32LE(2*n,40)
  let seed=right?719:113,low=0
  for(let i=0;i<n;i++){
    seed=(Math.imul(1664525,seed)+1013904223)>>>0
    const noise=seed/2**31-1
    low+=.18*(noise-low)
    const t=i/rate
    let x=0
    for(const [delay,level] of [[0,.75],[right ? .055 : .044,.34]]){
      const u=t-delay
      if(u<0)continue
      const phase=2*Math.PI*u*(right ? .94 : 1)
      const impact=.26*Math.sin(phase*86)+.16*Math.sin(phase*139)+.071*Math.sin(phase*242)
      x+=level*(1-Math.exp(-1600*u))*(impact*Math.exp(-34*u)+.56*low*Math.exp(-24*u)+
        .12*(noise-low)*Math.exp(-115*u))
    }
    wave.writeInt16LE(Math.round(Math.tanh(x)*22000*Math.min(1,(n-i)/500)),44+2*i)
  }
  return wave
}
