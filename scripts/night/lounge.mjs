import {O,tau,halves,times,hash,rx,ry,rz,compose,identity,face,screw,ring,cable,corners,vent,add,lerp,leaf,clamp} from './craft.mjs'
const {PI,cos,sin,pow,abs,exp,sign,hypot,min,max}=Math
const gaussian=(x,w)=>exp(-((x/w)**2))
const sq=(x,k)=>sign(x)*abs(x)**k

// Upholstery with a soft crown and welted seams. The cover shrinks at the
// corners, while the cushion still has a flat lower contact area.
function pad(g,p,size,k,seed) {
  // Six charts instead of a polar fan. Sample the same 3D displacement
  // everywhere along an edge, so the corner stays closed.
  const r=min(.076,...size.map(v=>v*.39))
  const ext=size.map(v=>v/2),core=ext.map(v=>v-r)
  function rounded(t){
    const flat=t.map((x,i)=>clamp(x,-core[i],core[i]))
    const d=t.map((x,i)=>x-flat[i]),l=hypot(...d)
    const a=t[0]/ext[0],b=t[1]/ext[1],c=t[2]/ext[2]
    const wav=.002*sin(27*a+6*c)*cos(19*b+4*a)+.0036*sin(7*c+2*b+seed)*cos(7*a)
    const puff=.011*(1-a*a)*(1-c*c)+.008*(1-a*a)*(1-b*b)
    return add(p,flat.map((v,i)=>v+(r+wav+puff)*d[i]/l))
  }
  for(let axis=0;axis<3;axis++)for(const s of halves){
    const b=(axis+1)%3,c=(axis+2)%3
    function sample(u,v){
      const t=[0,0,0]
      t[axis]=s*ext[axis]
      t[b]=sin((u-.5)*PI)*ext[b]*s
      t[c]=sin((v-.5)*PI)*ext[c]
      return rounded(t)
    }
    g.patch('wool',16,16,sample,{uv:(u,v,q)=>[q[b]*4,q[c]*4],tint:(u,v,q)=>.789+.21*clamp((q[1]-p[1])/size[1]+.51)})
  }
  for(const s of halves){
    const path=[]
    for(const [dx,dz] of [[1,1],[1,-1],[-1,-1],[-1,1]]) {
      const a=dx>0?-PI/2:PI/2
      const yaw=dz===dx?a+PI/2:a
      for(let j=0;j<=9;j++) {
        const angle=yaw+PI/2-j*PI/18
        path.push(rounded([dx*core[0]+r*cos(angle),s*(core[1]+.01),dz*core[2]+r*sin(angle)]))
      }
    }
    path.push(path[0])
    g.tube('cloth',path,.0024,{sides:5})
  }
}
export function sofa(g) {
  const {box,group,rod}=g
  for(const s of halves)for(const t of halves) {
    box('enamel',[s*1.168,.061,t*.331],[.071,.122,.067],.004)
    box('raw',[s*1.168,.01,t*.331],[.074,.008,.07])
  }
  box('wool',[0,.216,-.012],[2.636,.221,.81],.066,{steps:4})
  box('wool',[0,.474,-.373],[2.579,.701,.198],.086,{steps:4})
  for(const s of halves){
    group([s*1.241,.424,.03],rz(s*-.043),()=>pad(g,O,[.225,.522,.835],.246,2))
  }
  for(let i=0;i<3;i++) {
    const x=(i-1)*.748
    pad(g,[x,.405,.085],[.748,.181,.706],.308,i*.542)
    group([x,.672,-.222],rx(-.211+i*.021),()=>pad(g,O,[.754,.546,.218],.32,1+i))
  }
}
export function locker(g){
  const {box}=g
  box('locker',[0,.946,0],[.731,1.892,.537],.013)
  for(const s of halves) {
    const x=.18*s
    box('enamel',[x,.946,.268],[.355,1.85,.023],.006)
    box('locker',[x,.946,.283],[.343,1.836,.014],.005)
    for(const y of [.204,1.676])vent(g,[x,y,.289],.241,.134,5)
    box('dark',[.048*s,.986,.291],[.038,.178,.016],.005)
    box('gunmetal',[.047*s,.986,.306],[.018,.133,.015],.006)
    screw(g,[x*1.61,1.343,.293],.009)
  }
  g.lathe('concrete',[0,1.892,0],[[0,0],[.13,0],[.179,.224],[.186,.252],[.159,.254],[.155,.236],[0,.236]],{segments:28})
  for(let i=0;i<16;i++) {
    const a=i*2.399
    leaf(g,[0,2.132,0],a,.133+hash(1,i)*.18,.14+hash(48,i)*.213,.055,.241,i)
  }
  const ivy=t=>[.159+.047*sin(7*t)+.037*sin(23*t),2.189-1.151*t,.045+.308*clamp(t*6)]
  g.tube('ribs',times(43,(_,t)=>ivy(t)),.004,{sides:5})
  for(let i=0;i<18;i++)leaf(g,ivy(i/18),i%2===0?.169:2.79,.053,.108-i*.002,.044,.166,i+42)
}

export function plant(g) {
  const {patch,box}=g
  box('enamel',[0,.213,0],[.395,.426,.383],.017)
  box('soil',[0,.429,0],[.362,.015,.352])
  box('led',[0,.211,.193],[.056,.008,.005])
  for(let i=0;i<24;i++) {
    const a=2.39996*i,r=.021+hash(55,i)*.122
    const h=.742-.019*i
    const start=[cos(a)*r,.43,sin(a)*r]
    const p=[cos(a)*(r+.04),.435+.32*h,sin(a)*(r+.04)]
    g.rod('leaf',start,p,.004,{segments:6})
    leaf(g,p,a,h*.893,.19+.164*hash(71,i),.078+.038*hash(i,66),.097+.0096*i,i+72)
  }
}
export function wallChart(g){
  g.box('gunmetal',O,[1.306,.875,.041],.005)
  face(g,'print:atlas',[0,0,.022],1.27,.841)
  for(let i=0;i<3;i++)g.group([.779+.115*i,.186-.213*i,.003],rz(.04*(1-i)),()=>{
    g.box('pages',O,[.202,.267,.004])
    face(g,['print:assembly','print:blueprint','print:service'][i],[0,0,.0021],.2,.266)
    screw(g,[0,.112,.003],.008)
  })
}
