import {paper} from './ink.mjs'
import {hash} from '../mesh-kit.mjs'
import {tau} from './craft.mjs'
const {sin,cos,floor,abs,min}=Math

// A mechanical section of the pressure hatch. Circles pre-compensate the
// display's physical aspect ratio. Tick marks follow the same part radius.
export function section(a,x,y,s,aspect,ink,minor) {
  const X=p=>x+p*s/aspect, Y=p=>y+p*s
  const arc=(r,lo,hi,w,c=ink,o=1)=>{
    const count=Math.ceil(r*s*abs(hi-lo)*.64)
    for(let j=0;j<count;j++) {
      const t=lo+(hi-lo)*j/count, q=lo+(hi-lo)*(j+1)/count
      a.line(X(cos(t)*r),Y(sin(t)*r),X(cos(q)*r),Y(sin(q)*r),w,c,o)
    }
  }
  for(const r of [.211,.435,.551,.702,.749,.812,.97,1])arc(r,0,tau,r>.9?2:1,minor)
  for(let k=0;k<68;k++){
    const t=tau*k/68, start=k%4===0?.812:.907
    a.line(X(cos(t)*start),Y(sin(t)*start),X(cos(t)*.96),Y(sin(t)*.96),1.03,ink,.76)
  }
  for(let k=0;k<6;k++) {
    const t=tau*k/6-.56
    for(const q of [t-.16,t+.16]){
      a.line(X(cos(q)*.22),Y(sin(q)*.22),X(cos(q-.13)*.689),Y(sin(q-.13)*.689),2.14,ink)
    }
    arc(.722,t-.216,t+.115,1.97,ink)
    arc(.994,t-.306,t+.132,3.3,ink)
    a.circle(X(.882*cos(t)),Y(.882*sin(t)),s*.026,1.4,ink)
  }
  for(const k of [-1,1]) {
    a.line(X(-1.32),Y(k),X(1.3),Y(k),1,minor,.8)
    a.line(X(k),Y(-1.31),X(k),Y(1.28),1,minor,.8)
    a.line(X(0),Y(k*1.086),X(0),Y(k*.21),1.5,ink,.7)
  }
  a.line(X(-1.12),Y(.112),X(1.58),Y(.112),1.32,ink,.74)
  arc(.153,0,tau,2.41)
  arc(.612,1.47,3.192,3.46)
  arc(1.21,2.66,5.331,1.1)
  for(let i=0;i<11;i++){
    const x=X((aspect>1.7?1.82:1.246)+.046*i)
    const h=Y(.4+.56*sin((i+2)*.76))-y
    a.frame(x,y-.12*s-abs(h),4,abs(h)*2,1.36,ink,.81)
  }
}
function status(a,x,y,n,color,step=16,stretch=1) {
  for(let i=0;i<n;i++){
    const seed=(x+3*y)%983, b=hash(i,211+seed)
    const h=y+step*i
    a.type(String(101+(seed+i*7)%898)+'  '+((i+seed)%5===0?'TX':'RX')+'   '+String(1243+seed+i*26),x,h,1.27,color,.89,stretch)
    a.rect(x+118*stretch,h,Math.ceil(42*b)+8,1.88,color,.78)
  }
}

export function terminal(alt=false) {
  const n=768
  const a=paper(n*2,alt?'251320':'052137')
  const {rect,line,circle,frame,type}=a
  const white=alt?'ffebbc':'a9f2ff',ink=alt?'ff9f59':'28cffe',cyan=alt?'ed6130':'0395c9'
  const under=alt?'371823':'062b41'
  for(let k=0;k<4;k++){
    const x=k%2*n,y=floor(k/2)*n
    const head=(label,u,v,w)=>{
      rect(x+u,y+v,w,28,cyan,.67)
      type(label,x+u+9,y+v+7,2.08,white,1,.83)
      rect(x+u+w-23,y+v+8,12,10,white)
    }
    for(let j=0;j<46;j++) {
      rect(x,y+19*j,n,1.1,cyan,.14)
      rect(x+j*16.73,y,1.04,n,cyan,.14)
    }
    if(k<3) {
      rect(x+9,y+10,n-18,n-19,cyan,k===0?.27:.58)
      frame(x+12,y+12,n-24,n-24,1.6,ink)
      head(['CLOCK GROUP    013   /   AZIMUTH','TRAM ROUTING    16   /   WEST SHUNT','MANIFEST     /     E-04'][k],19,19,730)
      rect(x+27,y+48,710,2,white)
    }
    if(k===3) {
      type('COUPLER ASSEMBLY     048-646    /    SECTION A-A',x+19,y+29,2.08,white,.87,.648)
      section(a,x+209,y+406,236,1.89,ink,cyan)
      for(const j of [0,1,2]){
        const X=x+244+j*121,Y=y+577-j*81
        line(X,Y,X+56,Y+82,1,white)
        line(X+56,Y+82,X+146,Y+82,1,white)
        type('C  '+(322+j*47),X+57,Y+59,1.65,white,.9,.78)
        frame(X+54,Y+56,84,24,1.07,cyan)
      }
      head('REV   146.2',547,89,191)
      status(a,x+566,y+148,11,ink,17,.94)
      frame(x+548,y+120,189,243,1.31,cyan)
      for(let j=0;j<12;j++)rect(x+563+13*j,y+391,9,14+63*hash(45,j),j===9?white:cyan)
      for(let j=0;j<6;j++)line(x+517,y+517+j*21,x+677+j*10,y+517+j*21,1.21,cyan)
      type('16B     /     03     -     2400',x+549,y+688,1.73,ink,.97,.83)
    }
    if(k===0) {
      section(a,x+267,y+321,191,1.424,white,ink)
      head('PRIMARY   /   COIL',514,77,215)
      status(a,x+531,y+141,14,ink,22)
      rect(x+521,y+476,184,7,ink)
      for(let p=0;p<4;p++){
        const v=y+599+p*29
        for(let j=0;j<320;j++) {
          const f=z=>v+7*sin(z*.174+p)+sin(z*.261)*7+5*hash(p,z)
          line(x+44+j*2.1,f(j),x+46+j*2.1,f(j+1),1.53,p%2?white:cyan)
        }
      }
      type('TRACKING    011.98 / 188.02',x+60,y+542,2.09,white,1,.78)
      type('01',x+642,y+542,2.31,white)
    }
    if(k===1){
      // Occupied blocks, an inlet and the track under the observation port.
      rect(x+22,y+71,431,374,under,.61)
      const water=t=>y+258+49*cos(.024*t)+14*sin(t*.053)
      for(let i=0;i<2061;i++){
        const u=25+hash(i,16)*405,h=y+82+hash(i,73)*339
        if(abs(h-water(u))<26)continue
        rect(x+u,h,1+hash(i,31)*11,2+hash(2,i)*6,ink,.54)
      }
      for(let j=0;j<140;j++){
        const d=j*3+26
        for(const h of [-21,21])line(x+d,water(d)+h,x+d+3,water(d+3)+h,1.5,cyan)
      }
      circle(x+256,y+242,86,1.7,ink)
      line(x+209,y+242,x+334,y+242,2,white)
      line(x+256,y+151,x+256,y+331,2,white)
      frame(x+22,y+72,434,375,1.76,ink)
      type(alt?'RELAY HOLD':'LINE CLEAR',x+478,y+89,3.86,white,1,.834)
      type(alt?'00.00':'63.04',x+475,y+145,6.42,ink)
      status(a,x+492,y+233,12,white,17,1.12)
      for(let j=0;j<3;j++){
        const px=25+j*244
        head(['WAYPOINTS','STATIONS','TRANSFER'][j],px,477,225)
        frame(x+px,y+506,225,227,1.49,cyan)
        status(a,x+px+8,y+523,11,ink,17,1.12)
      }
    }
    if(k===2) {
      for(let j=0;j<3;j++){
        const px=29+j*241
        head(['CREW    /    09','PATROL   B','DELIVERY'][j],px,87,226)
        rect(x+px,y+115,228,617,under,.61)
        frame(x+px,y+115,228,617,1.4,cyan)
        for(let v=0;v<29;v++){
          const py=y+126+v*20.6
          if(v%2===0)rect(x+px,py-3,227,18,cyan,.24)
          if(v===7&&j===1)rect(x+px,py-3,227,18,white,.58)
          type((j+1)+'.'+(v+23)+'  >  '+(11453+v*17+j*101),x+px+8,py,1.49,white)
          type(v%6===0?'HOLD':(v*3+8)+'.'+(v+j)%9,x+px+173,py,1.42,ink,.87)
        }
      }
    }
    for(let j=0;j<18;j++)rect(x+29+j*12,y+741,8,4,j%4===0?white:cyan)
  }
  for(let i=1;i<2*n;i+=4)rect(0,i,n*2,1,'041122',.217)
  return a.finish(7)
}
