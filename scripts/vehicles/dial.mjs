import assert from 'node:assert/strict'
import {execFileSync} from 'node:child_process'

// The visible instrument cluster in a 960×600 driver's-eye capture. Use the
// actual lenses and horizontal badge, excluding sky, HUD, radio and pedals.
function marks(pixels) {
  if(!pixels.length)return null
  const n=pixels.length
  const avg=fn=>pixels.reduce((sum,[x,y])=>sum+fn(x,y),0)/n
  const x=avg(x=>x),y=avg((x,y)=>y)
  const xx=avg((i,j)=>(i-x)**2),yy=avg((i,j)=>(j-y)**2),xy=avg((i,j)=>(i-x)*(j-y))
  // Principal axis of the coloured pixels, in image space modulo 180°.
  // JSON stores both +0 and -0 as 0. Keep the in-memory measurement identical.
  const round=v=>Math.round(v*100)/100+0
  return {n,x:round(x),y:round(y),angle:round(Math.atan2(2*xy,xx-yy)*90/Math.PI)}
}
export function cluster(path){
  const rgbs=execFileSync('ffmpeg',['-v','error','-i',path,'-vf','crop=140:208:410:300','-frames:v','1','-pix_fmt','rgb24','-f','rawvideo','-'])
  return readCluster(rgbs)
}

// A steering wheel held straight during the variable-step replay. Separate
// horizontal bands before finding their centroids. The sun can illuminate a
// strip of the dashboard more brightly than the badge during hard braking.
// Search the entire crop without assuming the badge stays at its first Y.
function levelBadge(hot) {
  const bands=[]
  for(const point of hot){
    if(!bands.length || point[1]>bands.at(-1).at(-1)[1]+1)bands.push([])
    bands.at(-1).push(point)
  }
  const candidates=bands.filter(band=>{
    const xs=band.map(p=>p[0])
    const width=Math.max(...xs)-Math.min(...xs)+1
    const height=band.at(-1)[1]-band[0][1]+1
    return width>=25 && width<=66 && height>=7 && height<=22 && width>2*height && band.length>40
  })
  return candidates.length===1?marks(candidates[0]):null
}

export function readCluster(rgbs,straight=false) {
  assert.equal(rgbs.length,140*208*3)
  let red=[],hot=[]
  for(let k=0;k<rgbs.length;k+=3){
    const x=410+k/3%140,y=300+Math.floor(k/420)
    const r=rgbs[k],g=rgbs[k+1],b=rgbs[k+2]
    if(x>=449&&x<=495&&y>=316&&y<=401&&r>g+27&&r>b+24)red.push([x,y])
    if(x>=443&&x<=518&&y>=398&&y<=492&&(Math.min(r,g,b)>115 && Math.abs(r-b)<55 || (b>125 && b-r>30 && g-r>14)))hot.push([x,y])
  }
  // Reject isolated highlights outside the hub. At the original seat
  // distance, the winged badge spans ~54 px and the PRND bar ~6 px.
  const mid=hot.map(([x,y])=>y).sort((a,b)=>a-b)[hot.length>>1]
  const badge=straight?levelBadge(hot):marks(hot.filter(([,y])=>Math.abs(y-mid)<26))
  const selector=marks(red.filter(([x,y])=>x>464 && y>(badge?.y??455)*.54+135))
  const needle=marks(red.filter(([x,y])=>x<477 && (!selector || y<selector.y-5)))
  return {badge,needle,selector}
}

export function measureCluster(base){
  const read=key=>cluster(base+'-'+key+'.png')
  const {badge,needle,selector}=read('driver')
  const {badge:fast,needle:lifted}=read('speed')
  const {selector:reverse}=read('driver-r')
  const {badge:steered}=read('turn')
  return {badge,fast,steered,needle,lifted,selector,reverse}
}

// The emblem is 11 mm above the steering axis and 21 mm out on its pad
// (sedan/console.py). Intersect a pixel ray with that pad in the 960 × 600
// seat view. The offset resolves the 180° ambiguity of the wing highlights.
export function wheelAngle(mark) {
  const focal=300/Math.tan(65*Math.PI/360)
  const down=.164, slope=Math.hypot(1,down)
  const y=(299.5-mark.y)/focal
  const dy=(y-down)/slope, dz=(-1-down*y)/slope
  const ny=.374149,nz=.927369
  const distance=(.021-.302*ny-.557*nz)/(dy*ny+dz*nz)
  const right=(mark.x-479.5)*distance/focal
  const up=(.302+dy*distance)*nz-(.557+dz*distance)*ny
  const radius=Math.hypot(right,up)
  const degrees=Math.atan2(right,up)*180/Math.PI
  const residual=Math.abs((degrees-mark.angle+450)%180-90)
  return {degrees,radius,residual}
}

export function checkWheel(straight,turned) {
  const a=wheelAngle(straight), b=wheelAngle(turned)
  for(const m of [a,b]){
    assert(Math.abs(m.radius-.011)<.003 && m.residual<15,JSON.stringify(m))
  }
  assert(Math.abs(a.degrees)<8 && Math.abs(b.degrees)>12,JSON.stringify({a,b}))
  return b.degrees
}

export function checkCluster(sample){
  const {badge,fast,steered,needle,lifted,selector,reverse}=sample
  const detail=JSON.stringify(sample)
  assert([badge,fast,steered].every(s=>s?.n>=40),detail)
  assert([needle,lifted].every(s=>s?.n>=12),detail)
  assert([selector,reverse].every(s=>s?.n>=3),detail)
  assert(Math.abs(badge.angle)<8 && Math.abs(fast.angle)<8,detail)
  checkWheel(badge,steered)
  assert(needle.angle< -10 && lifted.angle>25,detail)
  assert(selector.x-reverse.x>9,detail)
  // Same camera, no steering input in the two captures. The emblem must
  // remain fixed to within antialiasing and the shift in specular highlights.
  assert(Math.hypot(badge.x-fast.x,badge.y-fast.y)<3,detail)
}
