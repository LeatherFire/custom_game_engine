import {hash} from '../mesh-kit.mjs'
import {Y, Z, add, mul, unit, cross, lerp, ry, identity, tau} from './geometry.mjs'

const {sin,cos,PI,floor}=Math
const origin=[0,0,0]

export function rug({box},key='rug') {
  box(key,[0,.011,0],[4.03,.022,2.77],.009,{fit:true,steps:2})
  for(const s of [-1,1]) for(let i=0;i<288;i++) {
    const h=hash(i,s),len=.047+.036*h
    box('dune',[s*(2.01+len/2),.004,(i-143.5)*.00951],[len,.007,.0067],0,{tint:.67+.33*h})
  }
}

// A travertine drum on a reeded, recessed chestnut foot.
export function coffee({drum,rod}) {
  drum('walnut',[0,.041,0],.352,.082,.009,{segments:72})
  drum('teak',[0,.175,0],.391,.26,.012,{segments:80})
  for(let i=0;i<75;i++) {
    const t=tau*i/75, x=.39*sin(t),z=.39*cos(t)
    rod('teak',[x,.051,z],[x,.303,z],.014,{segments:9,tint:.6+.4*hash(i,109)})
  }
  drum('brass',[0,.296,0],.396,.009,.002,{segments:80})
  drum('stone',[0,.34,0],.622,.08,.014,{segments:96})
}
export function pedestal({lathe,drum}) {
  lathe('basalt',origin,[[0,0],[.19,0],[.211,.013],[.203,.03],[.125,.35],[.127,.392],
    [.207,.542],[.21,.55],[0,.55]],{segments:56})
  drum('brass',[0,.556,0],.185,.017,.003,{segments:56})
  drum('walnut',[0,.589,0],.311,.048,.011,{segments:64})
}

function flower(g,at,v,r,seed) {
  const n=unit(v)
  const x=unit(cross(n,Math.abs(n[2])<.9?Z:Y)),z=cross(n,x)
  const h=hash(seed,23)
  const b=add(at,v)
  // Five tiny overlapping bracts around the centre.
  for(let j=0;j<5;j++){
    const a=tau*j/5+h
    const d=add(mul(x,sin(a)),mul(z,cos(a)))
    g.ball('straw',add(b,mul(d,r*.5)),[r,r*1.23,r],{segments:6,rings:4,tint:.7+.3*h})
  }
}
function stem(g,p,v,thick,seed) {
  const curve=t=>add(add(p,mul(v,t)),mul(Y,.072*sin(t*PI)))
  const path=Array.from({length:9},(_,j)=>curve(j/8))
  g.tube('twig',path,u=>thick*(1-.76*u),{sides:6})
  for(let i=0;i<7;i++) {
    const t=.26+i*.099,h=hash(seed,i+25),d=i*.68*tau+seed
    const a=curve(t),v=[.078*cos(d),.034+.047*h,.075*sin(d)]
    const e=add(a,v)
    g.rod('twig',a,e,.0014,{end:.0007,segments:5})
    if(i%3===1) flower(g,a,v,.013+h*.009,seed+i)
    else leaf(g,e,[.036*cos(d),.035+.031*h,.052*sin(d)],.018+h*.008,seed+i,'leaf')
  }
}
export function vase(g) {
  const {lathe}=g
  lathe('celadon',origin,[[0,0],[.067,0],[.08,.008],[.101,.035],[.107,.083],[.093,.137],
    [.056,.181],[.039,.209],[.037,.26],[.041,.266],[.041,.271],[.032,.272],[.029,.264],
    [.029,.21],[.012,.139],[0,.139]],{smooth:true,segments:52})
  for(let i=0;i<7;i++) {
    const t=tau*i/7,L=.155+.066*hash(127,i)
    stem(g,[.009*cos(t),.234,.014*sin(t)],[L*cos(t),.266+.153*hash(i,81),L*sin(t)],.0026,i+5)
  }
}
export function pottery({lathe,group,drum}) {
  lathe('clay',origin,[[0,0],[.117,0],[.12,.025],[.185,.074],[.211,.164],[.202,.239],
    [.173,.3],[.118,.36],[.115,.394],[.125,.406],[.124,.418],[.11,.418],[.095,.4],
    [.092,.367],[.14,.272],[.166,.143],[.067,.036],[0,.031]],{smooth:true,segments:56})
  for(let i=0;i<4;i++) drum('umber',[0,.379+i*.005,0],.119,.0026,0,{segments:54})
  group([.261,0,.169],identity,()=>{
    lathe('ink',origin,[[0,0],[.066,0],[.109,.021],[.113,.088],[.079,.161],[.078,.256],
      [.062,.256],[.053,.211],[.064,.083],[0,.025]],{smooth:true})
  })
}
export function books(g) {
  let bottom=0
  for(const [i,[w,t,d,color,angle]] of [[.308,.049,.219,'peacock',-.15],[.276,.033,.193,'parchment',.024],
    [.221,.029,.158,'paprika',-.05]].entries()){
    const y=bottom+t/2
    g.group([.011*i,y,.003*i],ry(angle),()=>{
      g.box('paper',[0,0,0],[w-.007,t-.007,d-.008],.002)
      for(const sign of [-1,1]) g.box(color,[0,sign*(t/2-.0017),0],[w,.0034,d],.0014)
      g.box(color,[0,0,d/2-.004],[w,t,.009],.0042)
      for(const x of [-w*.409,w*.409]) g.box('brass',[x,0,d/2+.0008],[.0019,t-.002,.001])
      for(let l=0;l<13;l++) {
        const q=.0017+.0019*hash(l,i)
        g.box('brass',[(l-6)*.0051,0,d/2+.001],[q,.005+.004*hash(i,l+2),.0007])
      }
    })
    bottom+=t
  }
}
export function tea(g) {
  const {lathe,tube,drum}=g
  lathe('porcelain',origin,[[0,0],[.061,0],[.083,.01],[.088,.017],[.087,.02],[.062,.011],[0,.009]],{smooth:true})
  lathe('enamel',[0,.009,0],[[0,0],[.025,0],[.037,.009],[.044,.046],[.045,.076],[.041,.076],
    [.04,.068],[.036,.013],[.017,.009],[0,.009]],{smooth:true})
  drum('smoked',[0,.067,0],.04,.004)
  const arc=Array.from({length:19},(_,i)=>[.039+.028*sin(i*PI/18),.051+.022*cos(i*PI/18),0])
  tube('enamel',arc,.0054,{sides:10})
}

// Double-sided curved leaves. Colour gradients follow the rib. The leaf
// uses no alpha mask, imported tree, or filename-triggered wind behaviour.
function leaf(g,p,v,w,seed,key) {
  w*=.73
  const h=hash(seed,211),q=hash(seed,990)
  const n=unit(v)
  const z=unit(cross(n,Math.abs(n[1])<.96 ? Y : Z)),y=cross(z,n)
  const side=add(mul(z,cos(h*2.95)),mul(y,sin(h*2.95)))
  const up=cross(side,n)
  const width=u=>w*(.05+.95*sin(PI*u)**.81)
  const surface=(u,t)=>{
    const f=2*t-1
    return add(add(p,mul(v,u)),add(mul(side,f*width(u)),
      mul(up,w*(.65*sin(PI*u)+.26*f*f-.4*u*u))))
  }
  for(const flip of [false,true])g.patch(key,5,2,surface,{flip,
    tint:(u,t)=>[.45+.46*q,.45+.36*h+.15*u,.38+.42*h].map(c=>c*(flip?.72:1)*(.7+.3*u))})
}
export function olive(g) {
  const {lathe,tube,drum,rod}=g
  lathe('chalk',origin,[[0,0],[.21,0],[.235,.018],[.257,.08],[.296,.426],[.295,.469],
    [.289,.483],[.263,.481],[.261,.454],[.242,.11],[0,.081]],{segments:56,smooth:true})
  drum('smoked',[0,.435,0],.263,.026)
  for(let i=0;i<20;i++) {
    const r=.224*hash(i,39),a=i*2.3999
    g.ball('marl',[r*cos(a),.448,r*sin(a)],[.043,.034,.026],{segments:7,rings:4,tint:.44+.49*hash(i,37)})
  }
  const trunk=[[.047,.435,0],[.026,.59,.011],[-.034,.72,.014],[-.052,.81,-.006],
    [-.044,.92,-.057],[.024,1.14,-.073],[.033,1.25,-.097],[.016,1.43,-.073],[-.03,1.673,-.059]]
  tube('walnut',trunk,t=>.048-.03*t,{sides:13})
  for(let i=0;i<11;i++){
    const p=trunk[3+floor(i/2)]
    const a=2.4*i,r=.36+.23*hash(7,i)
    const end=add(p,[r*cos(a),.33+.31*hash(i,21),r*sin(a)])
    const middle=add(lerp(p,end,.51),[.055*sin(a),-.062,.071*cos(a)])
    tube('walnut',[p,middle,end],u=>.019-.014*u,{sides:8})
    for(let j=0;j<6;j++) {
      const seed=100*i+j,b=a+.77*(j-2.5)
      const start=lerp(middle,end,j/6)
      const tip=add(start,[.214*cos(b),.162+.207*hash(seed,8),.209*sin(b)])
      rod('twig',start,tip,.0051,{end:.0018,segments:6})
      for(let k=0;k<9;k++) {
        const u=.25+.75*k/8,t=b+k*2.4
        const l=.096+.076*hash(seed,k)
        leaf(g,lerp(start,tip,u),[l*cos(t),.183*hash(seed,k+9)-.072,l*sin(t)],.022+.033*hash(k,seed),seed*9+k,'leaf')
      }
    }
  }
}

// Turned stone collar and a continuous brass ribbon.
export function knot({drum,tube}) {
  drum('basalt',[0,.028,0],.153,.056,.006)
  drum('brass',[0,.057,0],.141,.008,.003)
  const path=Array.from({length:193},(_,i)=>{
    const a=tau*i/192
    return [.074*(sin(a)+2*sin(2*a)),.324+.074*(cos(a)-2*cos(2*a)),.078*sin(3*a)]
  })
  const dy=.061+.031-Math.min(...path.map(p=>p[1]))
  tube('brass',path.map(p=>add(p,[0,dy,0])),.031,{sides:14})
}

// A folded throw. The overhang is part of the mesh, so it follows the
// sofa when moved and remains present in shadows and reflections.
export function throwBlanket({patch,tube}) {
  const section=[[.107,.502],[.161,.523],[.211,.511],[.269,.509],[.398,.51],
    [.469,.514],[.532,.511],[.566,.486],[.57,.409],[.579,.332],[.581,.248],[.59,.174]]
  function shape(u,v) {
    const k=(section.length-1)*v,j=Math.min(section.length-2,Math.floor(k)),q=k-j
    const [a,b]=section[j],[c,d]=section[j+1]
    const x=u-.5
    const wave=.009*sin(tau*(4.4*u+.237*v))+.007*sin(tau*(6.3*u-.415*v))+
      .019*sin(tau*(2.03*u+.163*v))+.003*sin(tau*(13*u+v))
    const up=1/(1+Math.exp(16*(v-.61)))
    const rise=.022+wave*.7
    const y=b+(d-b)*q+up*rise+.016*x*x-.031*x*v*(1-up)
    const z=a+(c-a)*q+(1-up)*rise+.026*x*up
    return [.341+x*(.635+.077*v)+.059*v+.023*sin(7*v+u),y,z]
  }
  for(const flip of [true,false]) patch('peacock',68,44,shape,{flip,
    uv:(u,v)=>[1.577*u,2.736*v],tint:(u,v)=>.88+.09*cos(4*tau*u+.3*v)})
  const row=v=>Array.from({length:69},(_,j)=>shape(j/68,v))
  for(const v of [.902,.91,.931,.946,.954]) tube('thread',row(v),.0024,{sides:5})
  for(let i=0;i<75;i++){
    const p=shape(i/74,1)
    tube('flax',[p,add(p,[.005,-.036,.008]),add(p,[.011*hash(i,24),-.059-.028*hash(i,40),.005])],.0027,{sides:5})
  }
}
