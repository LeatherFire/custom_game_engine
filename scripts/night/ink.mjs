// Small texture-space drawing kit for fabricated lettering, line art and signs.
// Coordinates run down the page. Every graphic is generated from these strokes.
import {png,hash} from '../mesh-kit.mjs'
import {clamp,tau} from './craft.mjs'
const {abs,floor,ceil,cos,sin,hypot,max,min}=Math
// 5 by 7 counters, numerals and panel labels.
const glyphs={
 A:'0e11111f111111',B:'1e11111e11111e',C:'0f10101010100f',D:'1e11111111111e',
 E:'1f10101e10101f',F:'1f10101e101010',G:'0f10101311110f',H:'1111111f111111',
 I:'1f04040404041f',J:'0702020212120c',K:'11121418141211',L:'1010101010101f',
 M:'111b1515111111',N:'11191915131311',O:'0e11111111110e',P:'1e11111e101010',
 Q:'0e11111115120d',R:'1e11111e141211',S:'0f10100e01011e',T:'1f040404040404',
 U:'1111111111110e',V:'111111110a0a04',W:'11111115151b11',X:'11110a040a1111',
 Y:'1111110a040404',Z:'1f01020408101f','0':'0e11131519110e','1':'040c040404040e',
 '2':'0e11010204081f','3':'1e01010601011e','4':'02060a121f0202','5':'1f101e0101110e',
 '6':'0e10101e11110e','7':'1f010204080808','8':'0e11110e11110e','9':'0e11110f01010e',
 '/':'01010204081010','-':'0000001f000000','.':'00000000000606',':':'00040000000400',
 '+':'0004041f040400','%':'19190204081313','>':'00100804081000'
}
export const col=s=>typeof s==='string'?s.match(/../g).map(x=>parseInt(x,16)):s
export function paper(n,base) {
  const data=new Uint8ClampedArray(n*n*3)
  function dot(x,y,c,o=1) {
    if(x<0||y<0||x>=n||y>=n)return
    const p=3*(floor(x)+floor(y)*n)
    for(let i=0;i<3;i++)data[p+i]+=o*(c[i]-data[p+i])
  }
  function rect(x,y,w,h,color,o=1){
    const c=col(color)
    for(let j=max(0,floor(y));j<min(n,y+h);j++)
      for(let i=max(0,floor(x));i<min(n,x+w);i++)dot(i,j,c,o)
  }
  rect(0,0,n,n,base)
  function line(x,y,u,v,size,color,o=1) {
    const c=col(color),r=size/2,dx=u-x,dy=v-y
    // Short spans keep work proportional to stroke length.
    const l=max(1,ceil(hypot(dx,dy)*1.32))
    for(let i=0;i<=l;i++){
      const cx=x+dx*i/l,cy=y+dy*i/l
      for(let k=ceil(cy-r-.45);k<=cy+r+.45;k++)for(let j=ceil(cx-r-.45);j<=cx+r+.45;j++)
        dot(j,k,c,o*clamp(r+.51-hypot(j-cx,k-cy)))
    }
  }
  function circle(x,y,r,width,color,o=1,start=0,end=tau) {
    const count=max(16,ceil(r*(end-start)*.52))
    const at=i=>start+(end-start)*i/count
    for(let i=0;i<count;i++)line(x+r*cos(at(i)),y+r*sin(at(i)),x+r*cos(at(i+1)),y+r*sin(at(i+1)),width,color,o)
  }
  function frame(x,y,w,h,l,color,o=1){
    for(const j of [x,x+w-l])rect(j,y,l,h,color,o)
    for(const j of [y,y+h-l])rect(x,j,w,l,color,o)
  }
  function type(text,x,y,s,color,o=1,stretch=1) {
    for(const letter of text){
      const key=glyphs[letter]
      if(key)for(let j=0;j<7;j++) {
        const row=parseInt(key.slice(j*2,j*2+2),16)
        for(let i=0;i<5;i++)if(row&(16>>i))rect(x+i*s*stretch,y+j*s,s*stretch,s,color,o)
      }
      x+=6*s*stretch
    }
  }
  function finish(grain=0){
    if(grain)for(let p=0;p<data.length;p+=3) {
      const noise=(hash(p,n)-.5)*grain
      for(let j=0;j<3;j++)data[p+j]+=noise
    }
    return png(n,data)
  }
  return {n,data,dot,rect,frame,circle,line,type,finish}
}
