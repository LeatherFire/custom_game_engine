// Original field textures made from filtered noise and damped resonances.
// The room and the storm have different periods. A passing pod is always
// attached to its moving model, so the listener can turn around mid-pass.
import {sound as field,encode,inspect} from '../sound-kit.mjs'
const {sin,cos,exp,PI,sqrt}=Math
const rate=48000, tau=PI*2

function spill({wash,range,seconds}) {
  for(const pan of [-1,1])for(let i=0;i<5;i++){
    const t=seconds*i/5
    wash(t,2.16,2.62,range(119,180),.7,.191,pan,.71)
    wash(t-.7,3.12,2.14,range(279,460),.68,.117,pan,.21)
    wash(t+.44,2.21,2.4,range(1100,1340),.73,.071,pan,.31)
    wash(t,2.1,2.6,range(2430,3010),.51,.044,pan,.14)
  }
  for(let j=0;j<5;j++) {
    const t=range(0,seconds)
    wash(t,1.6,2.8,range(51,88),1.4,.243,range(-.48,.48),.34)
  }
}

function downpour({seconds,range,wash,bubble,random}) {
  for(let i=0;i<9;i++){
    const t=i*seconds/9
    for(const [f,l] of [[375,.32],[1280,.42],[2643,.37],[4650,.218],[7600,.097]])
      wash(t,1.48,1.75,f,.61,l,0,.143)
  }
  // Drops on the glass, larger ones ring briefly on the metal sill.
  for(let i=0;i<3120;i++){
    const t=range(0,seconds),f=range(800,6100)
    const a=.5+random()**5*4
    wash(t,.00076,range(.009,.029),f,range(1,3.9),.29*a)
    if(a>3.77) {
      const hz=range(460,1990)
      bubble(t,hz,.589*sqrt(860/hz),0)
      wash(t+.002,.0019,.071,hz*.82,4.67,.056*a)
    }
  }
}

function rotor({wash,seconds,place}){
  for(let i=0;i<6;i++){
    wash(i*seconds/6,.156,.167,168,.8,.19)
    wash(i*seconds/6+.022,.174,.155,686,.94,.073)
  }
  const n=rate*seconds
  place(0,n,.235,0,i=>{
    const x=tau*i/n
    return (sin(48*x)+.32*sin(96*x)+.124*sin(155*x))*(.91+.077*cos(x*6))
  })
}
function pass({seconds,place,wash}){
  wash(1.197,1.07,1.246,86,.99,.52,0,.23)
  wash(1.146,.872,1.116,427,.93,.394,0,.16)
  wash(1.19,.605,.67,1929,.674,.081)
  const shift=(t,f)=>tau*f*(1.079*t-.04*t*t)
  place(0,seconds*rate,.23,0,i=>{
    const t=i/rate
    return (sin(shift(t,167))+.48*sin(shift(t,348)))*sin(PI*t/seconds)**7
  })
}
function toggle({wash}) {
  for(const t of [.017,.073]) {
    wash(t,.0014,.024,2388,1.526,.75)
    wash(t+.002,.002,.044,686,1.89,.42)
    wash(t+.007,.003,.038,377,6.49,.31)
  }
}
function hatch({wash}){
  wash(.06,.048,.26,127,1.46,.54)
  wash(.41,.34,.39,421,.69,.19,0,.035)
  wash(.49,.41,.313,135,.56,.22,0,.13)
  wash(.763,.01,.29,67,1.41,.43)
  for(const t of [.069,.745])wash(t,.012,.084,879,1.17,.25)
}
function radio({wash,range}) {
  for(const t of [.076,1.42]){
    wash(t,.014,.09,1472,1.4,.432)
    wash(t,.005,.048,294,2.4,.319)
  }
  wash(.73,.667,.712,2310,.92,.174,0,.035)
  // Fleeting tuning interference inside the narrow-band signal.
  for(let j=0;j<18;j++){
    const t=.173+j*.057+range(-.026,.03)
    wash(t,.014,.087,range(416,1874),range(1.5,5.21),range(.014,.32))
  }
}
function step({wash,range}) {
  wash(.05,.043,.143,range(83,118),.951,.717)
  wash(.063,.021,.129,range(277,348),.74,.318)
  wash(.159,.052,.132,365,.41,.241)
  for(let i=0;i<9;i++)
    wash(range(.045,.179),.011,.028,range(1116,3291),1.43,.059)
}
const clips={
  room:[8.625,2,-37.4,spill], storm:[11.25,1,-28.5,downpour],
  vent:[.875,1,-33.1,rotor], glide:[2.5,1,-24.7,pass],
  relay:[.19,1,-26.4,toggle], door:[1.11,1,-24.5,hatch], radio:[1.603,1,-26.8,radio],
  sole:[.307,1,-27.9,step], heel:[.297,1,-28.6,step],
}
export const sounds=Object.keys(clips)
export function sound(write) {
  for(const [name,[seconds,channels,db,synth]] of Object.entries(clips)) {
    const seed=[...name].reduce((s,c)=>Math.imul(31,s)+c.charCodeAt(0),170309)
    const generator=field(seconds,channels,seed)
    synth(generator)
    const bytes=encode(generator,db)
    inspect(name,bytes,db,channels,seconds)
    write(name+'.wav',bytes)
  }
}
