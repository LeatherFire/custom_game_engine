import {O,tau,halves,times,hash,rx,ry,rz,compose,identity,face,screw,ring,cable,corners,vent,curve,clamp,add} from './craft.mjs'
const {PI,cos,sin,pow,abs}=Math
const displays=[
  [-.59,.974,.363,.445,.315,.338,-.176],
  [0,.986,.262,.628,.348,0,-.163],
  [.59,.974,.363,.445,.315,-.338,-.176],
  [0,1.414,.203,.692,.343,0,.132],
]
export function terminal(g) {
  const {group,box,rod}=g
  // The underside and cable chase are visible from the seated view.
  box('hull',[0,.731,.386],[1.751,.062,.759],.009)
  box('gunmetal',[0,.701,.39],[1.696,.027,.688],.006)
  box('raw',[0,.747,.768],[1.75,.011,.008])
  box('enamel',[0,.476,.137],[1.713,.313,.079],.009)
  for(const s of halves) {
    box('hull',[s*.835,.349,.387],[.071,.698,.744],.007)
    box('enamel',[s*.839,.012,.386],[.079,.024,.749],.005)
    box('gunmetal',[s*.825,.592,.34],[.115,.115,.46],.008)
    box('black',[s*.875,.671,.127],[.007,.028,.13])
    for(const z of [.08,.65])rod('steel',[s*.87,.53,z],[s*.88,.53,z],.009,{segments:8})
  }
  box('enamel',[.539,.433,.105],[.411,.491,.259],.014)
  vent(g,[.539,.49,.238],.364,.193)
  for(let i=0;i<8;i++)box(i===2?'standby':'led',[.402+.027*i,.294,.241],[.016,.009,.01])
  rod('gunmetal',[0,.762,.085],[0,1.479,.085],.034)
  box('dark',[0,1.026,.112],[1.456,.056,.061],.004)
  for(const [i,[x,y,z,w,h,a,b]] of displays.entries()){
    const p=[x,y,z]
    rod('gunmetal',[x,y,.114],p,.023)
    group(p,compose(ry(a),rx(b)),()=>{
      box('enamel',[0,0,-.044],[w*.64,h*.66,.071],.016)
      box('dark',O,[w+.032,h+.037,.041],.009)
      box('screen',[0,0,.023],[w+.002,h+.004,.007],.003)
      box('raw',[0,-h/2-.011,.021],[.038,.003,.0019])
      box('key',[w/2-.016,-h/2-.009,.021],[.007,.002,.003])
      corners(g,[0,0,-.078],w*.55,h*.58,.004)
    })
    cable(g,'rubber',[[x,y,z-.101],[x-.029,.875,.131],[x+.061,.792,.17],[x*.61,.774,.126],[.317,.769,.083]],.005)
  }
  // World-space route. Slack falls behind the desk, curves around the
  // scattered papers and rolls over the threshold to the charging dock.
  const power=[
    [2.496,.529,.807],[2.435,.151,.825],[2.352,.036,.832],[2.213,.011,.848],
    [1.911,.011,.868],[1.426,.011,.861],[.942,.011,.914],[.574,.011,1.069],
    [.357,.011,1.329],[.337,.011,1.591],[.518,.011,1.927],[.749,.011,2.139],
    [.853,.011,2.386],[.884,.011,2.648],[.89,.011,2.798],[.887,.009,2.84],
    [.886,-.003,2.856],[.885,-.039,2.879],[.888,-.053,2.915],[.916,-.054,3.068],
    [1.153,-.054,3.267],[1.469,-.054,3.39],[1.677,-.054,3.587],[1.709,-.032,3.747],
    [1.722,.081,3.791],[1.73,.498,3.793],[1.732,.603,3.804]
  ]
  cable(g,'rubber',power.map(([x,y,z])=>[z-.174,y,2.636-x]),.0105,9,6)
  cable(g,'rubber',[[.6,1.156,.319],[.841,1.281,.278],[.89,1.471,.126],[.89,2.197,.071],[.86,2.689,.064],[.98,2.89,.08]],.009)
  // 65 percent keyboard with a separated direction cluster and spacebar.
  group([.006,.77,.594],ry(.036),()=>{
    box('enamel',O,[.473,.015,.156],.006)
    for(let row=0;row<5;row++)for(let j=0;j<16;j++){
      if(row===4&&j>=4&&j<10)continue
      const x=(j-7.5)*.0285,z=(row-2)*.0284
      box(j===0&&row===0?'red':'rubber',[x,.011,z],[.025,.011,.025])
      box('key',[x-.006,.0169,z-.003],[.005,.0008,.003])
    }
    box('rubber',[-.029,.011,.0568],[.167,.012,.024],.003)
  })
  box('rubber',[.423,.764,.589],[.281,.004,.233],.002)
  group([.388,.77,.604],ry(.109),()=>{
    g.ball('ivory',[0,.011,0],[.065,.039,.105])
    box('dark',[0,.03,-.019],[.004,.007,.024],.002)
  })
}

export function monitors(g,alt=false) {
  for(const [i,[x,y,z,w,h,a,b]] of displays.entries())
    g.group([x,y,z],compose(ry(a),rx(b)),()=>{
      const uv=[(i%2)*.5,Math.floor(i/2)*.5,.5,.5]
      face(g,alt?'lit:amber:1.53':'lit:terminal:2.049',[0,0,.027],w,h,{uv})
    })
}
export function scan(g) {
  g.box('ice',O,[.138,.003,.002])
  g.box('led',[-.068,0,.001],[.009,.009,.001])
}

export function dispatchBoard(g){
  const {group,box}=g
  box('dark',[0,2.13,.026],[1.792,1.419,.058],.012)
  box('concrete',[0,2.111,.059],[1.766,1.359,.026],.012,{tint:.743})
  box('gunmetal',[0,2.611,.088],[1.79,.425,.067],.012)
  box('teal',[0,2.803,.133],[1.772,.126,.034],.008)
  box('blue',[0,2.82,.152],[1.589,.012,.013],.004)
  box('ochre',[0,2.602,.117],[1.749,.34,.054],.011)
  face(g,'print:plate',[0,2.602,.145],1.736,.323)
  for(const x of [-.823,.022,.824])for(const s of halves)screw(g,[x,2.602+.126*s,.148],.009,'gunmetal')
  function page(key,x,y,w,h,a=0,z=.081) {
    group([x,y,z],rz(a),()=>{
      box('pages',O,[w,h,.002])
      face(g,'print:'+key,[0,0,.0012],w,h)
      for(const s of halves)screw(g,[s*(w/2-.012),h/2-.013,.003],.006)
    })
  }
  page('atlas',-.493,2.133,.615,.467,.017)
  page('service',-.768,2.029,.107,.213,-.024,.09)
  page('assembly',-.05,2.234,.194,.246,-.064)
  page('blueprint',.271,2.189,.392,.31,.015)
  page('service',.568,2.232,.177,.255,.051,.09)
  page('service',.392,1.876,.182,.251,-.013)
  page('assembly',.707,2.062,.216,.311,-.048,.096)
  page('mark',.677,1.632,.261,.344,.151,.106)
  for(let i=0;i<3;i++) {
    box('ivory',[-.76+i*.167,1.833,.081],[.136,.082,.007])
    face(g,i===0?'print:grid':'print:atlas',[-.76+i*.167,1.833,.085],.116,.067)
  }
}
export function forms(g) {
  for(let i=0;i<7;i++) {
    const x=[.08,-.06,.106,-.12,.07,0,-.089][i], z=[-.17,.024,.137,-.106,.094,-.052,.077][i]
    g.group([x,i*.002+.001,z],compose(ry(hash(21,i)*1.65-.728),rx(-PI/2)),()=>{
      const buff=i===3||i===6
      g.box('pages',O,[.221,.309,.0019],0,{tint:buff?[.8,.55,.35]:.96})
      if(!buff)face(g,['print:service','print:assembly','print:blueprint'][i%3],[0,0,.0011],.214,.303)
      else {
        g.box('pages',[-.049,-.064,.0013],[.079,.032,.0007])
        g.box('red',[.077,.125,.0013],[.023,.024,.0009])
        for(let j=0;j<6;j++)g.box('gunmetal',[.005,-.029+j*.009,.0013],[.061+hash(i,j)*.048,.0011,.0006])
      }
    })
  }
}

// Sewn panel, modelled from back to front. Curvature continues through
// the edge and the decorative piping follows the actual end of the gusset.
function cushion(g,p,[w,h,d],bow,seed) {
  const r=Math.min(.038,h*.31,d*.319)
  const side=[w/2,h/2,d/2],inner=side.map(t=>t-r)
  const shape=q=>{
    const c=q.map((v,k)=>clamp(v,-inner[k],inner[k]))
    const dd=q.map((v,k)=>v-c[k]),len=Math.hypot(...dd)
    const x=q[0]/side[0],y=q[1]/side[1],z=q[2]/side[2]
    const ripple=(.0018*sin(x*23+2.4*y+seed)*sin(y*7-3*seed)
      +.00067*(cos(55*x+8*z)+sin(y*18+cos(x*17))))*(Math.max(abs(x),abs(y))**4)
    const b=(1-x*x)*(1-y*y)
    const thickness=(z<0?.004:.011)*b+.0012*cos(6*x+9*y+seed)+.66*ripple
    const v=c.map((t,k)=>t+(r+thickness)*dd[k]/len)
    v[2]+=x*x*bow-.0018*y
    return add(v,p)
  }
  for(let a=0;a<3;a++)for(const s of halves) {
    const b=(a+1)%3,c=(a+2)%3
    const per=[22,12,6]
    g.patch('cloth',per[b],per[c],(u,v)=>{
      const q=[0,0,0]
      q[a]=s*side[a]
      q[b]=s*side[b]*sin((u-.5)*PI)
      q[c]=side[c]*sin((v-.5)*PI)
      return shape(q)
    },{uv:(u,v,q)=>[q[b]*1.11+seed*.09,q[c]*1.1]})
  }
  for(const t of [-1,1]){
    const line=[]
    for(let i=0;i<4;i++){
      const x=i===0||i===3?1:-1,y=i<2?1:-1
      for(let j=0;j<=6;j++){
        const a=(i+j/6)*PI/2
        line.push(shape([x*inner[0]+r*cos(a),y*inner[1]+r*sin(a),t*(inner[2]+r*.56)]))
      }
      for(let j=1;j<12;j++){
        const q=i%2?[x*side[0],y*inner[1]*(1-j/6)]:[x*inner[0]*(1-j/6),y*side[1]]
        line.push(shape([q[0],q[1],t*(inner[2]+r*.56)]))
      }
    }
    line.push(line[0])
    g.tube('leather',line,.00192,{sides:5})
  }
}

// Adjustable seat and five polished, slightly swept revolving legs.
export function operator(g) {
  const {box,group,rod,tube,drum}=g
  for(let i=0;i<5;i++)group(O,ry(tau*i/5),()=>{
    const path=curve([[0,.179,0],[.012,.157,.12],[.019,.099,.269],[.021,.067,.391]],6)
    tube('steel',path,t=>.019-.0067*t,{sides:10})
    rod('raw',[.016,.068,.389],[.016,.034,.389],.012)
    for(const s of halves){
      const x=s*.009+.016
      rod('rubber',[x-.005,.026,.388],[x+.005,.026,.388],.026,{segments:18})
      rod('raw',[x-.006,.026,.388],[x+.006,.026,.388],.007,{segments:12})
    }
  })
  drum('enamel',[0,.165,0],.047,.066,.009,{segments:20})
  drum('raw',[0,.195,0],.042,.019,.003,{segments:20})
  drum('steel',[0,.258,0],.034,.263,.003,{segments:20})
  drum('enamel',[0,.357,0],.047,.112,.008,{segments:20})
  box('enamel',[0,.41,0],[.282,.052,.274],.013)
  box('plastic',[0,.438,.019],[.488,.031,.464],.014)
  group([0,.486,.019],rx(-PI/2-.025),()=>cushion(g,O,[.504,.519,.076],.0134,1))
  rod('steel',[0,.391,.016],[-.243,.379,.015],.006)
  box('dark',[-.239,.38,.014],[.062,.024,.041],.011)
  for(const s of halves) {
    cable(g,'steel',[[s*.147,.432,-.127],[s*.249,.432,-.117],[s*.287,.469,-.109],
      [s*.301,.625,-.042],[s*.301,.682,.003],[s*.301,.697,.125]],.012,10)
    rod('alloy',[s*.278,.487,-.106],[s*.278,.446,.011],.009)
    group([s*.30,.706,.016],rx(-.007),()=>{
      box('gunmetal',[0,-.009,0],[.052,.019,.321],.008,{steps:2})
      box('leather',[0,.004,0],[.061,.028,.332],.013,{steps:4})
    })
  }
  group([0,.482,-.217],rx(-.145),()=>{
    for(const sign of halves){
      cable(g,'steel',[[sign*.208,-.052,.109],[sign*.21,-.045,-.037],
        [sign*.196,.052,-.052],[sign*.167,.287,-.06],
        [sign*.178,.511,-.057],[sign*.16,.602,-.053]],.012,8)
      for(const y of [.119,.488]) {
        const x=(.196-.035*y)*sign
        rod('raw',[x,y,-.078],[x,y,-.043],.014)
      }
    }
    // Two shallow chrome rails sit clear of the upholstered back.
    for(const y of [.169,.418])
      box('gunmetal',[0,y,-.061],[.392,.031,.018],.006)
    for(let i=0;i<3;i++){
      const w=[.469,.479,.467][i],h=[.222,.223,.14][i],y=[.146,.376,.566][i]
      cushion(g,[0,y,.004],[w,h,i===0?.105:.093],i===0?.027:.017,i+3)
    }
    cable(g,'steel',[[0,.527,-.017],[0,.637,.004],[0,.797,.039]],.016,10)
    cushion(g,[0,.782,.042],[.311,.211,.094],.012,8)
    rod('gunmetal',[-.087,.674,0],[.087,.674,0],.013)
  })
}

// Return side of the set. The connection at the end of the lead belongs to
// the physical charging station, so looking back down the hall is supported.
export function bench(g) {
  const {group,box,rod}=g
  group([1.619,-.065,4.065],ry(PI),()=>{
    box('enamel',[0,.054,-.011],[1.32,.108,.444],.009)
    box('locker',[0,.411,0],[1.417,.633,.477],.012)
    box('black',[0,.446,.227],[1.374,.527,.046],.012)
    box('gunmetal',[0,.751,0],[1.458,.067,.522],.012)
    box('bench',[0,.788,0],[1.439,.009,.514],.003)
    for(const s of halves){
      box('hull',[s*.513,.443,.249],[.327,.501,.026],.009)
      vent(g,[s*.513,.579,.263],.213,.114,5)
      for(const i of halves)screw(g,[s*.513+i*.129,.221,.265],.007)
      box('dark',[s*.513,.36,.267],[.093,.052,.012],.003)
      box('alloy',[s*.513,.36,.279],[.066,.009,.014],.004)
    }
    for(const y of [.243,.377,.512]){
      box('hull',[0,y,.25],[.683,.128,.022],.004)
      box('enamel',[0,y+.014,.264],[.324,.052,.007],.003)
      box('raw',[0,y+.02,.279],[.262,.009,.026],.003)
    }
    for(const x of [-.113,.003,.119])group([x,.668,.246],identity,()=>{
      box('enamel',O,[.09,.063,.019],.009)
      rod('steel',[0,0,.01],[0,0,.019],.023,{segments:16})
      rod('dark',[0,0,.014],[0,0,.03],.018,{segments:12})
      if(x<0)rod('rubber',[0,0,.023],[0,0,.049],.014,{segments:16})
      box(x<0?'led':'standby',[.031,.019,.011],[.011,.005,.004])
    })
    // Clamshell equipment case with banded lid and replaceable corner shoes.
    group([-.196,.794,.017],ry(-.092),()=>{
      box('ochre',[0,.092,0],[.72,.18,.407],.029,{steps:3})
      box('dark',[0,.142,0],[.726,.013,.411],.006)
      for(const s of halves)for(const t of halves){
        box('rubber',[s*.32,.094,t*.171],[.086,.187,.074],.012)
        box('ochre',[s*.253,.182,0],[.044,.013,.383],.006)
      }
      for(const s of halves){
        box('enamel',[s*.218,.118,.202],[.049,.092,.014],.004)
        box('alloy',[s*.218,.128,.214],[.034,.039,.007],.003)
      }
      cable(g,'gunmetal',[[-.106,.09,.196],[-.103,.09,.237],[.103,.09,.237],[.106,.09,.196]],.014)
      box('rubber',[0,.09,.237],[.153,.029,.036],.013)
      box('gunmetal',[0,.183,.04],[.186,.003,.121])
      for(let i=0;i<11;i++)box('edge',[-.071+i*.013,.185,.06],[.005,.001,.016+hash(i,135)*.051])
    })
    for(let i=0;i<4;i++) {
      group([.421+i*.036,.795,-.038],rz(-.016),()=>{
        box('pages',[0,.141,0],[.031,.276,.207],.003)
        box(i%2?'teal':'olive',[0,.141,.108],[.036,.283,.014],.004)
        box('ivory',[0,.134,.116],[.025,.138,.005])
        rod('enamel',[0,.043,.111],[0,.043,.119],.009)
      })
    }
    group([.517,1.547,-.224],identity,()=>{
      box('dark',O,[.319,.621,.081],.012)
      vent(g,[0,.054,.039],.233,.403,15)
      for(let i=0;i<3;i++)box(i===1?'led':'rubber',[-.056+i*.058,-.211,.045],[.042,.01,.006])
      for(const i of halves) cable(g,'rubber',[[i*.03,.307,0],[i*.04,.719,.011],[i*.018,.911,.012],
        [.158+i*.029,1.103,.013],[.743,1.237+i*.034,.015],[.812,1.298+i*.034,.004],[.827,1.308+i*.034,-.083]],.009)
    })
  })
}
