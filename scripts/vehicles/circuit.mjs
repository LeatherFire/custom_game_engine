import {forest} from './pines.mjs'
// All mesh origins match the dimensions used for the optional box collider
// in the scene document. Assembled in metres around a 76 m wide stadium.
import {add,mul,rx,ry,rz,tau,identity} from '../interiors/geometry.mjs'
import {hash,noise} from '../mesh-kit.mjs'
export const radius=38,segments=20
export const arc=Math.PI/segments
const {sin,cos,PI,abs}=Math
const O=[0,0,0],sides=[-1,1]
export function surfacing(g,surface='asphalt'){
  // Put the rubber in the same mesh as the track. The contact plane and
  // the rendered top coincide. Periodic transverse edges join neighbouring tiles.
  g.box(surface,[0,-.021,0],[8,.158,20])
  const sharp=(x,w)=>Math.exp(-((x/w)**2))
  g.patch(surface,64,15,(u,v)=>[(u-.5)*8,.1,10-v*20],{
    uv:(u,v)=>[u*1.509433962264151,v*(surface==='gravel'?9:4)],
    tint:(u,v,p)=>{
      const x=p[0],drift=.137*sin(tau*v)-.084*cos(2*tau*v)
      const road=abs(abs(x)-1.85+drift)
      const track=.099*sharp(road,1.3)+.113*sharp(road-.88,.417)+.192*sharp(road-.91,.149)*(.61+.43*noise(u,v,18,12))
      const joint=v===0 || v===1?.059:0
      const seam=sharp(x+.51+.026*sin(v*29),.041)
      const rubber=sharp(road-.48,.275)*sharp(v-.69,.194)+.72*sharp(road+.26,.132)*sharp(v-.23,.133)
      const value=.983-.129*noise(u,v,5,3)-track-joint-.114*seam-.17*rubber
      return surface==='gravel'?[value,.94*value,.87*value]:value
    }
  })
  for(const s of sides)g.box(surface,[s*3.99,.075,0],[.02,.05,20])

  if(surface==='asphalt'){
    // Faint wheel paths and a sealed transverse joint between asphalt pours.
    for(const s of sides){
      g.box('road',[s*3.72,.101,0],[.145,.002,19.99])
      g.box('kerb',[s*3.72,.103,0],[.134,.002,19.99],0,{grain:2,tint:.89})
    }
    for(let j=-2;j<=2;j++)g.box('road',[0,.101,4*j],[.082,.001,1.81])
  }else if(surface==='wet'){
    for(const s of sides)for(let i=0;i<5;i++){
      g.box('blue',[s*3.61,.104,4*i-8],[.449,.007,3.972])
      g.box('white',[s*3.61,.109,4*i-8],[.09,.002,3.972])
    }
  }else{
    for(const s of sides)g.box('line',[s*3.69,.102,0],[.147,.002,19.99])
  }
}
export function bend({patch}){
  const strip=(left,right,y,from=0,to=1,red=false)=>{
    const block=right-left>.4
    const offset=hash(Math.round(left*100),Math.round(from*4))
    patch('kerb',block?4:1,block?4:6,(u,v)=>{
      const a=(from+v*(to-from)-.5)*arc,r=radius+left+u*(right-left)
      const ridge=block?.001*sin(PI*u)*sin(PI*v):0
      return [radius-cos(a)*r,.1+y+ridge,-sin(a)*r]
    },{flip:true,uv:(u,v)=>[v*(to-from)*radius*arc/1.49,offset+u*(right-left)/1.49],
      tint:(u,v)=>{
        const abrasion=block?.69+.22*sin(PI*v)-.29*Math.exp(-(((u-.52)/.163)**2)):.88
        return (red?[.89,.062,.029]:[1,1,1]).map(c=>c*abrasion)
      }})
  }
  patch('asphalt',56,8,(u,v)=>{
    const a=(v-.5)*arc,r=radius-8+16*u
    return [radius-cos(a)*r,.1,-sin(a)*r]
  },{flip:true,uv:(u,v)=>[3.0189*u,v],tint:(u,v)=>{
    const d=Math.abs((u-.5)*16)
    const line=(w,r=.37)=>Math.exp(-(((d-w)/r)**2))
    const abrasion=.066*noise(u,v,15,4)
    const path=1.66+.14*sin(v*tau)
    const rubber=.12*line(path,.91)+.23*line(path+.912,.174)+.18*line(path-.912,.222)
    return .934-rubber-.179*line(3.46)-.16*line(5.13)-.26*line(7.47,.86)-abrasion
  }})
  for(const s of sides) {
    const a=7.68*s
    strip(a-.076,a+.076,.004)
    for(let j=0;j<4;j++){
      strip(s*7.28-.291,s*7.28+.291,.004,j/4,(j+1)/4,j%2===1)
    }
  }
  strip(-.074,.074,.004,.27,.73)
}
export function ramp({box,text,group}){
  box('slab',O,[6.32,.28,9])
  for(const s of sides){
    box('line',[s*2.929,.142,0],[.37,.005,8.98])
    for(let j=0;j<7;j++)box('seal',[s*2.928,.147,j*1.25-3.79],[.372,.004,.586])
    for(let j=0;j<3;j++)group([s*.764,.144,-2.2+j*2.3],ry(-s*.48),()=>{
      box('white',O,[1.8,.006,.276])
    })
  }
}
export function bump({box}){
  box('rubber',O,[6.63,.098,.356],.042)
  for(let i=0;i<9;i++)box('line',[(i-4)*.749,.048,0],[.418,.009,.235],.003)
}
export function rail({box,rod}){
  for(let i=0;i<5;i++)box('steel',[0,-.075,4*i-8],[.104,.853,.153],.009)
  for(const s of sides){
    for(const y of [-.057,.103])box('fence',[s*.086,y,0],[.064,.193,19.995],.022)
    for(const z of [-8,8])box('amber',[s*.131,.123,z],[.028,.088,.154],.008)
  }
}
// Outer edge of each arc. Tangent panels meet at the same radius as the
// ends of the straight rails. The collision proxy uses the same chord.
export const chord = 96*Math.sin(arc/2)
export function barrier({box,rod}){
  box('aggregate',O,[.47,1.24,chord-.008],.037,{tint:(u,v,p)=>.47+.41*(p[1]+.62)/1.24})
  for(let k=0;k<6;k++){
    const z=chord*((k+.5)/6-.5)
    const paint=k%2?[.78,.046,.016]:[1,1,1]
    box('painted',[.242,.135,z],[.052,.86,chord/6-.019],.014,{
      grain:2,tint:(u,v,p)=>paint.map(c=>c*(.66+.34*(p[1]+.295)/.86))})
    for(const s of sides)for(const t of sides){
      const y=.135+s*.364,b=z+t*.538
      rod('steel',[.267,y,b],[.275,y,b],.018,{segments:6,end:.014})
    }
    box('seal',[.241,-.458,z-.44],[.008,.067,.17],.003)
  }
  box('fence',[0,.635,0],[.39,.061,chord-.05],.016)
  for(const z of [-2.51,2.51])box('steel',[.048,.67,z],[.26,.02,.155],.004)
}
export function cone({box,lathe}){
  box('rubber',[0,.029,0],[.392,.058,.392],.017)
  lathe('cone',O,[[.168,.043],[.153,.09],[.037,.602],[.031,.61],[.018,.61],[.018,.587]],{segments:16})
  lathe('white',O,[[.117,.26],[.083,.411]],{segments:16})
}
export function gantry({box,text,group,rod,drum}){
  for(const s of sides){
    box('slab',[s*9,.419,0],[1.16,.898,2.181],.066)
    box('red',[s*9,.781,0],[1.172,.122,2.196],.026)
    for(const z of [-.523,.523]){
      rod('silver',[s*9,.79,z],[s*9,6.85,z],.114)
      if(s>0)rod('silver',[s*9,6.84,z],[-s*9,6.84,z],.092)
    }
    for(let j=0;j<6;j++){
      const a=j%2?.514:-.514
      rod('steel',[s*9,.85+j,a],[s*9,1.85+j,-a],.041,{segments:8})
    }
    for(let i=s===1?1:0;i<11;i++)box('steel',[s*i*.884,6.83,0],[.053,.079,1.05])
  }
  box('dark',[0,5.875,0],[18.54,1.717,1.161],.074)
  for(const s of sides)group([0,5.86,s*.594],ry(s>0?0:PI),()=>{
    // A powder-coated face with inset panels, vinyl markings and a
    // contrasting cut stripe. Leave the lower lip clear of the clock bank.
    box('fascia',[0,0,0],[18.476,1.61,.061],.015)
    box('panel',[-5.983,0,.027],[6.394,1.602,.024])
    for(let j=0;j<3;j++)group([-8.451+j*.32,0,.052],rz(-.43),()=>{
      box(j===2?'white':'signal',O,[.197,.743,.015])
    })
    text('white',[-5.409,0,.053],'LUMA',.85,identity,1.469,.226)
    group([-2.806,0,.05],rz(-.224),()=>box('signal',O,[.102,1.635,.02]))
    text('shell',[1.912,0,.049],'TEST CIRCUIT',.594,identity,1.312,.13)
    box('signal',[7.92,0,.039],[2.626,1.601,.031],.013)
    text('white',[7.89,0,.064],'01',.963,identity,1.09,.228)
    box('signal',[0,-.817,.027],[18.446,.052,.041])
    for(let j=0;j<=6;j++){
      box('trim',[-8.91+j*2.974,.792,.05],[.18,.054,.027])
      box('trim',[-8.91+j*2.974,-.765,.05],[.18,.054,.027])
    }
    for(let i=0;i<5;i++){
      group([.497*(i-2),-1.099,-.291],rx(PI/2),()=>{
        drum('seal',O,.237,.634,.027,{segments:15})
        drum('steel',[0,.309,0],.173,.034,.007,{segments:20})
        drum('shadow',[0,.328,0],.147,.019,0,{segments:18})
        for(let row=-2;row<=2;row++)for(let col=-2;col<=2;col++){
          if(row*row+col*col>5)continue
          drum('brake',[row*.05,.34,col*.05],.018,.009,0,{segments:6})
        }
      })
    }
  })
}
export function grid({box,text}){
  for(let j=0;j<3;j++)for(let i=0;i<32;i++)box((i+j)%2?'white':'seal',[(i-15.5)*.49,0,j*.49],[.49,.013,.49])
  for(const s of sides){
    for(const z of [-8.98+s*.773,-16.9+s*.773]){
      box('white',[s*2.33,-.001,z],[3.83,.014,.175])
      for(const x of sides)box('white',[s*2.33+x*1.836,-.001,z+.739],[.161,.014,1.48])
    }
  }
}
export function distance(g,k,key='white'){
  g.box('dark',[0,1.018,0],[2.25,1.2,.14],.047)
  for(const s of sides){
    g.box('steel',[s*.857,.241,0],[.093,.972,.106])
    g.group([0,1.018,s*.079],ry(s===1?0:PI),()=>{
      g.box(key,[0,0,0],[2.165,1.109,.03])
      g.text('seal',[0,0,.019],k,.661,identity,k.length>3?.91:1.13,.052)
    })
  }
}
export function marker({box,text,rod}){
  box('steel',[0,.882,0],[1.289,1.149,.092],.032)
  box('seal',[0,.882,0],[1.269,1.129,.104],.037)
  box('painted',[0,.882,0],[1.215,1.075,.114],.036,{tint:[1,.559,.051]})
  box('steel',[0,.177,0],[.107,.514,.101])
  box('dark',[0,.037,0],[.182,.083,.226],.015)
  for(const d of sides){
    text('seal',[0,.889,d*.062],'>',.833,ry(d===1?0:PI),1.41,0)
    for(const s of sides)for(const t of sides){
      const x=.54*s,y=.882+.467*t
      rod('rim',[x,y,d*.055],[x,y,d*.067],.017,{segments:7,end:.012})
    }
  }
}

export function workshop({box,text,group,rod}){
  box('slab',O,[10.98,6.396,39.98],.033)
  box('dark',[0,1.995,0],[11.17,2.43,40.35],.035)
  box('trim',[0,3.319,0],[12.285,.334,41],.078)
  box('steel',[.7,.883,0],[12.85,.298,40.844],.03)
  box('red',[7.135,.878,0],[.044,.149,40.832])
  box('red',[6.151,3.319,0],[.073,.154,40.991])
  box('blue',[5.498,-2.729,0],[.126,.77,40])
  for(let i=0;i<8;i++){
    const z=i*5-17.5
    group([5.501,0,z],ry(PI/2),()=>{
      box('seal',[0,-1.4,0],[4.43,3.64,.109])
      box('steel',[0,-1.451,.08],[4.131,3.482,.09])
      for(let j=0;j<15;j++)box('trim',[0,-3.047+j*.224,.137],[4.126,.022,.041])
      for(let k=0;k<4;k++){
        box('seal',[k*.965-1.446,-1.24,.156],[.79,.404,.041],.012)
        box('glass',[k*.965-1.446,-1.24,.185],[.713,.33,.027],.009)
      }
      box('line',[1.627,.453,.164],[.981,.57,.076])
      text('dark',[1.627,.457,.205],'0'+(i+1),.377)
      box('lamp',[0,.491,.134],[1.624,.073,.038])
      for(let j=0;j<3;j++){
        box('glass',[(j-1)*1.641,2.043,.11],[1.596,1.867,.083])
        box('silver',[(j-1)*1.641+.811,2.043,.153],[.039,1.97,.076])
      }
    })
  }
  box('slab',[0,3.611,-6.75],[4.627,.731,6.4],.061)
  rod('silver',[.3,3.379,-4.83],[.3,8.601,-4.83],.058)
  for(let i=0;i<5;i++)rod('silver',[.3,7+i*.31,-5.566],[.3,7+i*.31,-4.23],.021)
  for(const s of sides)text('white',[0,1.979,s*20.225],'LUMA  /  PIT',.867,ry(s===1?0:PI),1.083)
}

export function field(g){
  // Maintain the single flat collision datum. Vary the cut turf and
  // desaturated run-off grass continuously across the site.
  g.box('soil',[0,-.031,0],[560,.22,720])
  g.patch('soil',144,164,(u,v)=>[560*(u-.5),.11,720*(.5-v)],{
    uv:(u,v)=>[u*96,v*123],
    tint:(u,v,p)=>{
      const a=noise(u,v,24,29),b=noise(u,v,104,109),row=cos(p[2]*.681)*.04
      const scale=.73+.22*a+.09*b+row
      return [scale*(.78+.21*b),scale,scale*(.75+.25*a)]
    }
  })
  // Uneven scrub beyond the rails, collectively batched with the field.
  for(let i=0;i<2250;i++){
    const t=hash(i,42), sign=i%2?1:-1
    const x=sign*(50.984+hash(i,3)*13),z=t*225-116
    const bush=hash(i,61)>.87
    if(sign<0 && z> -113 || sign>0 && abs(z+20)<14)continue
    const h=(bush?.45:.198)*(.37+.85*hash(i,9))
    const tint=.67+.33*hash(i,8)
    for(let j=0;j<5;j++){
      const a=j*2.39996+i,dx=cos(a),dz=sin(a),b=.17+.7*hash(i,j*2)
      const r=hash(i,j)*.32
      const w=h*.077*(bush?2:1)
      g.patch(bush?'turf':'pale',1,1,(u,v)=>{
        const offset=r+h*b*v
        return [x+dx*offset-dz*u*w,.099+h*v*b,z+dz*offset+dx*u*w]
      },{pole1:true,normal:()=>[0,1,0],tint:(_,v)=>tint*(.48+.52*v)})
    }
  }
  // A broad drainage apron on both sides of each straight.
  for(const x of [-38,38])for(const side of sides)
    g.box('ballast',[x+side*10,.117,0],[4.14,.018,241])
  for(const z of [-120,120])for(const side of sides){
    g.patch('ballast',1,68,(u,v)=>{
      const a=PI*v,r=radius+side*10-2.08+4.16*u
      return [-cos(a)*r,.126,z+Math.sign(z)*sin(a)*r]
    },{flip:z<0,uv:(u,v)=>[u*2,v*PI*(radius+side*10)/2.1]})
  }
}
export function hills(g){
  // Radial ridges. Continuous surface normals, authored strata and darker
  // creases below the tree line. No backdrop image or camera billboards.
  const elevation=(u,v)=>{
    const ridged=1-abs(noise(u,v,19,4)*2-1)
    return 1.8+Math.pow(v,1.12)*(54+noise(u,v,8,4)*142+34*ridged+29*noise(u,v,97,19)+13*noise(u,v,279,52))
  }
  g.patch('road',432,42,(u,v)=>{
    const r=1+v*2.64
    return [121*r*cos(tau*u),elevation(u,v)-3,212*r*sin(tau*u)]
  },{flip:false,tint:(u,v,p)=>{
    const z=hash(Math.round(432*u),Math.round(42*v))
    const e=p[1]
    const snow=Math.min(1,Math.max(0,(e+z*11-121)*.16))
    const a=.53+.34*noise(u,v,193,24)+.1*z
    const base=e>69+z*10?[.72,.74,.76]:e>31?[.245,.33,.237]:[.134,.196,.114]
    return base.map(c=>c*a*(1-snow)+snow)
  }})
  forest(g)
}

export function meshFence({box,rod,patch}){
  box('concrete',[0,.307,0],[.354,.684,19.994],.024)
  for(let i=0;i<5;i++){
    const z=i*4-8
    box('steel',[0,1.672,z],[.067,2.13,.081],.007)
    rod('steel',[0,2.722,z],[-.35,3.231,z],.042,{segments:6})
  }
  patch('chain',1,1,(u,v)=>[-.023,.631+v*2.109,20*u-10],{uv:(u,v)=>[20*u,2*v]})
  for(const y of [.729,1.777,2.731])box('steel',[0,y,0],[.043,.039,20])
  for(let j=0;j<4;j++)box('steel',[-.35+j*.085,3.231-j*.12,0],[.013,.013,20])
  for(let j=0;j<4;j++)box(j%2?'white':'red',[-.18,.382,j*5-7.5],[.011,.43,4.98])
}

export function mast({box,rod,group,drum}){
  drum('concrete',[0,.522,0],.293,1.13,.041,{segments:10})
  rod('silver',[0,.424,0],[0,10.35,0],.139,{end:.071,segments:10})
  for(const s of sides){
    rod('steel',[0,9.002,0],[0,10.331,s*1.54],.032,{segments:8})
    for(let i=0;i<3;i++)group([-.12,10.354,s*(.269+i*.519)],rz(.802),()=>{
      box('steel',[0,0,0],[.221,.464,.493],.027)
      box('lamp',[-.115,0,0],[.012,.37,.417])
    })
  }
  box('steel',[0,10.351,0],[.099,.082,3.173])
}

export function flag({box,patch,rod}){
  rod('rim',[0,-.1,0],[0,4.953,0],.026,{end:.018,segments:10})
  const at=(u,v)=>[.149*sin(6*u+v*4)*u,4.928-v*3.437-.09*u,.958*u]
  for(const [key,b,e] of [['red',0,.062],['white',.062,.111],['blue',.111,.835],['white',.835,.904],['red',.904,1]]){
    for(const flip of [false,true])
      patch(key,6,6,(u,v)=>at(u,b+(e-b)*v),{flip})
  }
  for(let j=0;j<3;j++){
    const atStroke=(u,v)=>at(.15+.7*u,.287+v*.069+j*.132-.069*u)
    for(const flip of [false,true])patch('white',6,2,(u,v)=>add(atStroke(u,v),[flip?.014:-.014,0,0]),{flip})
  }
  box('dark',[0,.109,0],[.387,.247,.411],.034)
}
