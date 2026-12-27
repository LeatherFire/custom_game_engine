// One sheet of ink for the visitor side. A print above the settee, a ferry
// directory, painted numerals and brass inspection labels in the lower margin.
// Artwork and lettering are drawn at build time, never in the game.
import {hash,noise} from '../mesh-kit.mjs'
import {paper,col} from './ink.mjs'
import {clamp} from './craft.mjs'
const {cos,sin,abs,min,max,floor,hypot}=Math
const mix=(a,b,t)=>a.map((k,i)=>k+(b[i]-k)*clamp(t))
export function soundings() {
  const n=1024
  const p=paper(n,'10131f')
  const {dot,rect,line,frame,circle,type}=p
  // Night ferry, under a planet and a breaking cloud bank.
  const sky=['181831','79315e','e55576','ff995c','9f5371'].map(col)
  const sea=col('172c45'),glare=col('ffab81'),paperWhite='e6d7bd'
  for(let y=0;y<588;y++)for(let x=0;x<n;x++){
    const u=x/n,v=y/588,t=min(3.97,v*5.48),i=floor(t),r=hypot(x-656,y-218)
    let c=mix(sky[i],sky[i+1],t-i)
    c=mix(c,glare,.39*(1-clamp((r-112)/307))**3)
    c=mix(c,mix(col('fff5d6'),glare,(y-117)/136),clamp(112.5-r))
    const cloud=.57*noise(u,v,6,25)+.32*noise(u,v,10,63)+.11*noise(u,v,37,96)
    if(cloud>.56)c=mix(c,col('5c3760'),clamp((cloud-.56)*6)*.77)
    if(y>367) {
      const unit=(y-368)/227
      const wave=noise(u,v,31,184)*.76+noise(u,v,9,68)*.24
      const q=abs(x-656+57*(wave-.5))
      c=mix(col('96566f'),sea,unit*1.54+.43*wave)
      c=mix(c,glare,.95*clamp((wave-.4)*4)*clamp(1.46-q/(53+181*unit)))
    }
    dot(x,y,c)
  }
  for(let i=0;i<186;i++) {
    const x=hash(i,23)*n,y=hash(76,i)*148
    if(hypot(x-656,y-218)>117)rect(x,y,1+hash(i,55),1,'ffd2aa',hash(i,58))
  }
  for(const r of [122,128,232])circle(656,218,r,1.2,paperWhite,.49)
  // Ridge lines meet the strait. Fine, uneven lines of reflected light break
  // up the land/sea boundary and surround the ferry.
  for(let j=0;j<4;j++){
    const color=['9e4667','693765','342847','14182c'][j]
    const h=364+j*14
    for(let x=0;x<n;x++){
      const u=x/n, f=.54*noise(u,.17*j,9)+.26*noise(u,.17*j,22)+.13*noise(u,.17*j,49)+.07*noise(u,.17*j,125)
      const dist=max(0,abs(x-(621-84*sin(j*3.1)))-j*89)
      const height=max(0,(.49+f)*(dist*.37-9*j)+24*(3-j)-1)
      if(height<=0)continue
      rect(x,h-height,1,height+1,color)
      const below=height*.36*hash(x,j+42)
      rect(x,h+1,1,below,color,.45)
      if(hash(x,19*j)>.946)rect(x,h-3-8*hash(j,x),3,1.2,'ffc183',.94)
    }
  }
  for(let i=0;i<1510;i++){
    const x=hash(13,i)*1024,y=368+hash(888,i)*228
    line(x,y,x+(y-311)*.11*hash(i,96),y,.35+.68*hash(i,22),i%4?'181930':paperWhite,i%4?.44:.2)
  }
  const soot='0e1224'
  function ferry(x,y,s){
    const stripe=(l,t,w,h,c=soot)=>rect(x+l*s,y+t*s,w*s,h*s,c)
    stripe(-62,-14,144,14)
    stripe(-54,-27,118,15)
    stripe(-36,-40,48,14)
    stripe(-39,-42,55,4)
    stripe(37,-45,15,19)
    stripe(-31,-64,3,26)
    stripe(-37,-57,16,2)
    stripe(-50,-22,110,6,'f3a579')
    stripe(-32,-37,41,7,'ffde96')
    for(let i=0;i<16;i++)stripe(-48+i*7,-23,3,9)
    for(let i=0;i<6;i++)stripe(-32+i*7,-38,2,9)
    for(let i=0;i<17;i++)stripe(-66-i,-17+i,157,1)
    for(let i=0;i<58;i++) {
      const j=i%3
      stripe(-61+(i*37%137),2+hash(i,90)*25,hash(i,78)*18,1.5,j?'ffb282':soot)
    }
    line(x-67*s,y,x-253*s,y+24*s,1.2,'f5988b')
  }
  ferry(633,433,.886)
  for(let i=0;i<6;i++) {
    const x=466+i*24+13*sin(i),y=231-5*i+11*sin(2*i),w=5+7*hash(277,i)
    line(x-w,y-4,x,y+1,1.9,soot)
    line(x,y+1,x+.65*w,y-5,1.7,soot)
  }
  // Signal mast with beacons, rigging and loose wires in the foreground.
  for(const x of [236,131,360]){
    const top=x===236?79:x===131?163:287
    const end=x===236?531:x===131?506:561
    for(const s of [-1,1]){
      line(x,top,x+s*13,end,6,soot)
      line(x+s*8,top+73,x+s*97,end,1.8,soot)
    }
    for(let y=top+42;y<end;y+=31) {
      const w=(y-top)*13/(end-top)
      line(x-w,y,x+w,y+31,1.5,soot)
      line(x+w,y,x-w,y+31,1.5,soot)
      line(x+w,y,x-w,y,2.5,soot)
    }
    rect(x-27,top+61,54,6,soot)
    rect(x-20,top+79,40,4,soot)
    rect(x-4,top-1,8,5,'ffbc77')
    for(let j=0;j<3;j++) {
      const [stop,y]=x===131?[236,79]:x===236?[360,287]:[131,163]
      const length=abs(stop-x)
      for(let k=0;k<length;k++) {
        const a=k/length,b=(k+1)/length
        const sag=t=>top+62+(y-top)*t+(141+39*j)*t*(1-t)
        line(x+(stop-x)*a,sag(a),x+(stop-x)*b,sag(b),1.26,soot,.81)
      }
    }
  }
  for(let x=0;x<n;x++){
    const h=max(0,(521-x)*.31+noise(x/n,.282,18)*39-11)+hash(x,63)*7
    rect(x,593-h,1,h,soot)
    if(x<391&&hash(x,19)>.945)rect(x,604-h,3,1.5,'e47368',.62)
  }
  rect(721,509,281,68,soot,.84)
  type('S O U N D I N G S',738,519,3.05,paperWhite,.98,.797)
  type('NIGHT FERRY    /    LATE SUMMER     02.16',739,558,1.49,paperWhite,.932,.648)
  frame(11,11,1002,578,3,paperWhite,.82)
  // Wayfinding and maintenance stencil atlas. Leave clear gutters for mips.
  rect(0,608,1024,160,'172732')
  frame(9,617,1006,142,5,'e8b450')
  type('16',48,638,14.4,'f4bc52',1,1.04)
  type('RESIDENTIAL   /   WEST',291,642,5.5,'dbe0cf',1,.666)
  type('SERVICE LIFT     01  TO  24',294,708,3.38,'84d2d1')
  rect(842,681,112,13,paperWhite)
  for(const s of [-1,1])line(965,687,917,687+s*39,14,paperWhite)
  rect(0,783,493,236,'25303a')
  type('N',18,814,22,'e8e6d1')
  type('16',176,804,25,'e8e6d1')
  rect(17,993,424,6,'dfbd76')
  rect(510,783,512,236,'d29843')
  type('NO STEP',538,821,8,soot)
  type('MAINT  /  720 A',538,921,4,soot)
  for(let j=0;j<9;j++)rect(536+49*j,971,31,11,soot)
  return p.finish(10)
}
