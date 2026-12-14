// One continuous fabric pattern over the desktop, the bend and the hanging hem.
const { sin, cos, PI, abs, min, max, exp, hypot, round } = Math
const tau = 2 * PI
const ramp = x => min(1, max(0, x))
const blend = (a, b, t) => a + t * (b - a)
const unit = a => a.map(x => x / hypot(...a))
const sub = (a,b) => a.map((x,i) => x - b[i])
const cross = ([x,y,z],[i,j,k]) => [y*k-z*j,z*i-x*k,x*j-y*i]

// A chain of eight-point rosettes inside two narrow rows of couching.
// Measure across and along each band in the same units to keep stitches round.
function embroidery(u,v) {
  const x=min(u,1-u), y=1.84*min(v,1-v), d=min(x,y)
  if (d>.105) return 0
  const long=x<y ? y : x
  const runs=x<y ? 8 : 4
  const spacing=((x<y ? .92 : .5)-.056)/runs
  const t=(long-.056)/spacing
  const a=abs(t-round(t))*spacing, b=abs(d-.056)
  const star=min(max(a,b),(a+b)*.7071)
  const wire=(x,r) => ramp((r+.0009-abs(x))/.0018)
  const border=max(wire(d-.012,.0023),wire(d-.018,.001),
    wire(d-.093,.0021),wire(d-.100,.001))
  const knot=max(wire(star-.023,.0023),wire(star-.013,.0015),
    wire(hypot(a,b),.0051),wire(a+b-.052,.0018))
  const braid=wire(b-.026-.007*cos(t*tau),.0014)
  return max(border,knot,braid)
}

export function addCloth({mapped, point, noise, top}) {
  const cloth=mapped('Indigo velvet and couched gold thread',768,.62,(u,v,speck) => {
    const nap=noise(u,v,8,15)*.45+noise(u,v,23,37)*.31+noise(u,v,75,123)*.24
    const warp=cos(tau*192*u), weft=cos(tau*224*v)
    const twill=sin(tau*(96*u+112*v))
    const stitch=cos(tau*(132*u-201*v))
    const yarn=.5+.16*warp+.16*weft+.18*twill
    const thread=embroidery(u,v)
    const pile=.54+.58*nap+.19*yarn+.24*speck
    const shine=.75+.14*stitch+.22*speck+.12*nap
    const dye=[34,44,87], gilt=[224,174,86]
    const rgb=dye.map((c,i)=>blend(c*pile,gilt[i]*shine,thread))
    return [rgb,blend(.81-.18*nap,.32+.09*speck,thread),.74*thread,
      .25*yarn+.13*speck+thread*(.53+.18*stitch),.88+.12*yarn]
  })

  // Each ridge wanders at its own rate. Its derivatives give smooth normals
  // across the bend, independent of the number of rows used to tessellate it.
  const ridges=[
    // centre, width, height, lateral excursion, frequency, phase
    [.068,.038,.029,.039,4.9,1.4],
    [.188,.062,.067,.061,3.3,.36],
    [.31,.024,.025,.032,5.2,.11],
    [.418,.075,.045,.039,4.4,2.2],
    [.566,.042,.081,.068,3.6,2.7],
    [.737,.086,.056,.074,3.8,2.6],
    [.889,.035,.031,.039,7.2,.4],
    [.988,.024,.013,.013,4.2,1.9],
  ]
  const edge=1.439, radius=.044, arc=PI*radius/2, thickness=.0035
  const width=80, flat=40, bend=10, fall=14, rows=flat+bend+fall
  const stride=width+1, sheet=stride*(rows+1)
  function surface(i,j,inside) {
    const u=i/width
    const start=.052+.096*u+.017*sin(9*u)-edge
    const end=arc+.355+.147*u+.04*sin(7*u+.8)+.023*sin(15*u)
    const s=j<=flat ? start*(1-j/flat) : j<=flat+bend ? arc*(j-flat)/bend
      : arc+(end-arc)*(j-flat-bend)/fall
    let h=.0058-thickness*inside, hu=0, hs=0
    for (const [c,w,a,e,f,p] of ridges) {
      const phase=s*f+p
      const t=(u-c-e*sin(phase))/w
      const height=a*exp(-t*t)*(.77+.23*cos(phase*1.7))
      const slope=-2*t*height/w
      h+=height
      hu+=slope
      hs-=slope*e*f*cos(phase)+a*exp(-t*t)*.391*f*sin(phase*1.7)
    }
    const sway=7.5*s+u*2
    const x=1.558+.986*u-.064*s+.013*sin(sway)
    const xu=.986+.026*cos(sway), xs=-.064+.0975*cos(sway)
    // A shallow ridge sits above the row of brass fasteners in the bench.
    const t=(x-1.92)/.073, lift=.006*exp(-t*t), slope=-2*t*lift/.073
    h+=lift
    hu+=slope*xu
    hs+=slope*xs
    const theta=ramp(s/arc)*PI/2, C=cos(theta), S=sin(theta)
    const y=top-radius+(radius+h)*C-max(0,s-arc)
    const z=edge+(radius+h)*S+min(0,s)
    const k=s>0 && s<arc ? 1+h/radius : 1
    const du=[xu,hu*C,hu*S], ds=[xs,hs*C-k*S,hs*S+k*C]
    const n=unit(inside ? cross(du,ds) : cross(ds,du))
    point(cloth,[x,y,z],n,u,(s-start)/(end-start))
  }
  for(let side=0; side<=1; ++side) {
    for(let j=0; j<=rows; ++j) for(let i=0; i<=width; ++i) {
      const k=cloth.p.length/3, l=k+stride
      surface(i,j,side)
      if(i===width || j===rows) continue
      if(side) cloth.idx.push(k,k+1,l,k+1,l+1,l)
      else cloth.idx.push(k,l,k+1,k+1,l,l+1)
    }
  }
  // Close each edge with an independent strip to keep its sharp hem normal.
  const pos=k=>cloth.p.slice(3*k,3*k+3)
  function hem(offset,step,count,du,dv) {
    for(let i=0; i<=count; ++i) {
      const j=offset+step*i, k=cloth.p.length/3
      const a=pos(j), b=pos(j+sheet)
      const line=sub(pos(i===count?j:j+step),pos(i===0?j:j-step))
      const n=unit(cross(sub(b,a),line))
      const u=cloth.uv[2*j], v=cloth.uv[2*j+1]
      point(cloth,a,n,u,v)
      point(cloth,b,n,u+du,v+dv)
      if(i<count) cloth.idx.push(k,k+1,k+2,k+2,k+1,k+3)
    }
  }
  hem(0,stride,rows,.0035,0)
  hem(rows*stride,1,width,0,-.002)
  hem(sheet-1,-stride,rows,-.0035,0)
  hem(width,-1,width,0,.002)
}
