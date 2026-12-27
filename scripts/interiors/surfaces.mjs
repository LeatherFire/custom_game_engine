// Shared materials. Base colour is sRGB. Normal and ORM are linear. A map
// may be reused with a different measured tile length or colour multiplier.
import { noise, png, surfaceMaps } from '../mesh-kit.mjs'

const {sin,cos,abs,min,max,floor,hypot,PI}=Math
const tau=2*PI
const tint=(rgb,f)=>rgb.map(v=>v*f)
const clamp=t=>min(1,max(0,t))
const fract=t=>t-floor(t)
const grey=v=>[v,v,v]
export function rgb(hex) {
  return hex.match(/../g).map(s=>{
    const v=parseInt(s,16)/255
    return v<=.04045?v/12.92:((v+.055)/1.055)**2.4
  })
}

// Longitudinal cut. Late wood follows warped annual rings and long open
// pores cross the finer grain. Coordinates wrap on both axes.
function oak(u,v,t) {
  const a=noise(u,v,4,6),b=noise(u+.31,v,8,12)
  const r=v+.058*a+.019*b+.005*noise(u,v,21,40)
  const knots=.8*cos(tau*(2*u+.34*b))+.45*sin(tau*(3*v+.51*a))
  const contour=tau*(27*r+knots)
  const rings=(.5+.5*sin(contour))**6
  const rays=noise(u,r,22,426)
  const fibres=noise(u,r,116,357)
  const pore=clamp((noise(u,r,48,291)-.67)*4.3)*(.58+.42*rings)
  const value=.79+.057*(b-.5)+.129*(a-.5)-.078*rings+.14*(rays-.4)+.092*fibres-.113*pore+.041*(t-.5)
  return [tint([249,237,221],value),.42+.19*pore+.14*(rays-.5),1,
    .18*rays-.14*rings-.27*pore+.13*fibres+.059*t,1-.17*pore]
}
function linen(u,v,t) {
  const a=noise(u,v,34,39),b=noise(u,v,9,12)
  const warp=80*u+.32*a+.06*noise(u,v,41,91)
  const weft=74*v+.31*b+.08*noise(u,v,62,52)
  const twist=sin(PI*(floor(warp)+floor(weft)+.5))
  const x=sin(PI*fract(warp)),y=sin(PI*fract(weft))
  const pass=twist>0?x*(.8+.2*y):y*(.81+.19*x)
  const pill=noise(u,v,220,217)
  const shade=.78+.14*pass+.077*(t-.5)+.15*(a-.5)+.12*(b-.5)+.16*(pill-.5)
  return [grey(251*shade),.9+.07*(a-.5),0,.48*pass+.31*pill+.22*t,.88+.12*pass]
}
function boucle(u,v,t) {
  const nap=noise(u,v,151,166), fleck=noise(u+.13,v,236,199)
  const pile=noise(u,v,77,92)
  const loop=1-abs(2*pile-1)
  const lift=.12*t+.44*nap+.29*fleck+.27*loop
  const wool=.731+.238*lift+.103*(pile-.5)+.056*(noise(u,v,19,19)-.5)
  return [tint([255,251,240],wool),.94,0,lift,.79+.21*loop]
}
// Travertine cut along the bedding plane. Clay inclusions and surface
// cavities change the normal and roughness as well as the base colour.
function stone(u,v,t) {
  const h=noise(u,v,4), q=v+.029*h+.007*noise(u,v,14,16)
  const bands=noise(u,q,7,66), vein=noise(u,q,29,172)
  const hole=clamp((noise(u,q,201,227)+.34*vein+.29*bands-1.18)*4)
  const sand=noise(u,q,64,138)
  const stripe=noise(u,q,5,17)
  const value=.89+.13*(h-.5)+.14*(bands-.5)+.13*(vein-.5)+.14*(sand-.5)+.13*(stripe-.5)+.1*(t-.5)-.36*hole
  return [tint([247,229,202],value),.49+.14*(sand-.5)+.31*hole,1,
    .23*vein+.16*t-.42*hole+.08*bands,1-.32*hole]
}
function lime(u,v,t) {
  const cloud=noise(u,v,7), stroke=noise(u,v+.054*noise(u,v,5),46,24)
  const grain=noise(u,v,150)
  const v0=.914+.094*(cloud-.5)+.075*(stroke-.5)+.07*(grain-.5)+.083*(t-.5)
  return [grey(252*v0),.85+.09*(stroke-.5),0,.23*stroke+.41*grain+.22*t]
}
function hide(u,v,t) {
  const a=noise(u,v,27), b=noise(u,v,75,67)
  const u0=u+.007*a,v0=v+.004*b
  const p=noise(u0,v0,110,92), crease=abs(p-.5)
  const valley=(1-min(1,crease*6))**3
  const shade=.91+.16*(a-.5)+.12*(b-.5)+.18*(t-.5)-.16*valley
  return [tint([255,240,224],shade),.44+.14*valley+.16*(b-.5),0,
    .24*b+.21*t-.29*valley,.94+.06*clamp(crease*6)]
}
function latten(u,v,t) {
  const a=noise(u,v,7,193), b=noise(u,v,4,4), c=noise(u,v,42,131)
  return [grey(228+23*(a-.5)+15*(t-.5)+18*(b-.5)),.34+.19*(a-.5)+.11*(c-.5),1,.21*a+.21*c+.17*t]
}

// Original intarsia composition, painted on the textile itself. The rug
// has borders, two offset arcs and intermittent, split-warp lines.
function rug(u,v,t) {
  const w=noise(u,v,90),k=noise(u,v,234,141)
  const x=u+.003*(w-.5),y=v+.003*(k-.5)
  const d=min(x,1-x,min(y,1-y)*.72)
  const a=hypot(x-.34,(y-.18)*.72)
  const b=hypot(x-.716,(y-.468)*.72)
  let ink=[220,205,178]
  if(x<.421&&y>.36) ink=[177,153,120]
  if(a<.216&&y>.173) ink=[199,161,119]
  if(b<.165&&x>.68) ink=[109,119,105]
  if((x>.573&&y>.6)||(x<.653&&y>.81)) ink=[198,180,149]
  if((abs(a-.267)<.0037&&x<.59&&y>.189)||(abs(b-.196)<.0035&&x>.651)
    ||(y>.189&&y<.813&&abs(x-.072)<.002)) ink=[90,78,60]
  if(d<.025) ink=[231,219,199]
  if(d<.008||abs(d-.031)<.0014) ink=[115,94,77]
  const tuft=sin(tau*(u*229+w*.16))*cos(tau*(v*185+k*.21))
  return [tint(ink,.912+.17*(k-.5)+.14*(w-.5)+.32*(t-.5)+.05*tuft),.95,0,
    .34*k+.45*t+.1*tuft+(d<.026?.1:0)]
}
// Hand-authored abstract diptych in mineral colours, sampled in UV space.
function print(u,v,t) {
  const chalk=noise(u,v,37,65),grain=noise(u,v,205)
  const shift=.006*(chalk-.5)+.005*(grain-.5)
  const x=u+shift, y=v+shift
  const paper=[239,219,184]
  let color=paper
  if(y>.565+.04*sin(7*x)) color=[193,151,107]
  if(x<.435&&y>.18&&x>.115&&y<.91) color=[179,90,51]
  if(hypot(x-.545,(y-.384)*.67)<.137) color=[230,150,70]
  if(y>.67-.17*x && (x>.36||y>.84)) color=[76,98,91]
  if(y>.73+.036*sin(x*8.5)&&x>.245) color=[31,53,51]
  if(x>.668&&x<.886&&y>.224&&y<.798 && (x<.706||y<.284)) color=[42,45,38]
  if(hypot(x-.297,(y-.686)*.67)<.119&&y>.534) color=[238,218,173]
  if(abs(y-.771+.282*x)<.0046&&x<.691&&x>.17) color=[247,222,155]
  if(x<.032||x>.968||y<.048||y>.952) color=paper
  return [tint(color,.94+.09*(t-.5)+.14*(chalk-.5)+.08*(grain-.5)),.9,0,.19*chalk+.25*t+.14*grain]
}

function kilim(u,v,t) {
  const n=noise(u,v,80,121),w=noise(u,v,28,14)
  const x=u+.002*(n-.5),y=v+.003*(w-.5)
  const edge=min(x,1-x,min(y,1-y)*.72)
  const warp=.72+.19*t+.08*w+.105*n+.076*sin(tau*(215*u+.15*w))*cos(195*v*tau)
  let color=[88,67,58]
  if(edge>.009) color=[195,147,93]
  if(edge>.012) color=[75,53,43]
  if(edge>.021) color=[123,65,48]
  if(edge>.025&&edge<.058) {
    const d=abs(fract(38*x)-.5)+abs(fract(28*y)-.5)
    color=d<.384?[48,70,66]:d<.515?[232,183,121]:[134,65,41]
  }
  if(edge>.058) color=[219,167,104]
  if(edge>.061) color=[72,67,56]
  if(edge>.07) {
    const j=abs(fract((x-.5)*7+.5)-.5), k=abs(fract((y-.5)*5+.5)-.5)
    if(j+k<.68) color=[143,75,52]
    if(j+k<.61) color=[199,151,99]
    if(j+k<.57) color=[143,75,52]
    if(max(j,k)<.294&&j+k<.407) color=[45,70,68]
    if(j+k<.215) color=[191,120,63]
    if(j+k<.147) color=[87,52,41]
  }
  return [tint(color,warp),.92,0,.45*t+.37*w+.21*n]
}

// Concentric lines follow the displaced silhouette of a moon above a bay.
function nocturne(u,v,t) {
  const f=noise(u,v,155,109)
  const x=u+.002*(f-.5),y=v+.002*(t-.5)
  const dx=x-.575,dy=.663*(y-.476)
  const d=hypot(dx,dy)
  let ink=[30,51,56]
  if(d<.266&&d>.222&&fract(230*d)>.6) ink=[230,187,112]
  else if(d<.213&&d>.171) ink=[69,111,112]
  else if(d<.165) ink=[237,197,123]
  for(let i=0;i<4;i++) {
    const ridge=.515+.088*i+.105*sin(5*x+i*1.58)+.03*sin(15*x+i+.5)
    if(y<ridge) continue
    ink=[[79,123,120],[42,76,75],[31,46,53],[24,32,37]][i]
    if(y-ridge<.006||fract(71*(y-ridge))<.19) ink=[196,141,77]
  }
  const margin=min(x,1-x,min(y,1-y)*.663)
  if(margin<.026||(margin>.033&&margin<.036)) ink=[222,185,126]
  return [tint(ink,.937+.16*(t-.5)+.13*(f-.5)),.84,0,.26*t+.17*f]
}

const maps={
  oak:[512,.36,oak], stone:[512,.59,stone], lime:[256,.39,lime],
  linen:[256,.63,linen], boucle:[512,.38,boucle], hide:[256,.62,hide],
  latten:[256,.28,latten], rug:[768,.73,rug], print:[512,.29,print],
  kilim:[768,.56,kilim], nocturne:[512,.21,nocturne],
}

export function bakeMaps(write,keys=Object.keys(maps)) {
  for(const key of keys) {
    const [size,strength,sample]=maps[key]
    const data=surfaceMaps(size,strength,sample)
    for(const suffix of ['albedo','orm','normal'])
      write('maps/'+key+'-'+suffix+'.png',png(size,data[suffix]))
  }
}

// sRGB multiplier, metallic, roughness, optional map group, repeat in metres.
// Different wood finishes share their map group, also across GLB files.
const palette={
  plaster:['fff6e8',0,1,'lime',1.62],
  chalk:['f8f7f1',0,.98,'lime',.7],
  umber:['9f8063',0,.96,'lime',1.13],
  clay:['bf603b',0,.92,'lime',.49],
  oxblood:['814534',0,.84,'lime',.83],
  soot:['3d3736',0,.89,'lime',.76],
  sage:['375c63',0,1,'lime',1.2],
  aspen:['ecd9bd',0,.95,'oak',1.62],
  oak:['ffa96b',0,.96,'oak',1.7],
  honey:['cbad7b',0,.88,'oak',1.43],
  walnut:['6a4f3d',0,.93,'oak',1.47],
  rosewood:['624031',0,.81,'oak',1.42],
  teak:['937359',0,.98,'oak',1.52],
  smoked:['433629',0,1,'oak',1.18],
  ash:['383333',0,.92,'oak',.94],
  stone:['ffffff',0,1,'stone',1.67],
  pale:['fffaf3',0,.67,'stone',.8],
  basalt:['42433f',.07,.67,'stone',1.2],
  marl:['c3a789',0,.9,'stone',1.15],
  ecru:['fff4e4',0,1,'boucle',.32],
  moss:['939869',0,1,'boucle',.37],
  flax:['fff3da',0,1,'linen',.35],
  dune:['c9a174',0,1,'linen',.3],
  peacock:['345e57',0,1,'linen',.39],
  saffron:['e89439',0,1,'linen',.43],
  paprika:['d1643d',0,1,'linen',.34],
  rust:['b35d39',0,.98,'hide',.24],
  port:['b9754d',0,.9,'hide',.28],
  teal:['29625d',0,.96,'hide',.29],
  parchment:['f9e4be',0,.91,'linen',.29],
  binding:['ffffff',0,.91,'linen',.45],
  rug:['ffffff',0,1,'rug',3],
  art:['ffffff',0,.97,'print',2],
  nocturne:['ffffff',0,.88,'nocturne',2],
  kilim:['ffffff',0,.96,'kilim',3],
  brass:['ffc776',.91,.93,'latten',.64],
  bronze:['ad6a38',.84,1,'latten',.52],
  nickel:['cad2d0',.95,.79,'latten',.43],
  gunmetal:['5d5e5a',.77,.96,'latten',.54],
  ink:['171713',.28,.39], pitch:['171313',0,.78], enamel:['243534',.18,.22],
  lacquer:['c44226',.13,.23], black:['212226',.4,.36], vinyl:['17171b',.33,.21],
  paper:['f8dfb3',0,.81], porcelain:['ffeed1',0,.24], thread:['ebdbbf',0,.89],
  leaf:['86a04c',0,.59], twig:['7b5e34',0,.84], straw:['f7bc7c',0,.77],
  smoke:['3f4f42',0,.31], celadon:['79a69a',0,.25],
  amber:['ffdfab',0,.59], silk:['ffe4b9',0,1,'linen',.25],
  light:['fff3cf',0,.33], diode:['ffc683',0,.42],
}
const emission={amber:['ffb769',1.53],silk:['ffc27f',.61],light:['ffdfab',4.7],diode:['ffa13b',3.2]}
export function makeSurface(file,key) {
  if(!Object.hasOwn(palette,key)) throw Error('Unknown finish: '+key)
  const [color,metal,rough,map,tile=1]=palette[key]
  const m=file.material(key,rgb(color),metal,rough)
  m.tile=tile
  const mat=file.doc.materials[m.material],pbr=mat.pbrMetallicRoughness
  if(map) {
    const take=suffix=>file.texture('maps/'+map+'-'+suffix+'.png')
    pbr.baseColorTexture=take('albedo')
    pbr.metallicRoughnessTexture=mat.occlusionTexture=take('orm')
    mat.normalTexture=take('normal')
  }
  if(emission[key]) {
    const [tint,emissiveStrength]=emission[key]
    mat.emissiveFactor=rgb(tint)
    mat.extensions={KHR_materials_emissive_strength:{emissiveStrength}}
    file.doc.extensionsUsed=['KHR_materials_emissive_strength']
  }
  return m
}
