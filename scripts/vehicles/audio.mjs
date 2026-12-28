// Original 48 kHz clips for the optional vehicle audio component. No samples,
// music, external tools or runtime synthesizer. A loop spans whole 720° cycles.
import assert from 'node:assert/strict'
import {mkdirSync,readFileSync,writeFileSync} from 'node:fs'
import {join} from 'node:path'
import {sound,encode,inspect} from '../sound-kit.mjs'
const {abs,exp,cos,sin,PI,round,tanh}=Math
const hz=48000, tau=2*PI

// Band-limited resonances from periodic input. Pass the entire buffer once
// before collecting samples so the filter's history is valid at the splice.
function filter(input,center,q){
  const a=tau*center/hz,alpha=sin(a)/(2*q)
  const b=alpha/(1+alpha),c=2*cos(a)/(1+alpha),d=(alpha-1)/(1+alpha)
  const out=new Float64Array(input.length)
  let x2=input.at(-2),x1=input.at(-1),y1=0,y2=0
  for(let pass=0;pass<2;pass++)for(let i=0;i<input.length;i++){
    const y=b*(input[i]-x2)+c*y1+d*y2
    out[i]=y
    x2=x1;x1=input[i];y2=y1;y1=y
  }
  return out
}

function motor(truck,load,sedan=false){
  const rpm=sedan?(load?2520:675):truck?(load?3000:840):(load?3840:970)
  const cycles=sedan?(load?63:21):truck?(load?65:26):(load?87:28)
  const clip=sound(120*cycles/rpm,1,rpm*1789)
  const {place,range}=clip
  const n=clip.tracks[0].length
  // Cross-plane V8 character on the truck, alternating banks on the GT.
  const banks=truck?[0,1,0,0,1,0,1,1]:[0,1,0,1,0,1,0,1,0,1]
  const firing=cycles*banks.length
  const slot=n/firing
  const low=sedan?94:truck?81:127
  const aloft=sedan?(load?.027:.061):load?.045:.091
  const variation=banks.map(()=>range(.65,1.28))
  const offset=banks.map(()=>range(-.000245,.000245))
  for(let k=0;k<firing;k++){
    const j=k%banks.length,b=banks[j]
    const lfo=1.51*sin(tau*k*3/firing)+.71*sin(tau*k*7/firing)+.29*cos(tau*k*19/firing)
    const wobble=slot*(aloft*lfo+range(-aloft,aloft))
    const t=(k*slot+wobble)/hz+offset[j]
    const gain=variation[j]*(b?.73:1)*range(load?.75:.58,1.19)
    const lead=sedan?(b?.00134:.00053):truck?(b?.0029:.00031):(b?.00142:.00015)
    // Pressure front, scavenging trough, gas turbulence and reflections
    // at the collector and tail pipe. Paths differ between the two banks.
    const decay=(sedan?.00279:truck?.0024:.00174)*range(.83,1.15)
    const size=round(decay*hz*7)
    const pressure=new Float64Array(size)
    for(let i=0;i<size;i++){
      const x=i/(hz*decay)
      const edge=1-exp(-x*(load?17:10))
      pressure[i]=edge*(exp(-x)*(1.15-1.25*x)+range(-.62,.62)*exp(-x*.74)*(load?.77:.43))
    }
    for(const [delay,a] of [[0,1],[.00132,-.38],[.0047,.43],[.0079,-.29],[.0116,.22],[.0173,-.12]])
      place(t+lead+delay*(sedan?.89:truck?1:.766),size,gain*a,0,i=>pressure[i])
    // Valve chatter and mechanical ticks are quieter on a loaded engine.
    const clatter=(load?.017:.088)*range(.61,1.18)
    place(t+.31*slot/hz,319,clatter,0,i=>exp(-i/63)*(sin(i*.33)+.6*range(-1,1)))
  }
  const wave=clip.tracks[0]
  const rumble=filter(wave,low,1.19)
  const core=filter(wave,truck?166:256,1.37)
  const rasp=filter(wave,sedan?289:truck?330:527,1.94)
  const intake=filter(wave,sedan?543:truck?691:1018,2.24)
  const block=filter(wave,2080,1.14)
  const hiss=filter(wave,3990,.96)
  const flow=Float64Array.from(wave,()=>range(-1,1))
  const gas=filter(flow,truck?167:229,.91)
  const induction=filter(flow,truck?464:774,1.37)
  const whine=filter(flow,truck?1211:1581,2.25)
  for(let i=0;i<n;i++){
    const roughness=(.91+.35*abs(wave[i]))*(1+.135*sin(6*tau*i/n))
    const air=roughness*(1.84*gas[i]+.72*induction[i]+.36*whine[i])
    const x=1.87*rumble[i]+1.38*core[i]+(load?.95:.51)*rasp[i]+(load?.84:.36)*intake[i]+(load?.78:.193)*air
    const pulses=load?1:1+.094*sin(11*tau*i/n)+.076*sin(cycles*tau*i/n)
    // Longer mufflers and less mechanical noise on the touring sedan.
    wave[i]=sedan
      ?pulses*tanh((load?1.2:.91)*(x*.83+.39*core[i]-.18*air))+.21*block[i]+.092*hiss[i]
      :pulses*tanh((load?1.75:1.19)*x)+.54*block[i]+.28*hiss[i]
  }
  return clip
}

function rubber(){
  const clip=sound(3.18,1,1273)
  const {tracks:[data],range}=clip
  const n=data.length
  const noise=Float64Array.from(data,()=>range(-1,1))
  const scuff=filter(noise,463,.82),grit=filter(noise,2807,.63)
  const hiss=filter(noise,5400,1.48),squeak=filter(noise,1120,15)
  // Continuous stick-slip with several broad wandering resonances.
  let f=0,g=0
  for(let i=0;i<n;i++){
    const x=tau*i/n
    const motion=sin(2*x+.9*cos(5*x))+.63*sin(9*x)+.31*cos(26*x)
    f+=tau*(958+118*motion+range(-83,83))/hz
    g+=tau*(1288+106*cos(7*x)+59*motion+range(-155,155))/hz
    const scrape=(.72+.2*sin(3*x)+.07*cos(x*57))*(1-exp(-i/230))*(1-exp((i-n)/230))
    data[i]=1.28*scuff[i]+.54*grit[i]+.17*hiss[i]+1.31*squeak[i]+scrape*(
      .22*sin(f)+.125*sin(g)+.044*sin(f*2+.8*g))
  }
  return clip
}

function impact(){
  const c=sound(.81,1,5319)
  const {wash,place,range}=c
  wash(.024,.022,.161,69,1.34,1)
  wash(.026,.019,.183,176,.97,.61)
  wash(.044,.033,.201,386,.72,.27)
  wash(.071,.053,.378,130,.82,.26)
  for(const [t,h,power] of [[.004,105,2.63],[.04,142,1.51],[.105,86,.78],[.183,220,.29]]){
    place(t,round(.38*hz),power,0,i=>{
      const x=i/hz
      return sin(tau*h*x*(.85+.61*exp(-x/.038)))*(1-exp(-x/.0027))*exp(-x/.043)
    })
    wash(t+.007,.006,.057,range(750,1270),.91,power*.103)
    wash(t+.011,.006,.039,range(2450,4100),1.2,power*.059)
  }
  // Damper rebound, chatter at the mounts, grit after initial contact.
  for(let j=0;j<2;j++){
    const t=.149+j*.128
    wash(t+.008,.008,.075,282,1.87,.49-j*.25)
    wash(t+.029,.006,.105,732,2.96,.174-j*.064)
    wash(t+.033,.005,.077,1897,1.65,.098-j*.041)
  }
  wash(.127,.101,.591,136,.78,.132)
  wash(.164,.111,.616,461,.78,.088)
  for(let i=0;i<33;i++)wash(range(.061,.48),.004,range(.008,.047),range(890,5400),2,.055)
  const a=c.tracks[0]
  for(let i=0;i<a.length;i++)a[i]=tanh(a[i]*.64)
  return c
}

export function writeSedanAudio(dir,check=false){
  for(const [name,load,target] of [['idle',false,-18.4],['load',true,-15.2]]){
    const sound=motor(true,load,true)
    const pcm=encode(sound,target)
    inspect(name,pcm,target,1,sound.seconds)
    const path=join(dir,name+'.wav')
    if(check)assert(pcm.equals(readFileSync(path)),path+' is out of date')
    else writeFileSync(path,pcm)
  }
}

export function writeAudio(dir,check=false){
  if(!check)mkdirSync(dir,{recursive:true})
  for(const [name,c,target] of [
    ['kora-idle',motor(true,false),-17.5],['kora-load',motor(true,true),-14.4],
    ['vela-idle',motor(false,false),-18],['vela-load',motor(false,true),-14.4],
    ['slip',rubber(),-17.5],['landing',impact(),-16.8],
  ]){
    const pcm=encode(c,target)
    inspect(name,pcm,target,1,c.seconds)
    const file=join(dir,name+'.wav')
    if(check)assert(pcm.equals(readFileSync(file)),file+' is out of date')
    else writeFileSync(file,pcm)
  }
}

if(import.meta.main)writeAudio(process.argv.slice(2).find(v=>v!=='--check')??'assets/vehicles/audio',process.argv.includes('--check'))
