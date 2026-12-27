import {O,halves,times,tau,hash,pol,add,rx,ry,rz,identity,arc,ring,face,screw,corners,vent,cable,elbow} from './craft.mjs'
const {abs,sin,cos,PI,max}=Math
// Finished floor at 0. Room -3.18..2.65 by -3.48..4.34. Hall opens east.
export function shell(g) {
  const {box,group}=g
  box('black',[-.27,-.161,-.32],[5.85,.284,6.35])
  // Softened slate edges retain a 2.6 mm shadow gap.
  for(let i=0;i<6;i++)for(let j=0;j<7;j++) {
    const x=-3.18+(i+.5)*.972,z=-3.48+(j+.5)*.898
    box('tile',[x,-.018,z],[.9694,.036,.8954],.002,{steps:1,grain:0,tint:.871+.129*hash(i,j)})
  }
  box('gunmetal',[-.263,-.047,2.824],[5.834,.094,.036],.005)
  box('black',[1.78,-.199,3.419],[10.24,.235,2.14])
  box('black',[4.75,-.199,1.743],[4.31,.235,2.53])
  // Alternating bookmatched boards in the entrance.
  for(let j=0;j<6;j++)for(const sign of halves) {
    const z=1.17+j*.545
    for(let i=0;i<75;i++) {
      const x=-3.57+i*.142
      if(z<2.79&&x<2.62) continue
      g.patch('deck',1,1,(u,v)=>[x+u*.1405+(v-.5)*.267,-.065,z+(v-.5)*sign*.538/2+sign*.13625],
        {flip:sign>0,tint:.51+.488*hash(i*7+sign,j),uv:(u,v)=>[v*.73+i*.268,u*.17+j*.163]})
    }
  }
  // Cast wall modules with recessed seams and a continuous dark backing.
  function wall(p,yaw,w,h,key,cols,rows) {
    group(p,ry(yaw),()=>{
      box('dark',[0,h/2,-.119],[w,.002+h,.152])
      for(let i=0;i<cols;i++)for(let j=0;j<rows;j++) {
        const x=(i-(cols-1)/2)*w/cols, y=(j+.5)*h/rows
        box(key,[x,y,-.026],[w/cols-.004,h/rows-.004,.052],.003,{tint:.89+.11*hash(i,j)})
        if(key==='teal'||key==='hull')corners(g,[x,y,0],w/cols-.091,h/rows-.084,.007)
      }
      box('enamel',[0,.032,.008],[w,.113,.028],.004)
      box('raw',[0,.091,.012],[w,.007,.024])
    })
  }
  wall([-3.18,0,.43],PI/2,7.84,3.32,'darkwall',7,3)
  wall([-.27,-.075,4.34],PI,5.84,3.4,'darkwall',6,2)
  wall([2.65,0,-1.142],-PI/2,4.676,3.32,'concrete',4,3)
  wall([3.043,0,1.54],-PI/2,.721,3.32,'teal',1,1)
  wall([4.88,-.074,4.34],PI,4.5,3.4,'hull',5,2)
  wall([5.014,-.074,1.19],0,3.694,3.4,'teal',5,1)
  for(const s of halves)wall([6.691,-.074,2.768+s*1.132],-PI/2,.946,3.4,'darkwall',1,2)
  // Recessed service lift. The sliding panel can park behind the facing.
  box('enamel',[6.834,2.606,2.768],[.631,.391,1.564],.009)
  box('hull',[7.381,-.108,2.768],[1.66,.082,1.529])
  box('dark',[7.418,2.434,2.768],[1.743,.067,1.587])
  for(const s of halves){
    box('hull',[7.423,1.182,2.768+s*.698],[1.379,2.512,.048],.012)
    box('enamel',[7.42,.936,2.768+s*.659],[1.324,.062,.06],.014)
    box('ochre',[7.424,1.567,2.768+s*.673],[1.309,.176,.011],.003)
    box('under',[7.444,2.382,2.768+s*.506],[1.222,.026,.028],.006)
    box('gunmetal',[6.633,1.175,2.768+s*.676],[.084,2.497,.062],.004)
  }
  box('teal',[8.161,1.162,2.768],[.115,2.638,1.507])
  group([8.095,1.588,2.768],ry(-PI/2),()=>face(g,'print:plate',O,1.221,.244))
  box('enamel',[8.042,.926,2.768],[.071,.063,1.285],.012)
  for(const z of [-.051,0,.051])box('raw',[6.611+z,-.063,2.768],[.026,.008,1.294])
  for(let i=0;i<5;i++)box('dark',[7.402,-.064,2.3+i*.234],[1.353,.003,.014])
  box('hull',[2.89,1.645,1.191],[.577,3.36,.066],.01)
  box('teal',[3.141,1.621,1.9],[.2,3.387,.06],.006)
  box('gunmetal',[3.04,1.641,1.936],[.061,3.416,.079],.006)
  box('raw',[3.227,1.535,1.936],[.034,3.217,.023],.004)
  box('enamel',[5.023,2.973,2.77],[3.66,.414,3.175])
  box('enamel',[3.01,3.21,2.77],[.74,.23,3.18])
  wayfinding(g)
  rainRack(g)
  // Outside of the round bulkhead. Everything inside the opening is real depth.
  box('darkwall',[-2.85,1.665,-3.56],[.66,3.41,.16],.006)
  for(let j=0;j<3;j++)box('darkwall',[1.645,(j+.5)*1.11,-3.56],[2.024,1.106,.16],.004)
  // Raised service bay above the entrance. The high camera has physical
  // clearance and the same ceiling geometry remains in all views.
  box('dark',[-.26,3.446,-.858],[6.02,.2,5.251])
  for(const x of [-3.178,2.651])box('darkwall',[x,3.867,3.048],[.103,1.167,2.71],.012)
  for(const z of [1.749,4.341])box('concrete',[-.27,3.867,z],[5.84,1.167,.08],.01)
  box('dark',[-.26,4.478,3.02],[6.02,.15,2.754])
  box('gunmetal',[-3.042,1.552,2.736],[.304,3.264,.262],.014)
  box('darkwall',[-3.041,1.558,2.868],[.295,3.251,.038],.006)
  box('black',[-2.892,1.557,2.873],[.02,3.248,.041],.005)
  box('enamel',[-2.906,1.53,2.801],[.068,3.239,.031],.006)
  box('dark',[-3.023,.743,2.889],[.034,.247,.013],.003)
  box('enamel',[-3.023,.744,2.896],[.018,.208,.017],.004)
  for(let i=0;i<5;i++)for(let j=0;j<6;j++){
    const x=-3.18+(i+.5)*1.17,z=-3.48+(j+.5)*1.306
    box('concrete',[x,j>=4?4.417:3.357,z],[1.164,.074,1.3],.005,{tint:.754+.215*hash(i,j)})
  }
  for(const z of [-3.32,-1.18,4.276]){
    box('gunmetal',[-.27,z>4?4.201:3.212,z],[5.82,.21,.206],.012)
    box('enamel',[-.27,z>4?4.102:3.112,z],[5.83,.034,.244],.005)
    box('raw',[-.27,z>4?4.097:3.107,z+.122],[5.83,.009,.005])
    for(const x of [-2.96,0,2.45])box('raw',[x,z>4?4.207:3.224,z+.1],[.15,.171,.013])
  }
  for(const x of [-2.99,-.592,2.54])box('gunmetal',[x,3.282,-.866],[.066,.077,5.261],.005)
  // The visible ventilation trunk runs from the bed to the vestibule.
  for(let i=0;i<5;i++) {
    const z=-.648+i*.991
    box('gunmetal',[2.329,3.052,z],[.681,.34,.99],.018)
    box('enamel',[2.329,3.054,z-.48],[.709,.369,.034],.005)
    box('raw',[1.988,2.914,z],[.01,.014,.971])
    if(i%2===1)group([2.331,2.882,z],rx(PI/2),()=>vent(g,O,.425,.436,14))
  }
  elbow(g,'gunmetal',[[-3.102,2.945,4.3],[-3.102,2.945,-3.32],[.325,2.945,-3.32],[.325,2.302,-3.32],[2.64,2.302,-3.32]],.049,.203)
  elbow(g,'enamel',[[-3.102,2.804,4.3],[-3.102,2.804,-3.235],[.166,2.804,-3.235],[.166,2.192,-3.235],[2.64,2.192,-3.235]],.036,.179)
  for(const x of [-2.62,-1.705,-.13]) {
    box('dark',[x,2.88,-3.399],[.072,.234,.144],.009)
    for(const [y,z,r] of [[2.945,-3.32,.056],[2.804,-3.235,.042]])
      g.rod('raw',[x-.021,y,z],[x+.021,y,z],r)
  }
  for(const z of [-2.62,-1.03,.362,2.75])
    box('enamel',[-3.114,2.92,z],[.137,.313,.05],.012)
  for(const i of [0,1,2])cable(g,'rubber',[
    [-3.17,3.18,1.471+i*.051],[-2.52,3.22,1.574+i*.053],[-1.61,3.251-.031*i,1.552+i*.034],[-.07,3.261,1.58+i*.041],[1.43,3.223-i*.026,1.59],[2.12,2.981,2+i*.062]],.012)
  for(const [z,y,x] of [[-2,2.753,-.801],[.892,2.851,-.602]]) {
    group([x,y,z],identity,()=>{
      for(const s of halves){
        box('enamel',[s*1.126,3.294-y,0],[.142,.042,.105],.005)
        g.rod('dark',[s*1.126,.033,0],[s*1.126,3.307-y,0],.009)
        g.rod('gunmetal',[s*1.05,0,0],[s*1.18,0,0],.038)
      }
      box('enamel',[0,.013,0],[2.232,.04,.059],.012)
    })
  }
  // Utility lighting in the hall. The end door has depth beyond its retracting leaf.
  for(let i=0;i<2;i++) {
    box('black',[4.19+i*1.6,2.735,2.83],[1.44,.093,.152],.017)
    box('tube',[4.19+i*1.6,2.685,2.83],[1.26,.015,.057],.006)
  }
  group([4.573,1.986,1.191],identity,()=>vent(g,O,.715,.368,11))
  box('black',[6.68,2.438,2.768],[.149,.157,1.452],.009)
  for(const s of halves)box('blue',[6.585,1.165,2.768+s*.667],[.023,2.415,.023])
  for(const s of halves)box('raw',[6.607,1.258,2.768+s*.718],[.081,2.659,.046],.005)
  // Power feed loops over the step and terminates in the lift control box.
  cable(g,'rubber',[[2.72,2.951,1.934],[3.074,2.873,1.99],[3.112,1.613,1.982],
    [3.3,.247,2.341],[3.428,-.053,2.347],[3.67,-.053,2.401],[3.89,-.052,2.468],
    [3.641,-.052,3.302],[3.596,-.052,3.741],[4.284,-.052,3.94],[5.314,-.052,3.809],
    [6.342,-.05,3.944],[6.633,-.011,3.914],[6.613,.387,3.911],[6.605,1.228,3.915]],.012,9)
  box('enamel',[6.626,1.242,3.948],[.147,.352,.224],.014)
  box('black',[6.547,1.275,3.948],[.016,.176,.149],.004)
  for(let i=0;i<3;i++)elbow(g,'dark',[[2.644,3.03,1.318+i*.052],[2.666,3.101,1.664+i*.052],
    [2.887,3.14,1.762+i*.052],[3.013,2.893,1.792+i*.04]],.008,.061)
  // Telescopic aerial and its clamp above the travel cases.
  group([.65,.575,-3.182],rz(.139),()=>{
    g.rod('bronze',O,[0,1.442,0],.043,{segments:24})
    for(const y of [.029,.144,.458,.897,1.321,1.47])
      g.drum('enamel',[0,y,0],.056,.057,.006,{segments:20})
    for(const y of [.167,.483,1.354])
      g.drum('brass',[0,y,0],.051,.007,0,{segments:20})
    g.rod('rubber',[0,.98,0],[0,1.279,0],.046,{segments:16})
    g.rod('dark',[0,.897,0],[0,.897,-.301],.037)
    box('gunmetal',[0,.897,-.224],[.154,.086,.028],.009)
    screw(g,[-.059,.897,-.207],.009)
    screw(g,[.059,.897,-.207],.009)
  })
  // A service panel behind the arrival camera.
  group([-.43,1.24,4.332],ry(PI),()=>{
    box('black',O,[1.796,2.657,.092],.024)
    for(const s of halves) {
      box('locker',[.396*s,0,.056],[.783,2.48,.075],.011)
      box('gunmetal',[.396*s,-.347,.099],[.756,.112,.019],.003)
      box('halo',[s*.802,0,.057],[.016,2.476,.017])
      vent(g,[.444*s,.863,.091],.441,.234)
      corners(g,[.396*s,-.012,.099],.706,2.353,.008)
      box('raw',[s*.061,-.346,.119],[.033,.192,.032],.006)
      box('black',[s*.171,-.91,.096],[.251,.05,.021],.005)
      for(let j=0;j<7;j++)box('gunmetal',[s*(.075+.033*j),-.91,.106],[.012,.035,.013])
      if(s<0)face(g,'print:soundings',[s*.396,.329,.096],.542,.259,{uv:[.004,.77,.47,.225]})
      else {
        box('enamel',[s*.396,.318,.095],[.45,.241,.013],.007)
        face(g,'print:soundings',[s*.396,.318,.105],.401,.188,{uv:[.506,.77,.489,.225]})
      }
    }
  })
}

function wayfinding(g) {
  const {group,box,rod}=g
  // Fibre-based paper mount, anodised frame, picture light and wall cleats.
  group([-3.146,1.848,1.416],ry(PI/2),()=>{
    box('black',O,[1.594,.951,.048],.008)
    box('pages',[0,0,.025],[1.559,.916,.005])
    face(g,'print:soundings',[0,0,.029],1.515,.869,{uv:[.003,.002,.994,.577]})
    for(const s of halves) {
      box('gunmetal',[0,.467*s,.019],[1.593,.022,.039],.004)
      box('gunmetal',[.788*s,0,.019],[.019,.921,.039],.004)
      box('bronze',[0,s*.457,.033],[1.568,.004,.007])
      box('bronze',[s*.778,0,.034],[.004,.918,.007])
      box('enamel',[s*.329,.558,-.016],[.086,.061,.043],.006)
      rod('gunmetal',[s*.329,.561,0],[s*.329,.594,.166],.01)
    }
    box('gunmetal',[0,.597,.162],[.954,.039,.058],.011)
    box('under',[0,.58,.156],[.91,.006,.024])
  })
  // Replace the blank end cap with access plates. Access is from the
  // hallway and clear of the display turntable on the opposite side.
  group([3.151,1.525,1.936],identity,()=>{
    box('gunmetal',[0,.142,.007],[.139,2.703,.027],.005)
    for(const y of [-.97,-.29,.34,1.13]){
      box('teal',[0,y,.024],[.121,.356,.021],.006)
      corners(g,[0,y,.036],.081,.306,.004)
    }
  })
  group([4.387,1.824,1.195],identity,()=>{
    box('enamel',[.189,.153,-.012],[.879,.483,.031],.013)
    corners(g,[.189,.153,.007],.819,.412,.006)
    box('gunmetal',[.497,-.325,.013],[1.703,.291,.048],.009)
    face(g,'print:soundings',[.497,-.325,.039],1.646,.246,{uv:[.004,.597,.991,.147]})
    box('blue',[.497,-.172,.029],[1.683,.008,.019])
    for(const y of [-.85,-.906]) {
      rod('gunmetal',[-1.187,y,.054],[2.239,y,.054],.019,{segments:12})
      for(let k=0;k<5;k++) {
        const x=-1.076+k*.771
        box('enamel',[x,y,.024],[.039,.045,.072],.007)
        rod('raw',[x-.012,y,.054],[x+.012,y,.054],.026)
      }
    }
  })
  // Low-voltage service bay facing the signs. Keep all controls off the floor path.
  group([4.842,1.47,4.326],ry(PI),()=>{
    box('enamel',O,[1.391,1.407,.039],.014)
    for(const s of halves) {
      const x=.341*s
      box('locker',[x,0,.021],[.676,1.381,.046],.011)
      vent(g,[x,.467,.052],.527,.273,7)
      corners(g,[x,-.002,.046],.607,1.308,.007)
      box('black',[s*.109,.018,.045],[.096,.208,.007],.006)
      rod('steel',[s*.106,-.054,.075],[s*.106,.074,.075],.011,{segments:10})
      for(const j of halves)box('gunmetal',[s*.106,j*.057+.011,.059],[.026,.023,.038],.005)
      for(const j of halves)box('raw',[s*.677,j*.439,.046],[.037,.069,.019],.007)
    }
    face(g,'print:soundings',[-.398,-.33,.047],.277,.134,{uv:[.508,.773,.487,.218]})
    for(let j=0;j<4;j++) {
      const x=.318+j*.071
      box('gunmetal',[x,1.029,.022],[.041,.697,.041],.009)
      box('dark',[x,.711,.022],[.05,.088,.054],.006)
      box('raw',[x,1.231,.022],[.047,.032,.051],.006)
      box('ochre',[x,-.357,.053],[.029,.084,.011],.003)
    }
  })
  for(const z of [1.422,4.093]) {
    box('dark',[4.955,2.744,z],[3.532,.037,.289],.004)
    for(let j=0;j<3;j++) {
      const dz=z+(j-1)*.061
      rod(j===0?'raw':'gunmetal',[3.171,2.691,dz],[6.645,2.691,dz],.021,{segments:9})
    }
    for(let j=0;j<4;j++)box('enamel',[3.341+j*1.04,2.687,z],[.049,.059,.261],.008)
  }
}

export function strips({rod},on=true) {
  for(const [z,y,x] of [[-2,2.753,-.801],[.892,2.851,-.602]])
    rod(on?'tube':'porcelain',[x-1.06,y-.01,z],[x+1.06,y-.01,z],.028,{segments:20})
}

export function bulkhead(g) {
  const {patch,box,group,rod,tube}=g
  const r=1.264,k=1.578
  // Map the annulus onto a square so even grazing shots see a true through-hole.
  for(const [z,flip] of [[0,true],[-.195,false]]) {
    patch('ochre',144,4,(u,v)=>{
      const a=u*tau
      return pol(r+(k/max(abs(sin(a)),abs(cos(a)))-r)*v,a,z)
    },{flip,uv:(u,v,[x,y])=>[x*.58,y*.58],tint:(u,v)=>.75+.24*sin(PI*v)})
  }
  for(const s of halves) {
    box('ochre',[s*k,0,-.1],[.02,3.35,.21],.004)
    box('ochre',[0,s*(k+.058),-.1],[3.17,.117,.2],.004)
    box('gunmetal',[s*1.58,0,-.039],[.035,3.37,.145],.008)
    box('enamel',[0,s*1.57,.024],[3.16,.098,.05],.012)
  }
  ring(g,'ochre',[0,0,-.065],r-.034,r+.058,.26,.019,144)
  ring(g,'enamel',[0,0,-.032],r-.069,r-.026,.121,.007,144)
  ring(g,'halo',[0,0,.033],r-.043,r-.033,.008,.002,144)
  ring(g,'gunmetal',[0,0,-.141],r-.097,r-.033,.046,.012,144)
  for(let i=0;i<32;i++){
    const a=(i+.48)*tau/32
    screw(g,pol(r+.024,a,.065),.011,'gunmetal')
    if(i%2===0)screw(g,pol(r-.056,a,.03),.007)
  }
  for(const a of [-PI/4,0,PI/4])group([0,0,-.047],rz(a),()=>{
    for(const s of halves) {
      const w=.079+(a===0?.025:0)
      box('enamel',[0,s*.74,0],[w,.972,.115],.009)
      box('gunmetal',[0,s*.731,.057],[w*.716,.952,.008],.004)
      box('dark',[0,s*1.165,.009],[w+.055,.083,.119],.013)
      for(const y of [.352,.746,1.153])screw(g,[0,s*y,.069],.012,'raw')
    }
  })
  ring(g,'gunmetal',[0,0,-.029],.226,.332,.164,.012)
  ring(g,'dark',[0,0,.055],.221,.236,.019,.003)
  for(let i=0;i<12;i++)screw(g,pol(.279,(i+.5)*tau/12,.055),.018,'raw')
  for(const a of [0,1,2,3])group(O,rz(a*PI/2),()=>{
    for(const s of halves) {
      screw(g,[s*1.403,1.461,0],.014)
      box('dark',[s*1.503,.887,.002],[.064,.004,.003])
    }
  })
  for(let j=0;j<9;j++) box('dark',[1.415,.16-j*.021,.003],[.086,.011,.007])
  // Worn paint seams and exposed fastener lines.
  for(let i=0;i<116;i++){
    const x=3.06*hash(i,56)-1.53,y=3.022*hash(i,54)-1.51
    if(x*x+y*y<1.33**2)continue
    box('enamel',[x,y,.0008],[.004+hash(i,73)**5*.023,.003+hash(i,22)**4*.017,.002])
  }
}
export function pane(g) {
  g.group([0,0,-.139],rx(PI/2),()=>g.drum('pane',O,1.245,.044,0,{segments:144,tile:1.29}))
}

export function hatch(g) {
  // Slides along +Z, from the centre of the opening into a wall pocket.
  const {group,box}=g
  box('teal',[0,1.157,0],[.049,2.433,1.296],.015)
  group([-.029,1.304,0],ry(-PI/2),()=>{
    ring(g,'red',O,.223,.269,.009,.002,48)
    group([0,0,.005],rz(-.786),()=>box('red',O,[.476,.042,.007]))
    for(let i=0;i<4;i++)g.rod('red',[i*.112-.168,.489,-.002],[i*.112-.168,.489,.004],.032)
  })
  for(const s of halves)box('enamel',[0,1.157,s*.635],[.058,2.414,.024],.007)
  for(let i=0;i<6;i++)box('gunmetal',[-.025,.113+i*.024,0],[.006,.012,1.103],.002)
}
export function badge(g,ok){
  g.box(ok?'led':'standby',O,[.009,.024,.119],.004)
  for(let j=0;j<5;j++)g.box('raw',[0,-.068,.021*j-.042],[.008,.037,.008],.002)
}

// A recessed drip tray, hanging hooks and a tied, eight-gore commuter umbrella.
function rainRack(g) {
  const {box,group,rod}=g
  group([-2.139,-.065,4.329],ry(PI),()=>{
    box('enamel',[0,.009,.212],[1.224,.018,.431],.007)
    box('rubber',[0,.018,.212],[1.186,.004,.395])
    for(let i=0;i<36;i++)box('rubber',[(i-17.5)*.032,.022,.213],[.014,.006,.379],.002)
    for(const s of halves) {
      box('gunmetal',[s*.6,.022,.212],[.023,.043,.422],.006)
      box('gunmetal',[0,.026,.214+s*.204],[1.187,.031,.023],.006)
    }
    box('teal',[0,1.302,.017],[1.219,2.026,.038],.012)
    box('black',[0,1.329,.038],[1.104,1.869,.016],.004)
    for(let i=0;i<10;i++) {
      const x=(i-4.5)*.109
      box('hull',[x,1.33,.048],[.106,1.854,.018],.006)
      for(const y of [.462,2.166])screw(g,[x,y,.057],.007)
    }
    for(const x of [-.502,.502]) {
      box('enamel',[x,1.966,.124],[.031,.137,.168],.008)
      box('raw',[x,1.974,.098],[.052,.091,.027],.004)
      box('gunmetal',[x,2.271,.171],[.029,.083,.21],.005)
    }
    box('gunmetal',[0,2.335,.141],[1.287,.039,.298],.012)
    box('tube',[0,2.308,.23],[1.02,.014,.033],.004)
    rod('brass',[-.55,1.966,.195],[.55,1.966,.195],.02,{segments:14})
    for(const x of [-.389,-.163,.076,.306]) {
      rod('gunmetal',[x-.02,1.966,.195],[x+.02,1.966,.195],.028,{segments:12})
      cable(g,'raw',[[x,1.966,.212],[x,1.923,.221],[x,1.887,.235],[x,1.883,.277],[x,1.909,.284]],.009)
    }
    group([.253,1.909,.239],rz(.014),()=>umbrella(g))
    // Keyring and stamped work tag.
    group([-.39,1.861,.27],rz(-.193),()=>{
      ring(g,'brass',O,.021,.026,.005,.001,24)
      box('ochre',[.031,-.049,0],[.043,.078,.009],.004)
      screw(g,[.014,-.02,.005],.004)
      box('black',[.031,-.066,.005],[.037,.011,.003],.001)
      ring(g,'raw',[-.007,-.032,.003],.006,.011,.004,.001,18)
      box('alloy',[-.014,-.06,.005],[.012,.042,.006],.002)
      for(const y of [-.074,-.067,-.062])box('alloy',[-.008,y,.005],[.009,.004,.006])
    })
  })
}
function umbrella(g) {
  const {rod,drum,tube}=g
  const h=.776
  const hook=times(35,(_,u)=>[.053-.053*cos(PI*u),.053*sin(PI*u),0])
  hook.unshift([0,-.119,0])
  hook.push([.106,-.032,0])
  tube('bronze',hook,.013,{sides:14})
  rod('gold',[.106,-.034,0],[.106,-.026,0],.0134)
  rod('gunmetal',[0,-.14,0],[0,-1.058,0],.008,{segments:16})
  drum('rubber',[0,-1.068,0],.01,.028,.004,{segments:12})
  drum('brass',[0,-.124,0],.0132,.014,.003,{segments:16})
  const point=(u,t)=>{
    const theta=tau*u
    const r=.009+.062*t**.707
    const tie=.43*Math.exp(-((t-.814)**2)/.0032)
    const crease=1+.137*sin(theta*8+1.76*t)+.077*sin(theta*16+2.81*t)+.041*sin(theta*24+sin(t*19))
    const radius=r*(1-tie)*crease
    const a=theta+.792*t+.11*sin(t*5.3)
    const height=h*t-.031*t**5*cos(8*theta)
    return [radius*sin(a),height-.966,radius*cos(a)]
  }
  g.patch('silk',92,46,point,{uv:(u,v)=>[u*1.4,v*2.3]})
  tube('saffron',times(113,(_,u)=>point(u,1)),.00289,{sides:5})
  for(let i=0;i<8;i++){
    const p=point(i/8,1)
    rod('brass',p,add(p,[0,.013,0]),.0031)
    if(i%2)tube('braid',times(35,(_,t)=>point(i/8,t)),.0013,{sides:5})
  }
  drum('leather',[0,-.333,0],.046,.043,.004,{segments:28})
  screw(g,[0,-.331,.047],.008,'brass')
}
