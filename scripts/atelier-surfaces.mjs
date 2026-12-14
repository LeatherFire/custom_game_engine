// Periodic material functions sampled once when the GLB is built. Each
// returns sRGB, roughness, metal, height, occlusion and optional varnish.
const { sin, cos, min, max, abs, floor, round, sqrt, hypot } = Math
const tau = 2 * Math.PI
const clamp = x => max(0,min(1,x))
const blend = (a,b,t) => a.map((x,i)=>x+(b[i]-x)*t)
const scale = (c,f) => c.map(x=>x*f)
const edge = (d,width,soft=.0014) => clamp(.5+(width-abs(d))/soft)
const fract = x => x-floor(x)

export function surfaces({mapped,noise,hash}) {
  function field(u,v) {
    return .44*noise(u,v,6)+.31*noise(u,v,19)+.16*noise(u,v,67)+.09*noise(u,v,177)
  }

  // Hairline cracks in a fired glaze. Warp a periodic cell network and
  // measure proximity to the bisector between the two closest nuclei.
  function crazing(u,v,w,h) {
    const x=fract(u)*w, y=fract(v)*h
    let a=10,b=10
    for (let j=floor(y)-1;j<=floor(y)+1;j++) for (let i=floor(x)-1;i<=floor(x)+1;i++) {
      const ix=(i+w)%w, iy=(j+h)%h
      const dx=i+.12+.76*hash(ix,iy)-x
      const dy=j+.12+.76*hash(iy,ix+41)-y
      const r=dx*dx+dy*dy
      if(r<a){b=a;a=r}
      else b=min(r,b)
    }
    return max(0,1-23*(sqrt(b)-sqrt(a)))
  }

  const walnut=mapped('Oiled walnut • worn lacquer',1024,.68,(u,v,t)=>{
    const cloud=field(u,v)
    const knot=hypot((u-.63)*.69,(v-.44)*1.5)
    const swell=max(0,.17-knot)**2
    const y=v+.05*noise(u,v,3,4)+.012*noise(u,v,7,14)+.004*noise(u,v,12,36)+2.7*swell
    const early=noise(u,y,5,54), late=noise(u,y,21,246)
    const fibre=noise(u,y,69,503)
    const pores=clamp((noise(u,y,120,458)-.68)*4)
    const ring=(.5+.5*sin(tau*(y*38+early+late*.05)))**7
    const scar=clamp((noise(u+.28*v,v-.22*u,5,404)-.86)*9)*noise(u,v,23)
    const rim=abs(hypot(u-.746,v-.694)-.072)
    const stain=clamp((.004+.002*late-rim)*240)*clamp(3*cloud-.7)
    const wear=clamp((cloud+.15*t-.68)*5+stain+1.4*scar)
    const grain=.56+.39*early+.32*late+.20*fibre+.075*t-.31*ring-.29*pores-.3*stain
    const tone=blend([111,61,34],[171,122,83],.65*wear)
    const brown=scale(tone,grain*(1-12*swell))
    return [brown,.34+.18*late+.22*wear,0,.24*fibre+.16*late-.44*pores-.24*scar-.15*ring+.14*t,
      1-.19*pores,.86-.79*wear,.21+.18*cloud+.3*wear]
  })

  const brass=mapped('Brushed brass • verdigris',512,.52,(u,v,t)=>{
    const oxide=.75*field(u,v)+.17*noise(u,v,3,6)+.08*t
    const tarnish=clamp((oxide-.445)*6)
    const green=clamp((oxide-.607)*17)
    const tool=noise(u,v,6,428), pits=clamp((noise(u,v,183)+t*.14-.83)*9)
    const fresh=scale([247,199,126],.82+.21*tool+.09*t)
    const aged=blend(blend(fresh,[121,68,33],.7*tarnish),[48,128,108],green)
    return [scale(aged,1-.45*pits),.165+.22*oxide+.092*tool+.32*green+.21*pits,
      .99-.83*green-.1*tarnish,.15*tool+.1*t-.63*pits-.32*green,1-.4*pits]
  })

  const tile=mapped('Eight-point star • crazed enamel',512,.84,(u,v,t)=>{
    const wash=field(u,v), grit=noise(u,v,111)
    const x=abs(u-.5), y=abs(v-.5), a=max(x,y), b=(x+y)*.7071
    const star=min(a,b), outer=max(a,b)
    const chip=clamp((wash+.19*grit-.68)*8)
    const joint=clamp((a+.015*chip+.002*t-.484)*145)
    const crack=crazing(u+wash*.042,v+noise(v,u,12)*.028,8,8)*clamp(3*wash-.72)
    const band=min(abs(star-.29),abs(star-.345),abs(outer-.205),abs(outer-.235),
      abs(star-.075),abs(a-.454),abs(outer-.522))
    const gilt=clamp((.012-band)*425-.38*t)*(1-chip)
    const ground=outer<.205 || star>.345 ? [23,43,55] : star<.29 ? [64,90,96] : [117,120,111]
    const color=blend(blend(ground,[195,149,87],gilt),[96,83,71],joint)
    const intact=clamp(1-.78*chip-.85*crack-joint)
    return [scale(color,(.55+.81*wash+.12*grit)*(1-.45*crack)),.36+.21*wash+.3*joint,
      .58*gilt,.31*wash-.98*joint+.17*gilt-.14*chip-.35*crack+.07*t,
      1-.49*joint-.17*crack,.64*intact,.19+.18*wash]
  })

  // A hand-painted lotus band beneath the transparent glaze. U follows
  // a full revolution, V is height from foot to rim of the thrown pot.
  function ceramic(name,size,base,light,ink) {
    return mapped(name,size,.52,(u,v,t)=>{
      const wash=field(u,v), speck=noise(u,v,177,163)
      const ripple=noise(u,v,5,237)
      const x=abs(fract(u*8+.5+.024*(wash-.5))-.5)
      const y=(v-.16)/.52+.018*(wash-.5)
      const arch=.57+.362*cos(x*Math.PI)
      const panel=clamp((arch-y)*150)*clamp(y*80)
      const stroke=(z,w=.009)=>edge(z,w,.009)
      const petal=(cx,cy,lean,w,h) => {
        const dx=(x-cx-lean*(y-cy))/w
        const dy=(y-cy)/h
        return (1-dx*dx-dy*dy)*min(w,h)*.5
      }
      const leaf=max(petal(0,.465,0,.105,.29),petal(.191,.386,.528,.078,.204),
        petal(.245,.218,.905,.128,.119))
      const rim=max(stroke(y-.072),stroke(y-.12,.006),stroke(y-1.058,.018),stroke(y-.993))
      const curl=stroke(hypot(x-.336,y-.535)-.061,.011)
      const gold=max(stroke(arch-y,.014),stroke(arch-y-.045,.006),rim,
        panel*max(stroke(leaf,.009),curl,stroke(hypot(x,y-.823)-.021,.018)))
      const glaze=clamp(.9+wash*1.2-.68+noise(u,v,53,6)*.27)
      let c=blend(base,light,.15+.72*wash+.14*speck)
      c=blend(c,ink,.63*panel)
      c=blend(c,light,clamp(leaf*55)*(.57+.39*wash))
      const crack=crazing(u+.016*wash,v+noise(v,u,14)*.013,36,19)*clamp(wash*2.1-.4)
      const dust=clamp((speck+.23*t-.965)*11)
      const gilt=gold*clamp(1.45-t*.32-dust-.56*wash)
      const stain=clamp(1.24-v*5)*.42+clamp((wash-.72)*5)*.39
      const col=blend(c,[231,180,91],gilt)
      const f=(.73+.28*wash+.085*ripple+.07*t)*(1-.39*crack-.46*dust-stain)
      return [scale(col,f),.26+.22*wash+.18*dust,.83*gilt,
        .6*wash+.07*t+.076*ripple-.32*crack-.47*dust+.18*gilt,
        1-.26*dust-.12*crack,glaze*(1-.8*crack)*(1-.6*gilt),.135+.14*wash+.25*dust]
    })
  }
  const turquoise=ceramic('Iznik • copper glaze',1024,[7,49,61],[57,157,154],[7,32,55])
  const porcelain=ceramic('Porcelain • cobalt slip',512,[158,161,154],[240,222,182],[27,63,95])
  return {walnut,brass,tile,turquoise,porcelain}
}
