// Exhibition armour. All surfaces and fittings are dimensional, in metres.
// A radial lamella is thickened at the rolled edge. Narrow laces pass from
// that rim onto the next tier. Gold fittings share a single indexed batch.
import {tau,halves,times,hash,O,unit,add,rx,ry,rz,compose,identity,cable,ring,face,lerp} from './craft.mjs'
const {PI,abs,sin,cos,pow,hypot,sqrt}=Math
function clasp(g,p,r=.005,key='gold'){
  const [x,y,z]=p
  g.patch(key,6,1,(u,v)=>[x+r*cos(tau*u)*v,y+r*sin(tau*u)*v,z+r*.52*(1-v)],{
    normal:(u,v)=>unit([.6*v*cos(tau*u),.6*v*sin(tau*u),1-.2*v]),flip:true,pole0:true,
  })
}
function crest(g,p,r) {
  g.group(p,identity,()=>{
    g.rod('gold',[0,0,-.004],O,r,{segments:22})
    g.rod('coal',O,[0,0,.0012],r*.85,{segments:22})
    for(let i=0;i<6;i++)g.group([0,0,.0015],rz(i*tau/6),()=>{
      g.patch('gold',6,7,(u,v)=>[(u-.5)*r*.673*(.011+.97*sin(v*PI)),.073*r+v*r*.66,
        .001*r+sin(v*PI)*sin(u*PI)*.162*r],{uv:(u,v)=>[u*.183,v*.173]})
    })
    g.ball('gold',[0,0,.002],[r*.28,r*.28,r*.16],{rings:5,segments:9})
  })
}
// Lamellar skirt, shikoro, cuirass and sode share the same curved plate.
// Angles advance from the wearer's right through the front.
function plate(g,o,w,d,h,lo,hi,options={}){
  const {flare=.008,trim='enamel',stitch=0,studs=0,bow=0,n=18,color='armor',tint=1}=options
  const at=(u,v,extra=0)=>{
    const a=lo+u*(hi-lo),r=flare*(1-v)+.003*sin(PI*v)+extra
    return add(o,[(w+r)*sin(a),v*h+bow*cos(a*2.13),(d+r)*cos(a)])
  }
  g.patch(color,n,3,(u,v)=>at(u,v),{tint:(u,v)=>(.75+.25*sin(PI*v*.63+.314))*tint,
    uv:(u,v)=>[u*w*(hi-lo)*3.68,v*h*3.96]})
  g.tube(trim,times(n+1,(_,u)=>at(u,.051,.001)),.0031,{sides:5})
  g.tube('enamel',times(n+1,(_,u)=>at(u,.939)),.0019,{sides:4})
  if(hi-lo<6.28)for(const i of [0,1])g.rod(trim,at(i,0),at(i,1),.0026,{segments:5})
  for(let i=0;i<stitch;i++){
    const u=(i+.5)/stitch,a=lo+u*(hi-lo)
    if(cos(a)<-.4)continue
    g.group(at(u,.489,.002),ry(a),()=>{
      for(const s of halves){
        g.group([s*.003,0,0],rz(s*.189),()=>{
          g.box(i%4===0?'edge':'cord',O,[.004,h*.67,.004])
        })
      }
    })
  }
  for(let i=0;i<studs;i++) {
    const u=(i+.5)/studs,a=lo+(hi-lo)*u
    g.group(at(u,.326,.004),ry(a),()=>clasp(g,O,.0037))
  }
}
function helmet(g){
  const {group,box,rod,ball,patch,tube}=g
  // Deep ribbed bowl. Ribs converge into a layered top collar.
  const dome=(a,t,r=0)=>{
    const radius=.159*cos(t*1.46)+r
    return [radius*sin(a),1.707+.168*sin(t*1.46),radius*1.137*cos(a)-.006]
  }
  patch('armor',64,16,(u,v)=>dome(tau*u,v),{uv:(u,v)=>[u*2.42,v*.331]})
  for(let i=0;i<24;i++){
    const a=tau*i/24
    tube('enamel',times(12,(_,t)=>dome(a,t,.0015)),.0028,{sides:5})
    for(const h of [.09,.41,.674])group(dome(a,h,.0025),ry(a),()=>clasp(g,O,.0032,'raw'))
  }
  for(let i=0;i<3;i++)g.drum(i===1?'gold':'enamel',[0,1.874+i*.006,-.006],.034-i*.0055,.008,.0015,{segments:20})
  plate(g,[0,1.689,-.006],.163,.188,.037,-PI,PI,{trim:'gold',n:56,studs:34})
  // Neck guard and turned-up wings around the face.
  for(let j=0;j<5;j++)plate(g,[0,1.637-j*.038,-.021],.165+j*.01,.176+j*.012,
    .054,.815+j*.056,tau-.815-j*.056,{flare:.011,stitch:26,studs:j===4?27:0,trim:j===4?'gold':'enamel',bow:.012,n:42})
  function peak(u,v) {
    const a=(u-.5)*2.54
    return [(.168+.031*v)*sin(a),1.707-.028*v+.022*cos(a*2.71),(.172+.091*v)*cos(a)]
  }
  patch('armor',34,5,peak,{flip:true})
  patch('enamel',34,2,(u,v)=>add(peak(u,v),[0,-.005,0]))
  tube('gold',times(42,(_,t)=>peak(t,1)),.0047,{sides:7})
  ball('black',[0,1.583,.009],[.281,.301,.259],{segments:26,rings:14})
  ball('silk',[0,1.495,-.028],[.319,.286,.304],{segments:24,rings:11})
  plate(g,[0,1.555,-.014],.154,.172,.163,-PI,PI,{trim:'enamel',n:32,color:'silk',tint:.366})
  for(const s of halves) {
    group([s*.153,1.691,.099],compose(ry(s*.796),rz(-s*.235)),()=>{
      box('armor',O,[.083,.117,.027],.012)
      crest(g,[0,0,.016],.029)
    })
    // Double bevel on a tapering gilt antler. A ridge catches the key light.
    const horn=(u,v)=>{
      const b=v**.64
      const w=.085*pow(1.006-v,1.11)+.004
      return [s*(.014+.274*b-.051*v**4+(u-.5)*w),
        1.747+.317*v+.011*b-.031*u*(1-v),
        .186-.101*b-.053*v+.034*sin(PI*u)*pow(1-v,1.95)]
    }
    patch('brass',6,23,horn,{flip:s<0})
    patch('edge',4,22,(u,v)=>add(horn(u,v),[0,0,-.007]),{flip:s>0})
    for(const u of [0,1])tube('gold',times(24,(_,v)=>horn(u,v)),.0031,{sides:6})
    // Folded rim of the upper visor above the recessed, dark eye slit.
    const brow=(u,v)=>[s*(.011+u*.137),1.638+.033*sin(1.851*u)+.046*v+.012*u,
      .173-.106*u**2+.015*cos(v*PI*.82)-.016*v]
    patch('armor',15,4,brow,{flip:s<0})
    tube('edge',times(17,(_,t)=>brow(t,0)),.0025,{sides:5})
  }
  g.rod('armor',[0,1.743,.161],[0,1.743,.231],.029,{segments:26})
  crest(g,[0,1.743,.234],.036)
  mask(g)
  for(let i=0;i<3;i++)plate(g,[0,1.383+i*.034,.015],.147,.117,.045,-PI,PI,
    {trim:i===0?'edge':'enamel',n:26,studs:18})
}

// The hollow mask is one curved shell from the chin to the cheekbones.
// Five horizontal folds turn into a broad ridge along the nose.
function mask(g) {
  const {tube,patch,group,ball}=g
  const gaussian=(t,w)=>Math.exp(-((t/w)**2))
  const shell=(a,v)=>{
    const u=abs(a),chin=1-(1-v)**3
    const cheek=gaussian(u-.842,.37)*gaussian(v-.84,.257)
    const nose=gaussian(u,.168)*(.056*gaussian(v-.773,.228)+.026*gaussian(v-1,.311))
    const flare=.007*gaussian(u-.155,.081)*gaussian(v-.714,.086)
    const lower=gaussian(u,.48)
    const lip=.017*lower*gaussian(v-.346,.12)
    const mouth=gaussian(v-.368+.117*(u/.5)**1.7,.056)*gaussian(u,.526)
    const roll=.0034*sin(v*67-u*5)*cheek
    const w=.092+.047*chin
    return [sin(a)*w,
      1.457+.157*v+(.028*gaussian(a,.182)+.024*gaussian(u-.962,.676))*v**2+.039*u*(1-v),
      .012+(.138+.011*chin+.007*cos(v*PI*4))*cos(a)+nose+flare+.024*cheek+lip+roll-.017*mouth]
  }
  patch('armor',56,26,(u,v)=>shell((u-.5)*3.171,v),{uv:(u,v)=>[u*.997,v*.443]})
  tube('enamel',times(56,(_,t)=>shell((t-.5)*3.171,1)),.0034,{sides:7})
  tube('edge',times(32,(_,t)=>shell((t-.5)*3.171,0)),.0038,{sides:7})
  // Air slit. The embossed lower lip and slightly asymmetric fillets
  // follow the hammered form instead of a separate row of teeth.
  const lip=(t,k)=>{
    const a=t*.505, v=.387-.084*t**2+k*(.048-.035*t*t)
    return add(shell(a,v),[0,0,.0028])
  }
  patch('black',31,4,(u,v)=>lip(2*u-1,2*v-1))
  for(const s of halves) {
    tube('enamel',times(29,(_,t)=>lip(2*t-1,s)),s<0?.005:.0045,{sides:6})
    // Ornaments on the cheeks and a removable nose piece.
    const hollow=shell(.145*s,.683)
    group(hollow,compose(ry(s*.56),rx(.277)),()=>{
      ball('black',[0,0,.001],[.015,.007,.005],{segments:12,rings:5})
      tube('enamel',times(9,(_,v)=>[.008*cos(PI*v),.005*sin(PI*v)-.0005,.003]),.0023,{sides:6})
    })
    tube('gunmetal',times(19,(_,t)=>add(shell((.411-.187*t)*s,.712+.288*t),[0,0,.0013])),.0019,{sides:6})
    for(let i=0;i<4;i++) {
      const a=(.897+i*.094)*s
      group(shell(a,.585+.013*i),ry(a),()=>clasp(g,O,.0036))
    }
    const hook=shell(s*1.076,.335)
    g.rod('brass',hook,add(hook,[s*.018,-.002,.003]),.006)
    g.rod('gold',add(hook,[s*.018,-.002,.003]),add(hook,[s*.021,-.002,.003]),.01)
    cable(g,'cord',[[s*.138,1.703,.087],[s*.149,1.587,.071],
      [s*.137,1.517,.079],[s*.097,1.467,.128],[0,1.449,.15]],.0088)
    cable(g,'edge',[[s*.145,1.681,.087],[s*.156,1.571,.08],
      [s*.139,1.49,.099],[s*.065,1.444,.144],[0,1.449,.154]],.0024,5)
    for(let j=0;j<8;j++){
      // A small dark brush just below the nose.
      const at=t=>add(shell(s*(.011+.016*j+t*(.562-.024*j)),.622-.112*t-.011*j),
        [0,-.0009*j-.014*t*t,.011+.0013*j-.005*t])
      tube('rubber',times(14,(_,t)=>at(t)),v=>.0034*(1.06-v),{sides:6})
      ball('rubber',at(0),[.0074,.0074,.0074],{segments:6,rings:4})
    }
    cable(g,'cord',[[0,1.449,.156],[.018*s,1.467,.167],[.048*s,1.445,.161],
      [.029*s,1.436,.164],[.003*s,1.448,.166],[.038*s,1.403,.151]],.0058)
  }
  ball('enamel',[0,1.449,.171],[.021,.019,.019],{segments:12,rings:8})
}

// Midnight silk under the lames. The ridge at the elbow runs diagonally.
function joint(g,p,q,a,b,seed,waves=1) {
  g.patch('silk',23,17,(u,v)=>{
    const t=tau*u
    const r=a+(b-a)*v+.0037*sin(8*t+v*6+seed)
      +(.0077*sin(31*v+2.3*cos(t+seed))+.003*sin(57*v+4*sin(3*t)))*waves
    return add(lerp(p,q,v),[sin(t)*r,.005*cos(6*t+v*9),cos(t)*r])
  },{uv:(u,v)=>[u*1.064,v*.786]})
}
function greave(g,s) {
  const {box,group,rod,ball}=g
  group([s*.134,0,.002],ry(s*.187),()=>{
    const sole=(u,h,k=1)=>{
      const a=tau*u
      const round=v=>Math.sign(v)*abs(v)**.716
      const c=cos(a),t=sin(a)
      return [.078*k*round(t)*(1+.104*c)-.005*s*c,h+.006*c**4,.042+.156*k*round(c)]
    }
    for(const [key,lo,hi,k] of [['rubber',-.005,.015,1],['edge',.015,.023,1.006],['enamel',.023,.038,.989]]){
      g.patch(key,32,2,(u,v)=>sole(u,lo+(hi-lo)*v,k+.011*sin(PI*v)))
    }
    // A shaped leather boot under six rolled sabatons.
    const shoe=(u,v)=>{
      const a=tau*u
      const q=sole(u,.037,.977-.206*v-.769*v**6)
      return [q[0],q[1]+.153*v-.071*v*(1+cos(a))*(1-v**3),q[2]-.035*v]
    }
    g.patch('leather',32,12,shoe,{uv:(u,v)=>[u*1.03,v*.44]})
    for(let i=0;i<6;i++) {
      const form=(u,v)=>{
        const t=2*u-1,z=i+v,front=1.-t*t
        return [.0818*t*(.77+.22*sin(.513*z))-.004*s,
          .035+.0099*z+.003*sin(PI*v)+front*(.04+.019*sin(.456*z)),
          .201-.0218*z-.053*t*t]
      }
      g.patch('armor',14,3,form)
      g.tube(i===0?'gold':'enamel',times(16,(_,u)=>form(u,0)),.0029,{sides:5})
      for(const k of [.119,.881])clasp(g,form(k,.32),.0033)
    }
    for(const k of [0,1])g.tube('edge',times(9,(_,t)=>[.06*(k?1:-1)*(t*2-1),
      .086+.039*t+.013*sin(t*PI),.127-.046*t]),.0037,{sides:6})
    joint(g,[0,.083,.012],[0,.532,-.028],.065,.09,s,.68)
    for(let i=-3;i<=3;i++){
      const a=i*.462
      group([.086*sin(a),.312,.094*cos(a)-.012],compose(ry(a),rx(-.051)),()=>{
        box('armor',O,[ .039,.329,.016],.007)
        for(let j=0;j<6;j++)clasp(g,[0,.049*j-.125,.009],.0032)
        if(!i)box('brass',[0,.028,.009],[.009,.259,.004])
      })
    }
    for(const y of [.171,.339,.437])plate(g,[0,y,-.011], .099,.104,.023,-PI,PI,{trim:'edge',n:17})
    ball('dark',[0,.504,-.017],[.182,.17,.191],{segments:14,rings:9})
    for(let i=0;i<3;i++)plate(g,[0,.478+i*.043,-.012],.092+i*.004,.094,.048,-1.871,1.871,
      {trim:i===1?'gold':'enamel',n:15})
    crest(g,[0,.524,.092],.045)
    rod('leather',[0,.521,-.012],[-s*.043,.915,.001],.088,{end:.141,segments:18})
    for(let i=0;i<4;i++)plate(g,[-s*.009*i,.604+.051*i,-.012],.109+i*.005,.138,
      .063,-1.88,1.88,{n:14,stitch:10,trim:i===0?'edge':'enamel'})
  })
}
function arm(g,s) {
  const {group,box,rod,ball,tube}=g
  joint(g,[.341*s,1.041,-.018],[.251*s,1.419,0],.071,.114,.346*s)
  group([s*.323,1.136,-.015],rz(.196*s),()=>{
    for(let j=0;j<3;j++)
      plate(g,[0,-.039+j*.032,0],.085,.092,.034,-PI,PI,
        {flare:.003,n:16,trim:j===0?'brass':'enamel',studs:11,stitch:14,color:j===1?'armor':'leather'})
    group([.086*s,0,0],ry(1.571*s),()=>crest(g,O,.027))
  })
  group([s*.26,1.417,0],rz(s*.211),()=>{
    ball('leather',[0,-.012,0],[.224,.191,.301],{segments:16,rings:9})
    for(let i=0;i<5;i++)plate(g,[0,-.058*i,-.011],.122+i*.006,.143+i*.011,
      .065,s>0?-.476: -3.58,s>0?3.58:.476,
      {trim:i===4?'brass':'enamel',flare:.011,stitch:12,studs:i===0||i===4?15:0,n:22})
    group([s*.087,-.047,.106],ry(.67*s),()=>crest(g,O,.029))
  })
  ball('leather',[s*.342,1.061,-.02],[.154,.197,.185],{segments:13,rings:8})
  group([s*.345,1.095,-.023],rx(-.34),()=>{
    joint(g,[0,-.346,.001],O,.054,.083,s,.49)
    for(let j=0;j<4;j++)
      plate(g,[0,-.263+j*.057,0],.066+j*.005,.064+j*.006,.072,-PI,PI,
        {flare:.004,n:16,trim:j===0?'gold':'enamel',studs:10})
    group([s*.067,-.155,0],ry(s*1.48),()=>{
      box('armor',O,[.082,.195,.016],.008)
      crest(g,[0,.022,.012],.026)
    })
    ball('leather',[0,-.344,.014],[.079,.142,.121],{segments:12,rings:8})
    group([s*.031,-.352,.012],ry(s*1.527),()=>{
      g.patch('armor',10,8,(u,v)=>[(u-.5)*(.101+.006*sin(v*PI)),-.052+v*.092,
        .008+.008*sin(PI*u)+.0013*sin(7*PI*v)])
      for(const y of [-.041,.031])tube('brass',times(8,(_,u)=>[(u-.5)*.101,y,.008+.008*sin(PI*u)]),.0021,{sides:5})
      crest(g,[0,-.003,.019],.021)
    })
    for(let j=0;j<4;j++) {
      const z=-.036+.028*j
      const f=[s*.014,-.381,z]
      const m=[s*.009,-.419-.006*sin(j),z+.009]
      const t=[-s*.023,-.437-.005*sin(j),z+.017]
      const end=add(t,[-s*.015,.008,-.006])
      cable(g,'leather',[f,m,t,end],v=>.0133-.0036*v,8,4)
      for(const [a,b] of [[f,m],[m,t]]) {
        rod('armor',a,lerp(a,b,.719),.0136,{segments:9,end:.012})
        ball('gunmetal',a,[.027,.029,.026],{segments:8,rings:5})
        g.group(add(a,[s*.014,0,0]),ry(s*PI/2),()=>clasp(g,O,.0038))
      }
      ball('enamel',end,[.019,.021,.022],{segments:7,rings:4})
    }
    rod('leather',[-s*.018,-.328,.046],[-s*.031,-.383,.082],.019,{segments:8})
  })
}
export function pedestal({box}) {
  box('enamel',[0,.047,0],[.902,.094,.743],.018)
  box('gunmetal',[0,.095,0],[.857,.015,.684],.007)
  box('brass',[0,.061,.373],[.33,.043,.005],.002)
  for(let i=0;i<34;i++)box('dark',[i*.007-.116,.061,.376],[.004,.011+.011*hash(64,i),.001])
}

export function sentinel(g) {
  const {group,rod}=g
  group([0,.103,0],identity,()=>{
    for(const s of halves)greave(g,s)
    // Waist, complete breastplate and back, rounded shoulder connection.
    rod('cloth',[0,.834,0],[0,1.393,0],.122,{end:.146,segments:24})
    g.ball('silk',[0,1.348,0],[.482,.189,.306])
    g.ball('silk',[0,1.04,0],[.394,.193,.287])
    g.ball('leather',[0,.935,0],[.48,.294,.344])
    for(let i=0;i<8;i++){
      const r=i/7
      plate(g,[0,1.006+.046*i,0],.181+.063*r,.143+.027*sin(r*1.7),.058,
        -PI,PI,{n:38,bow:-.013+.015*r,trim:i===7?'brass':'enamel',studs:i%2?0:28})
    }
    for(let i=0;i<9;i++) {
      const a=i*tau/9
      for(let j=0;j<5;j++)plate(g,[0,.675+j*.053,0],.337-j*.017,.243-j*.013,
        .063,a-.316,a+.316,{n:7,stitch:5,flare:.013,trim:j===0?'brass':'enamel',color:'armor',tint:.78+.051*j})
    }
    plate(g,[0,.936,0],.257,.19,.079,-PI,PI,{trim:'gold',n:38,studs:30,color:'leather'})
    crest(g,[0,.973,.211],.052)
    for(const s of halves) {
      cable(g,'leather',[[.189*s,1.336,-.125],[.174*s,1.427,.025],
        [.145*s,1.369,.137],[.139*s,1.336,.161],[.135*s,1.282,.146]],.019)
      crest(g,[.138*s,1.323,.178],.029)
      for(const k of halves) {
        cable(g,'cord',[[.138*s,1.306,.176],[(.138+k*.027)*s,1.277,.182],
          [(.138+k*.034)*s,1.294,.188],[.138*s,1.278,.191],
          [(.138-k*.009)*s,1.245,.184],[.129*s,1.192+.014*k,.162]],.0056,6)
      }
      g.ball('braid',[s*.138,1.279,.191],[.021,.021,.021],{segments:9,rings:5})
      for(let k=0;k<4;k++) {
        const x=(.061+k*.046)*s
        const z0=.172*sqrt(1-(x/.238)**2)+.012
        for(let i=0;i<5;i++){
          const p=[x*(1-.041*i),1.301-i*.046,z0]
          for(const j of halves){
            cable(g,k===0||k===3?'edge':'cord',[
              add(p,[j*.004,.021,-.01]),add(p,[j*.004,.017,.002]),
              add(p,[j*.001,-.002,.003]),add(p,[j*.004,-.009,-.012])],.0028,5,2)
          }
        }
      }
      arm(g,s)
    }
    helmet(g)
  })
}
