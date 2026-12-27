import {tau,rx,ry,identity} from './geometry.mjs'
const {sin,cos,PI}=Math

// A solid walnut cabinet, with a visible gap around each drawer.
export function sideboard({box,rod,drum}) {
  for(const x of [-.891,.891]) for(const z of [-.181,.181]) {
    rod('smoked',[x,.018,z],[x*.953,.233,z*.862],.026,{end:.045})
    drum('brass',[x,.019,z],.028,.038,.003,{segments:16})
  }
  box('smoked',[0,.389,0],[2.008,.441,.502],.023)
  box('teak',[0,.626,0],[2.057,.06,.539],.011)
  box('brass',[0,.59,0],[1.976,.011,.504],.003)
  for(const s of [-1,1]) {
    box('walnut',[s*.692,.395,.248],[.568,.346,.05],.007)
    for(let i=0;i<19;i++) {
      const x=s*(.433+.029*i)
      box('teak',[x,.395,.277],[.016,.338,.017],.005)
    }
    box('brass',[s*.487,.449,.304],[.013,.122,.047],.005)
  }
  box('pitch',[0,.385,.252],[.786,.361,.011])
  box('gunmetal',[0,.302,.257],[.751,.157,.057],.007)
  box('gunmetal',[0,.47,.257],[.751,.161,.057],.007)
}

// Separate amplifier geometry. The glassy meter faces are real geometry,
// so the readout remains legible under a grazing camera.
export function receiver(g) {
  const {box,drum,group}=g
  box('ink',[0,.082,0],[.533,.164,.341],.009)
  box('nickel',[0,.086,.172],[.52,.136,.02],.005)
  for(let i=0;i<26;i++) box('pitch',[(i-12.5)*.016,.166,-.023],[.008,.003,.162],.001)
  for(const s of [-1,1]) {
    box('pitch',[s*.062,.104,.184],[.114,.063,.008],.004)
    box('amber',[s*.062,.104,.19],[.101,.051,.004],.001)
    for(let i=0;i<17;i++) {
      const x=(i-8)*.005
      box('ink',[s*.062+x,.118-3*x*x,.193],[.0016,i%4?.004:.009,.001])
    }
    g.rod('ink',[s*.062,.08,.193],[s*.062+s*.021,.116,.193],.0008,{segments:6})
    group([s*.182,.083,.192],rx(PI/2),()=>{
      drum('gunmetal',[0,.004,0],.047,.023,.004)
      drum('nickel',[0,.017,0],.042,.022,.003)
      box('pitch',[-.015,.029,-.029],[.002,.002,.012])
    })
  }
  for(let i=0;i<6;i++)box('black',[(i-2.5)*.033,.049,.185],[.021,.011,.011],.001)
  g.ball('diode',[-.24,.11,.185],[.01,.01,.01],{segments:8,rings:5})
}

export function deck(g) {
  const {box,drum,group,rod,lathe,ball}=g
  for(const x of [-.216,.216]) for(const z of [-.152,.152])
    drum('ink',[x,.015,z],.032,.03,.005,{segments:18})
  box('teak',[0,.066,0],[.54,.082,.418],.014)
  box('black',[0,.111,0],[.521,.011,.399],.005)
  group([-.046,.117,0],identity,()=>{
    drum('nickel',[0,.018,0],.171,.036,.003,{segments:96})
    drum('pitch',[0,.038,0],.17,.009,.002,{segments:96})
    drum('vinyl',[0,.044,0],.164,.004,.001,{segments:96})
    for(let i=0;i<13;i++){
      const r=.059+.008*i
      lathe('black',[0,.046,0],[[r+.0013,0],[r+.0005,.0004],[r,0]],{segments:88})
    }
    drum('lacquer',[0,.046,0],.051,.002,.0005,{segments:56})
    drum('paper',[0,.0474,0],.022,.001,{segments:32})
    drum('brass',[0,.054,0],.004,.016,.001,{segments:20})
  })
  for(const [x,z] of [[.201,-.111],[.209,.147],[-.214,.162]]) {
    drum('brass',[x,.124,z],.023,.014,.002,{segments:24})
    drum('black',[x,.135,z],.021,.014,.002,{segments:24})
  }
  rod('nickel',[.201,.11,-.111],[.201,.209,-.111],.009)
  ball('gunmetal',[.201,.207,-.111],[.054,.049,.064])
  rod('brass',[.225,.205,-.167],[.146,.205,.073],.006,{segments:18})
  rod('brass',[.146,.205,.073],[.091,.187,.103],.006,{segments:18})
  group([.088,.183,.104],ry(-.895),()=>{
    box('black',[0,0,0],[.016,.015,.041],.003)
    box('lacquer',[0,-.012,.009],[.014,.009,.017],.002)
    rod('nickel',[0,-.014,.011],[0,-.019,.014],.001)
  })
}

// Recessed rings, rubber surrounds, cones and real mounting hardware.
export function speaker(g) {
  const {box,group,drum,lathe,ball}=g
  box('smoked',[0,.043,0],[.437,.086,.428],.012)
  box('brass',[0,.089,0],[.38,.012,.369],.003)
  box('walnut',[0,.586,0],[.408,1.001,.412],.028,{grain:1})
  box('pitch',[0,.591,.205],[.366,.957,.024],.011)
  for(const [h,r] of [[.332,.15],[.68,.133],[.92,.071]]) {
    group([0,h,.215],rx(PI/2),()=>{
      drum('gunmetal',[0,.006,0],r,.016,.004,{segments:56})
      const strip=(key,profile)=>lathe(key,[0,0,0],profile.map(([x,y])=>[r*x,r*y+.013]),{segments:64,smooth:true})
      strip('brass',[[.953,0],[.944,.011],[.922,.014],[.911,0]])
      strip('ink',[[.849,0],[.828,.038],[.79,.062],[.75,.04],[.716,0]])
      strip(h>.88?'bronze':'black',[[.74,.012],[.62,.003],[.25,-.058],[.04,-.064],[0,-.061]])
      ball(h>.88?'brass':'pitch',[0,.009,0],[r*.52,r*.32,r*.52])
      for(let j=0;j<6;j++) {
        const t=tau*j/6
        drum('nickel',[.879*r*sin(t),.016,.879*r*cos(t)],.0038,.003,0,{segments:8})
      }
    })
  }
  box('brass',[0,.15,.218],[.044,.014,.006],.001)
}
