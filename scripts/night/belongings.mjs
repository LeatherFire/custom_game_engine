import {O,halves,times,tau,hash,rx,ry,rz,compose,identity,face,screw,corners,cable,ring,clamp,add,sub,cross,unit} from './craft.mjs'
import {rgb} from '../interiors/surfaces.mjs'
const {cos,sin,PI}=Math
export function table(g){
  g.box('gunmetal',[0,.448,0],[.881,.054,1.661],.008)
  g.box('enamel',[0,.419,0],[.859,.024,1.624],.006)
  g.box('bench',[0,.474,0],[.865,.006,1.644],.002)
  for(const x of halves)for(const z of halves) {
    g.box('gunmetal',[x*.397,.209,z*.779],[.043,.418,.052],.005)
    g.box('dark',[x*.397,.011,z*.779],[.044,.022,.053],.002)
    screw(g,[x*.394,.453,z*.831],.005)
  }
}
export function manuals(g){
  let y=0
  for(const [i,hex] of ['413e40','986d2e','463f49','283a4a','436676'].entries()){
    const angle=[.107,-.033,.113,-.131,.171][i],w=.219-i*.012,h=[.029,.034,.022,.019,.028][i]
    const d=w*1.42,tint=rgb(hex)
    g.group([i*.003,y,0],ry(angle),()=>{
      g.box('pages',[0,h/2,0],[w-.011,h-.0058,d-.008],.001,{tint:.689+.289*hash(93,i)})
      for(let n=0;n<8;n++) {
        const r=.004+(h-.008)*hash(78,n+9*i)
        const l=(.172+.761*hash(i,n))*w
        g.box('cloth',[.44*w-l/2,r,d/2-.004],[l,.00028,.00034])
        g.box('board',[(w-.011)/2,r,-.021],[.00024,.00027,d*.638])
      }
      g.box('board',[-w/2+.001,.5*h,0],[.013,h,d],.006,{steps:3,tint})
      for(const j of [0,1])g.box('board',[0,.0015+j*(h-.003),0],[w,.003,d],.001,{tint})
      for(let j=0;j<4;j++){
        if(i!==4)g.box('pages',[w*.018,h+.0005,-d*.316+j*.011],[.09-j*.01,.0009,.006])
        g.box('edge',[-w/2-.00555,h*.561,-d*.3+j*.023],[.001,.005,.009])
      }
      if(i===4){
        g.group([0,h+.0002,0],rx(-PI/2),()=>face(g,'print:manual',O,w-.006,d-.004))
        g.group([0,h+.00065,.039],rx(-PI/2),()=>{
          ring(g,'edge',O,.041,.042,.001,.0002,34)
          for(let j=0;j<5;j++)g.group(O,rz(tau*j/5),()=>g.box('pages',[0,.024,0],[.0012,.041,.0011]))
        })
      }
    })
    y+=h
  }
}
export function coffee(g) {
  const profile=[[0,0],[.024,0],[.028,0],[.029,.001],[.03,.004],[.03,.006],
    [.034,.009],[.037,.014],[.04,.021],[.043,.037],[.045,.064],[.0465,.096],
    [.0466,.11],[.046,.1116],[.0445,.1122],[.043,.1116],[.042,.11],[.041,.088],
    [.04,.057],[.038,.029],[.035,.022],[.032,.018],[.022,.016],[0,.016]]
  g.lathe('porcelain',O,profile,{segments:52,smooth:true})
  const grip=times(38,(_,v)=>[.037+.051*sin(v*PI),.06+.031*cos(v*PI)+.004*sin(v*tau),0])
  g.tube('porcelain',grip,v=>.006+.0022*cos(v*tau),{sides:12})
  for(const p of [grip[2],grip.at(-4)])g.ball('porcelain',p,[.018,.018,.016],{segments:12,rings:8})
  g.lathe('espresso',O,[[0,.085],[.042,.085],[.042,.0887],[.038,.087],[0,.087]],{segments:45})
  g.tube('foam',times(55,(_,t)=>[(.039+sin(19*t)*.0006)*sin(tau*t),.08777,.039*cos(tau*t)]),.00069,{sides:4})
  for(let i=0;i<29;i++) {
    const a=hash(14,i)*2.55,r=.0371-.006*hash(55,i)
    const w=.0008+.0027*hash(135,i)**2
    g.ball('foam',[sin(a)*r,.087,cos(a)*r],[w,.0009,w],{segments:6,rings:3})
  }
}
export function shots(g) {
  // Refillable tea tin with rolled lips, an embossed inventory grid
  // and a hinged wire lid set down on the table next to it.
  g.lathe('lacquer',O,[[.031,0],[.034,0],[.036,.003],[.036,.084],[.034,.086],
    [.034,.079],[.033,.006],[0,.006]],{segments:40})
  for(const y of [.0025,.085])g.lathe('steel',O,[
    [.035,y-.002],[.037,y-.002],[.0374,y-.001],[.0374,y+.001],[.0365,y+.002],
    [.0339,y+.002],[.033,y+.001],[.033,y-.001]],{segments:36})
  g.drum('espresso',[0,.042,0],.0338,.004,0,{segments:32})
  for(let j=0;j<8;j++) {
    const a=.27+.41*j
    const p=y=>[.03604*sin(a),y,.03604*cos(a)]
    g.rod(j===0?'edge':'pages',p(.023),p(j<2?.072:.032+.022*hash(14,j)),j===0?.0018:.00086,{segments:6})
  }
  g.group([-.083,.004,-.039],identity,()=>{
    g.drum('enamel',O,.037,.007,.002,{segments:36})
    g.drum('raw',[0,.003,0],.033,.002,0,{segments:36})
    g.drum('dark',[0,.0042,0],.031,.001,0,{segments:36})
    g.box('edge',[0,.0049,0],[.008,.0009,.051])
    for(let i=0;i<3;i++)g.box('pages',[.011,.0052,-.013+.007*i],[.006,.001,.001])
  })
}
export function bottle(g) {
  const profile=[[0,0],[.036,0],[.044,.008],[.044,.022],[.041,.025],[.041,.046]]
  for(let i=0;i<6;i++){
    const y=.048+i*.019
    profile.push([.041,y],[.044,y+.004],[.044,y+.015],[.041,y+.017])
  }
  profile.push([.041,.205],[.042,.211],[.039,.222],[.018,.244],[.016,.252],[.016,.268],[0,.268])
  g.lathe('water',O,profile,{segments:42,smooth:true})
  g.drum('steel',[0,.004,0],.044,.008,.002,{segments:32})
  g.drum('ivory',[0,.265,0],.019,.023,.002,{segments:20})
  g.patch('print:personal',48,2,(u,v)=>{
    const a=tau*u+1.312
    return [.04456*sin(a),.087+.043*v,.04456*cos(a)]
  },{uv:(u,v)=>[u,.668-.203*v]})
  for(const y of [.085,.133])g.drum('steel',[0,y,0],.0442,.0017,0,{segments:40})
  for(let j=0;j<28;j++){
    const a=j*tau/28
    g.rod('pages',[.019*cos(a),.257,.019*sin(a)],[.019*cos(a),.274,.019*sin(a)],.00077,{segments:4})
  }
}
export function handset(g) {
  // Raked grips, rubber overmould and a satin aluminium central spine.
  g.box('rubber',[0,.027,-.005],[.142,.032,.071],.014,{steps:3})
  g.box('lacquer',[0,.043,-.011],[.112,.009,.043],.004)
  for(const s of halves)g.group([s*.063,.025,.021],ry(s*.336),()=>{
    function at(u,v) {
      const a=u*tau,t=v*PI
      const w=Math.sin(t)**.65
      const r=w*(.028+.011*(1-v)+.004*cos(t*2.8))
      return [r*sin(a),.005-.013*v+w*(.022-.003*v)*cos(a),.011-.078*cos(t)]
    }
    // Parametric axis runs from the shoulder button to the heel of the palm.
    g.patch('rubber',24,18,at,{flip:true,pole0:true,pole1:true,
      normal:(u,v)=>v===0?[0,0,1]:v===1?[0,0,-1]:
        unit(cross(sub(at(u+.001,v),at(u-.001,v)),sub(at(u,v+.001),at(u,v-.001))))})
    for(const i of halves)g.tube('plastic',times(24,(_,v)=>at(i*.25,.02+.97*v)),.0012,{sides:5})
    g.drum('enamel',[0,.018,-.022],.0347,.016,.005,{segments:32})
    g.drum('ochre',[0,.027,-.022],.032,.005,.0023,{segments:32})
    g.drum('dark',[0,.017,-.052],.014,.012,.004,{segments:18})
    g.box('enamel',[0,-.002,-.065],[.034,.012,.013],.004)
    g.box('raw',[0,.011,-.063],[.022,.005,.012],.002)
    g.lathe('coal',[0,.029,-.022],[[0,0],[.017,0],[.017,.001],[.014,.004],
      [.013,.007],[.008,.009],[.007,.012],[.007,.014],[.013,.015],[.014,.019],
      [.014,.021],[.012,.022],[.009,.021],[0,.02]],{segments:24,smooth:true})
    for(let i=0;i<17;i++){
      const a=i*tau/17
      g.rod('rubber',[.014*sin(a),.047,-.022+.014*cos(a)],
        [.014*sin(a),.05,-.022+.014*cos(a)],.00073,{segments:4})
    }
    for(let i=0;i<4;i++) {
      const a=i*PI/2+.1
      const p=[sin(a)*.008,.021,.024+cos(a)*.009]
      g.drum('lacquer',p,.005,.004,.0012,{segments:10})
      g.drum(s===1&&i===1?'red':'steel',add(p,[0,.002,0]),.0032,.001,.0005,{segments:10})
    }
  })
  g.box('dark',[0,.0475,-.01],[.046,.008,.031],.003)
  g.box('screen',[0,.0518,-.01],[.04,.0008,.027])
  for(let i=0;i<9;i++){
    const h=.003+.013*hash(i,21)
    g.box(i<5?'key':'teal',[-.016+i*.004,.05232,-.021+.5*h],[.002,.00032,h])
  }
  for(const i of halves)g.box('edge',[i*.027,.048,-.016],[.003,.002,.017])
}
export function transitPass(g) {
  g.box('enamel',[0,.004,0],[.093,.008,.064],.003)
  g.group([0,.00809,0],rx(-PI/2),()=>face(g,'print:personal',O,.087,.058,{uv:[.004,.003,.62,.422]}))
  g.box('ochre',[.027,.0085,0],[.008,.001,.059])
  for(let j=0;j<3;j++)g.box('edge',[.035,.0082,.009+j*.004],[.004,.0004,.001])
  g.box('led',[-.032,.0086,.018],[.01,.001,.01])
}
