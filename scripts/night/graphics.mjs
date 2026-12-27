import {hash,noise} from '../mesh-kit.mjs'
import {soundings} from './soundings.mjs'
import {paper} from './ink.mjs'
import {clamp,tau} from './craft.mjs'
const {sin,cos,floor,abs,hypot}=Math
// Five districts, four heights of glass, occupied rooms, silhouettes,
// maintenance rails and neon spill. Textures repeat vertically only.
function metropolis() {
  const a=paper(1536,'0f2038')
  const {rect,line,data}=a
  for(let i=0;i<6;i++) {
    const x=i*256, deck=[43,31,53,47,35,27][i]
    const cols=[11,14,8,12,16,18][i]
    const w=252/cols, rows=Math.round(a.n/deck),h=a.n/rows
    const body=[[19,40,67],[17,46,81],[34,58,91],[10,23,42],[19,36,56],[21,53,89]][i]
    rect(x,0,256,a.n,body)
    for(let j=0;j<rows;j++) {
      const k=j*31+7*i,y=j*h,level=hash(k,16)
      const lit=hash(k,21)>.44
      const warm=hash(k,73)>.943
      const std=warm?'b97d63':['1e98df','294eb5','65cbff','216bce','088fc5','238ed9'][i]
      const strip=warm?'ffa266':'85dbff'
      const o=h*(.43+.4*hash(i,482))
      rect(x,y,256,h,'040815',.12+level*.55)
      rect(x,y,256,1.5,'5396cb',.28+level*.25)
      rect(x,y+.66*h,256,.18*h,body,.95)
      if(j%(i+6)===1&&level>.4){
        rect(x,y+2,256,h-3,'090e22',.7)
        for(let q=0;q<6;q++)rect(x,y+3+q*3,256,1,'5192c5',.42)
        if(level>.76)rect(x+12,y+h-3,210,2.5,i===3?'ff5649':'3ad9ff')
        continue
      }
      for(let c=0;c<cols;c++) {
        const p=x+2+w*c, r=hash(k,c*334), occupied=r>.87||lit&&r>.549
        const bright=occupied?.34+.61*hash(k,c*448):.13*hash(k,c*43)
        const tint=hash(c+64,k)>.967?'bd724d':std
        rect(p,y+2,w-2,o,tint,bright)
        if(occupied) {
          rect(p+1,y+2,w-3,o*.34,strip,.25*bright)
          if(r>.767)rect(p+1,y+4,w*.76,h*.061+1,strip,clamp(bright+.12))
          if(r>.82&&r<.94)rect(p+w*.43,y+6,w*.09,o-8,'0d2342',.66)
          const d=hash(83+c,k)
          if(d>.61)rect(p,y+o*(1-d*.48),w-1,o*d*.49,'0c1c30',.59)
          if(d<.223)rect(p,y+3,w-1,o*d*3,'0b2441',.6)
          if(d>.72)rect(p+w*.73,y+o*.553,w*.19,o*.417,'0a1527',.7)
        }
        rect(p-1,y,1,h,'4885c6',.44)
        if((c+i)%3===1)rect(p+2,y+o+3,w-3,1,'62bdfc',.4)
      }
      if(i===1&&lit)rect(x+6,y+h-4,237,1,'4b91ec',level)
      if(i===3||i===4) {
        rect(x,y+h-8,255,6,'08121e',.93)
        rect(x,y+h-4,255,1,'679ca2',.42)
      }
    }
    for(let k=0;k<4;k++) {
      const p=x+22+k*56
      const t=hash(k,i)
      if(t<.69)continue
      rect(p,0,3+4*t,a.n,'0a1d2e',.85)
      rect(p,0,1,a.n,'5499d6',.6)
    }
    if(i===2||i===5) {
      const neon=i===2?'74efff':'bd87de'
      const q=i===2?23:174
      for(let j=-26;j<27;j++)rect(x+q+j+5,0,1,a.n,neon,.32*Math.exp(-abs(j)*.085))
      rect(x+q+2,0,4,a.n,neon,.98)
    }
    for(let y=0;y<a.n;y++)for(let j=x;j<x+256;j++){
      const id=3*(y*a.n+j),r=(j-x)/256,t=y/a.n
      const glow=1.93*(.52+.34*cos(2*tau*t+3*i+.4))*(.77+.23*cos(2*r))
      const rain=(.13+.54*noise(j/a.n,t,12,54)+.33*noise(j/a.n,t,65,4))
      const scale=.269+1.286*rain
      const b=glow*rain
      // Stray light inside the distant curtain wall and drifting mist.
      data[id]=data[id]**1.213/3.25*scale+2*b
      data[id+1]=data[id+1]**1.35/6.95*scale+7*b
      data[id+2]=data[id+2]**1.29/4.129*scale+25*b
    }
  }
  return a.finish(6)
}
function canopy(){
  const a=paper(256,'0e3417')
  for(let i=0;i<256;i++)for(let j=0;j<256;j++){
    const u=abs((i+.5)/128-1),v=j/256
    const pos=(v-.21*u-.028*sin(u*6))*11.8
    const edge=clamp((u-.67)*2.49),veil=noise(u,v,17)
    const veins=(.5+.5*cos(pos*tau))**11
    const b=.23+.27*v+.47*veil+.37*(1-u)+.39*veins+.27*edge
    const t=clamp((.033-u)*53)+clamp(5*(veil+edge-.996))*.48
    a.dot(i,j,[73*b+t*83,132*b+t*66,46*b+t*24])
  }
  return a.finish(10)
}
const images={counter,personal,soundings,canopy,manual,metropolis,grid,terminal,amber:()=>terminal(true),blueprint,assembly:()=>blueprint(1),service:()=>blueprint(2),atlas,plate,mark}
export function graphics(emit,keys=Object.keys(images)) {
  for(const key of keys)emit('maps/'+key+'.png',images[key]())
}
function grid(){
  const a=paper(384,'102039')
  for(let i=-10;i<=10;i++)a.line(192+i*12,212,192+i*69,384,1.25,'db63b9')
  for(let i=0;i<25;i++)a.rect(0,210+.29*i*i,384,1.6,'bc63a7')
  for(let i=0;i<3;i++)for(let j=0;j<25;j++){
    const y=k=>215-(1-i*.18)*(32+64*cos(k*.47+i*3)+51*hash(k,i))
    a.line(j*16,y(j),j*16+16,y(j+1),1,i===2?'8480be':'67bfff')
    if(j%3===0)a.line(j*16,y(j),192,208,.5,'67bfff',.5)
  }
  a.type('LOW TIDE',24,21,3,'c9f4fa')
  return a.finish(17)
}

import {terminal,section} from './instruments.mjs'

function blueprint(drawing=0) {
  const a=paper(672,['b3acad','b8bcc5','cdccbc'][drawing])
  const {frame,line,type,rect,circle}=a
  const ink='434958',minor='7e7980'
  frame(14,14,644,644,2,ink)
  frame(27,27,618,618,1,minor)
  for(let i=0;i<6;i++) {
    type(String(i+1),69+i*105,16,1,ink)
    type('ABCDEF'[i],17,70+i*103,1,ink)
  }
  type(['STERN   /  RETAINING RING','ELEVATION   /  PORT','ACCESS   /  FEED'][drawing],44,46,1.9,ink)
  type('N  /  E-11',508,46,1.74,ink)
  line(27,73,644,73,1,ink)
  const leaflet=(x,y,j,len)=> {
    for(let k=0;k<j;k++) {
      for(let d=0;d<len;){
        const width=Math.min(4+hash(d,k)*35,len-d)
        rect(x+d,y+7*k,width,2,ink,.72)
        d+=width+4
      }
    }
  }
  if(drawing===0){
    section(a,218,287,154,1.24,ink,minor)
    for(const r of [1,6,11,22,51,58,74]) {
      frame(487-r,147+r,2*r,288-2*r,2,minor)
      for(const y of [133+r,441-r])rect(480-r,y,14+2*r,4,ink)
    }
    for(let i=0;i<73;i++)line(448+i*1.57,210,427+i*1.57,357,1,ink,.65)
    leaflet(66,471,5,156)
    leaflet(400,471,5,202)
  } else if(drawing===1) {
    for(const y of [127,329]){
      frame(92,y,472,157,2,ink)
      for(let k=0;k<6;k++) {
        const x=94+k*78
        frame(x,y+4,77,148,2,minor)
        frame(x+6,y+19,64,99,2,ink)
        for(let i=0;i<6;i++)rect(x+18,y+28+i*6,40,2,ink)
        line(x+7,y+94,x+68,y+117,2,minor)
        circle(x+35,y+133,7,3,ink)
        line(x,y-25,x,y+176,1,minor)
      }
      for(const x of [76,581])line(x,y-33,x,y+186,1,minor)
      line(65,y-17,598,y-17,1,ink)
      line(65,y+170,598,y+170,1,ink)
    }
  } else {
    for(let i=0;i<24;i++){
      const y=94+i*17.1
      if(i%6===0)rect(43,y,585,12,ink,.43)
      else {
        line(43,y+12,630,y+12,1,minor)
        type(String(803417+i*43),48,y+1,1,ink)
        leaflet(118,y+2,1,182+hash(71,i)*106)
        type(i%4===1?'D4 - 2':'S1 - 6',506,y+1,1.4,ink)
        frame(590,y,11,10,1,ink)
        if(i%5)line(592,y+6,602,y,2,ink)
      }
    }
    for(const x of [106,478,568])line(x,94,x,497,1,ink)
  }
  frame(27,533,618,112,2,ink)
  for(const i of [262,404,568])line(i,534,i,645,2,ink)
  for(const i of [560,582,609])line(28,i,403,i,1,ink)
  for(const i of [542,568,593,624])leaflet(36,i,1,183)
  type('BAY  /  16',419,551,2.04,ink)
  type('A-'+(31+drawing),421,588,5.4,ink)
  type('EA',583,565,3,ink)
  type('117',581,598,2.1,ink)
  circle(332,587,38,3,'923e39',.72)
  type('OK',313,578,3,'923e39',.75)
  return a.finish(21)
}

function atlas(){
  const a=paper(768,'172534'),{line,rect,frame,circle,type}=a
  const water=(s)=>431+87*sin(s/118)+53*cos(s/67)+19*cos(s/27)
  for(let i=0;i<20900;i++){
    const x=10+hash(i,65)*747,y=10+hash(i,757)*747
    if(abs(y-water(x))<22||abs(x-490+223*sin(y/144))<13)continue
    rect(x,y,2+hash(i,18)*6,1+hash(i,3)*3,i%47===0?'f0a75b':'7d9eaa',.26+hash(i,3)*.47)
  }
  for(let j=0;j<15;j++)for(let i=0;i<82;i++){
    const at=k=>33+j*51+sin(k*.1+j)*47+19*cos(5*j+k*.257)+7*sin(k*.412)
    const col=j===7?'efc899':'a3b7b6'
    line(i*9.33,at(i),(i+1)*9.33,at(i+1),j===7?3.5:1.06,col,.71)
    if(j%2===0)line(at(i),i*9.33,at(i+1),(i+1)*9.33,1.63,'9faba7',.68)
  }
  for(let i=0;i<192;i++) {
    line(i*4,water(i*4),i*4+4,water(i*4+4),36,'31546d')
    for(const s of [-1,1])line(i*4,water(i*4)+s*24,i*4+4,water(i*4+4)+s*24,1.5,'b9ada3')
  }
  for(let i=0;i<14;i++) {
    const x=51+hash(772,i)*666,y=72+hash(87,i)*645
    circle(x,y,14,2,'dfcfab')
    rect(x-3,y-3,7,7,'d26a3b')
  }
  rect(15,13,347,65,'1b2b39')
  type('THE LOWER CITY',27,28,3.6,'e3ce9b')
  frame(12,12,744,744,3,'d4dddc')
  return a.finish(23)
}
function plate(){
  // Letterforms in sign space. The plate is approximately five times wider
  // than it is high, so the strokes below are compensated for its aspect.
  const a=paper(1024,'cb8b2a'),{line,rect,type,frame}=a
  const ink='141518'
  frame(6,23,1011,977,5,'874e11')
  for(const [x,y,w,h] of [[136,558,184,84],[351,257,105,122],[382,597,79,82]]) {
    rect(x,y,w,h,ink)
    for(let j=0;j<w/8-1;j++) {
      const a=x+5+j*8
      rect(a,y+19,1+hash(a,55)*4.05,24+21*hash(a,12),'d2922f')
    }
  }
  rect(83,478,3,162,ink)
  rect(51,611,35,28,ink)
  for(let j=0;j<5;j++)rect(52+j*6,568,4,22,ink)
  type('DB  /  034293',53,756,9,ink,1,.24)
  type('26.03  -  C',394,768,11,ink,1,.15)
  type('P     9',56,397,9.9,ink,1,.21)
  type('EAST BAY  /  117  -  E6',365,470,8,ink,1,.13)
  rect(548,27,5,969,ink)
  for(let j=0;j<735;j++){
    const v=j/735
    const curve=(a,b)=>Math.sqrt(Math.max(0,1-((v-a)/b)**2))
    // Painted big numerals, rounded shoulder, open counter.
    const w=68*clamp((.34-v)/.162)
    rect(666-w,139+j,63+w,1,ink)
    if(v<.655){
      const left=880-111*curve(.58,.58)
      const right=v<.226 ? 880+81*curve(.264,.264)
        :880-46*curve(.538,.34)
      rect(left,139+j,right-left,1,ink)
    }
    if(v>.338){
      const R=101*curve(.669,.331),r=38*curve(.669,.144)
      rect(873-R,139+j,R-r,1,ink)
      rect(873+r,139+j,R-r,1,ink)
      if(r>0)rect(873-r,139+j,r*2,1,'cb8b2a')
    }
  }
  for(let i=0;i<26000;i++){
    const x=hash(i,859)*1024,y=hash(i,166)*1024
    const edge=abs(x/512-1)**8+abs(y/512-1)**8
    if(hash(i,126)<.051+edge*.47)rect(x,y,hash(i,29)**4*3+.51,2+hash(i,26)**4*16,ink,.14+hash(i,78)*.64)
  }
  for(let y=0,k=0;y<1024;y++)for(let x=0;x<1024;x++) {
    const t=.893+.098*noise(x/1024,y/1024,17,4)+.034*noise(x/1024,y/1024,41,27)
    const patina=t-.12*abs(x/512-1)**22-.18*abs(y/512-1)**11
    for(let c=0;c<3;c++,k++)a.data[k]*=patina
  }
  return a.finish(29)
}
function manual(){
  const a=paper(384,'17405a')
  const {line,type,circle,rect}=a
  const paperInk='b7d4d9'
  type('NIGHT SHIFT',31,30,4.46,paperInk,1,.96)
  type('AFTER HOURS   /   016',31,75,2.1,paperInk,1,.73)
  rect(27,105,330,3,'74c2d3')
  for(let i=0;i<27;i++) {
    const y=160+i*7
    line(29,y,302,y-21*sin(i*2.33)-41,1.28,'94e5e3',.46)
  }
  type('DISPATCH   ROUTES',32,350,2,'edb15b',1,.76)
  return a.finish(28)
}
function mark() {
  const a=paper(256,'201c2c')
  for(let i=0;i<3;i++)a.circle(106+21*i,85+26*i,55,10,'da62ac',1,-1.34,3.87)
  for(let i=0;i<2;i++)a.line(80+37*i,208,116+37*i,59,11,'da62ac')
  return a.finish(12)
}

// White-on-phosphor numerals. Six indexed drums share this texture.
function counter() {
  const p=paper(384,'010309')
  for(let i=0;i<10;i++) {
    const x=96*(i%4),y=128*floor(i/4)
    p.type(String(i),x+17,y+15,14,'65ffff',1,.884)
    for(let j=0;j<23;j++)p.rect(x,y+4+j*5,96,1,'082638',.418)
  }
  return p.finish(3)
}
function personal() {
  const p=paper(768,'183443')
  const {type,line,rect,circle}=p
  // Transfer card, with a small punch, transit bands and an optical serial.
  for(let i=0;i<94;i++) {
    const h=7+hash(77,i)*84
    rect(i*8,153-h,7,h,'4299aa',.167+hash(9,i)*.47)
  }
  rect(0,0,501,46,'c8b475')
  type('LOWER CITY    /    TRANSIT',19,13,2.39,'1b272d',1,.87)
  type('16',18,62,12.3,'f6edd9')
  type('RESIDENT',189,69,3.88,'d3e4e6')
  type('LEVEL 04   +   01',193,109,1.932,'eefef8',.9,.77)
  rect(0,158,512,23,'091a29')
  rect(0,211,489,122,'307080')
  rect(0,232,492,25,'172e46')
  for(let i=0;i<69;i++){
    const h=hash(i,777)
    rect(138+3*i,277,1+2*h,27,'031420',.8)
  }
  type('C 16  /  0502 A',130,310,1.8,'b4c4c1')
  for(let i=0;i<18;i++)circle(622,149,39+i*7,2,'988560',.5)
  // Screen-printed wrap, litre markings, diagram and batch code.
  rect(0,352,768,164,'e2dbce')
  rect(0,372,768,64,'156477')
  rect(0,447,768,9,'de9246')
  for(const x of [5,351]) {
    for(let i=0;i<4;i++)line(x+11*i,427,x+21+11*i,383,4,'e5f5e4')
    type('S A L T',x+91,386,5.11,'edf3ed')
    type('SPRING WATER   /   500 ML',x+15,471,2.79,'203136',1,.621)
    for(let i=0;i<20;i++)rect(x+244+i*3,463,1+hash(i,x),32,'364146')
  }
  return p.finish(8)
}
