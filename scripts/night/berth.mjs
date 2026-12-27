import {O,halves,times,tau,hash,ry,rz,identity,lerp,corners,face,ring,vent,screw} from './craft.mjs'
import {fabric} from './drape.mjs'
const {sin,cos,PI,abs,pow}=Math

// Split lid, compression bands, rubber bumpers, recessed hasps.
export function caseBox(g) {
  const {box,group,rod}=g
  box('olive',[0,.137,0],[.854,.261,.452],.021)
  box('rubber',[0,.211,0],[.858,.019,.454],.009)
  box('olive',[0,.247,0],[.864,.064,.46],.013)
  for(const i of [-1,0,1])box('olive',[i*.201,.275,0],[.042,.021,.452],.007)
  for(const s of halves) {
    for(const t of halves) {
      box('rubber',[s*.391,.036,t*.197],[.081,.072,.078],.013)
      box('olive',[s*.358,.14,t*.224],[.04,.273,.021],.006)
    }
    group([0,0,.231*s],ry(s<0?PI:0),()=>{
      box('enamel',[0,.122,0],[.199,.047,.012],.006)
      box('olive',[0,.13,.013],[.162,.021,.02],.005)
      for(const u of halves){
        box('gunmetal',[u*.277,.186,.002],[.05,.145,.012],.005)
        box('raw',[u*.277,.188,.012],[.035,.076,.01],.005)
        box('enamel',[u*.277,.17,.017],[.018,.019,.004])
      }
    })
    group([.427*s,0,0],ry(PI*s/2),()=>{
      box('gunmetal',[0,.129,.002],[.204,.082,.006],.006)
      box('raw',[0,.106,.016],[.162,.017,.023],.005)
      for(let j=0;j<12;j++)box('pages',[-.054+.006*j,.16,.007],[.003,.017*hash(j,9),.002])
    })
  }
}

export function bed(g) {
  const {box,patch,tube}=g
  box('dark',[0,.137,0],[2.23,.264,1.456],.035)
  box('olive',[0,.263,0],[2.278,.069,1.499],.02)
  for(let i=0;i<4;i++)for(const s of halves) {
    const x=-.838+i*.559
    box('olive',[x,.141,s*.697],[.553,.282,.139],.018)
    box('dark',[x,.221,s*.769],[.546,.008,.011])
    box('rubber',[x,.117,s*.767],[.165,.074,.014],.006)
    box('gunmetal',[x,.119,s*.78],[.129,.018,.011],.004)
    for(const j of halves)box('raw',[x+j*.196,.205,s*.771],[.033,.134,.021],.006)
  }
  box('linen',[0,.419,0],[2.234,.25,1.478],.104,{steps:6})
  for(const s of halves)for(const y of [.354,.476])
    tube('thread',times(22,(i,t)=>[-1.044+t*2.088,y,s*(.731-.025*pow(abs(t-.5)*2,16))]),.0031,{sides:6})

  function hem(key,point,width,depth,r=.006) {
    for(const v of [0,1])tube(key,times(width,(_,u)=>point(u,v)),r,{sides:6})
    for(const u of [0,1])tube(key,times(depth,(_,v)=>point(u,v)),r,{sides:6})
  }
  for(const name of ['left','right']) {
    const shape=fabric(name,2)
    // Perimeter folds pull the woven surface toward the centre of the welt.
    const rim=(u,v)=>lerp(shape(u,v,0),shape(u,v,1),.5)
    for(const k of [0,1]) {
      const surface=(u,v)=>{
        const edge=Math.max(abs(2*u-1),abs(2*v-1))
        const q=shape(u,v,k)
        if(edge<.87)return q
        return lerp(q,rim(u,v),.79*((edge-.87)/.13)**3)
      }
      patch('linen',39,52,surface,{flip:k===1,uv:(u,v)=>[u,1.37*v]})
    }
    hem('linen',rim,42,53,.0036)
  }
  const golden=fabric('cover'),duvet=fabric('duvet')
  patch('saffron',84,82,golden,{uv:(u,v)=>[u*1.79,v*1.65]})
  hem('saffron',golden,84,84,.004)
  patch('quilt',106,112,duvet,{uv:(u,v)=>[1.911*u,1.95*v]})
  hem('quilt',duvet,114,120,.006)
}

// Free edge of the damp towel, with two narrow woven stripes.
export function towel(g) {
  const raw=fabric('towel')
  const at=(u,v)=>{
    const [x,y,z]=raw(u,v)
    return [x,Math.max(.002,y-.0099),z]
  }
  g.patch('quilt',52,68,at,{uv:(u,v)=>[u*1.03,v*1.21],
    tint:(u,v)=>[4,6,62,64].includes(Math.round(v*68))?[.415,.534,.632]:.918})
  for(const k of [0,1]) {
    g.tube('quilt',times(53,(_,u)=>at(u,k)),.0031,{sides:6})
    g.tube('quilt',times(69,(_,v)=>at(k,v)),.0021,{sides:6})
  }
}

// Ceiling bunk above the mattress. Cabinet front faces into the room (-X).
const drumRadius=.0149/Math.tan(PI/10)
export function counterWheel(g){
  for(let i=0;i<10;i++)g.group(O,ry(tau*i/10),()=>
    face(g,'lit:counter:2.287',[0,0,drumRadius],.0298,.052,
      {uv:[.25*(i%4)+.002,Math.floor(i/4)/3+.002,.246,1/3-.004]}))
}
function timepiece(g) {
  const {box}=g
  box('enamel',[0,0,.017],[.297,.091,.046],.009)
  box('black',[0,0,.046],[.249,.068,.017],.005)
  for(const s of halves) {
    box('enamel',[s*.131,0,.062],[.039,.081,.089],.004)
    box('gunmetal',[0,.036*s,.063],[.286,.02,.093],.006)
    box('black',[s*.111,0,.083],[.011,.057,.053])
    for(const k of halves) {
      const x=s*(.0375+(k===1?.0375:0))
      box('black',[x,0,.098],[k===1?.006:.014,.056,.013])
      box('led',[.038*s,k*.009,.108],[.004,.004,.004])
    }
    screw(g,[s*.134,0,.107],.006)
  }
}
export function capsule(g) {
  const {box,group,rod}=g
  box('dark',[.327,2.491,0],[1.627,1.593,1.979],.016)
  box('teal',[.343,2.696,0],[1.621,1.151,1.998],.024)
  box('hull',[.332,1.831,0],[1.627,.268,2.003],.019)
  box('ivory',[.332,2.046,0],[1.627,.149,2.012],.012)
  box('raw',[.328,1.689,0],[1.62,.018,2.021],.006)
  group([-.495,2.465,0],ry(-PI/2),()=>{
    box('ivory',[-.482,-.181,.012],[.99,.682,.036],.013)
    box('teal',[-.482,.553,.008],[.987,.466,.025],.011)
    box('gunmetal',[-.491,-.663,.014],[.976,.262,.037],.011)
    vent(g,[-.566,-.246,.036],.402,.18,6)
    corners(g,[-.483,-.185,.037],.881,.569,.007)
    for(let i=0;i<2;i++){
      const h=.466+i*.177,y=.138+i*.573
      box('teal',[.498,y,.01],[.967,h,.041],.009)
      group([.498,y,.038],identity,()=>corners(g,O,.882,h-.075,.006))
    }
    box('dark',[.482,-.435,.023],[.958,.091,.033],.006)
    for(const x of [.108,.169,.846,.898])box('raw',[x,-.432,.046],[.022,.054,.016])
    group([.493,-.434,.041],identity,()=>timepiece(g))
  })
  // Workstation side. Change from enamel to the brushed service belt.
  group([.34,2.436,1.006],identity,()=>{
    for(let j=0;j<2;j++) {
      const h=j===0?.665:.45,y=j===0?.027:.591
      box('teal',[0,y,.006],[1.614,h,.039],.01)
      corners(g,[0,y,.027],1.523,h-.067,.009)
    }
    box('ivory',[0,-.39,.01],[1.603,.146,.034],.008)
    box('hull',[0,-.601,.017],[1.607,.254,.037],.007)
    box('rubber',[.623,-.142,.04],[.046,.121,.029],.005)
    box('led',[.623,-.101,.056],[.017,.005,.003])
    box('gunmetal',[.262,-.064,.037],[.411,.421,.022],.007)
    face(g,'print:grid',[.262,-.064,.051],.398,.409)
    corners(g,[0,-.6,.037],1.531,.196,.007)
  })
  for(const j of halves)box('under',[.291,1.675,j*.79],[1.44,.019,.047],.005)
  box('under',[-.467,1.677,0],[.026,.02,1.941],.006)
  box('dark',[.887,1.624,-.032],[.207,.107,1.853],.006)
  // Vertical bunk ladder. Its feet sit on the deck, clear of the mattress.
  for(const s of halves) {
    const x=-.307+s*.249
    rod('gunmetal',[x,0,1.166],[x,3.318,1.166],.023,{segments:18})
    for(const y of [.062,1.714,3.201]) {
      g.drum('rubber',[x,y,1.166],.028,.103,0,{segments:14})
      if(y>.1)rod('enamel',[x,y,1.016],[x,y,1.17],.021)
    }
  }
  for(let i=0;i<9;i++){
    const y=.219+.354*i
    rod('gunmetal',[-.55,y,1.166],[-.062,y,1.166],.021)
    rod('rubber',[-.503,y,1.166],[-.109,y,1.166],.0225)
  }
}
export function grille(g) {
  const {box,group,rod,tube,patch}=g
  box('dark',O,[.928,.881,.061],.017)
  for(const s of halves) {
    box('raw',[0,s*.415,.049],[.915,.04,.069],.008)
    box('raw',[s*.435,0,.049],[.041,.872,.069],.009)
  }
  g.rod('black',[0,0,.018],[0,0,.059],.403,{segments:68})
  ring(g,'enamel',[0,0,.085],.366,.406,.115,.009,76)
  for(let i=0;i<10;i++){
    const a=i*tau/10
    rod('enamel',[0,0,.148],[.39*cos(a),.39*sin(a),.148],.0052,{segments:6})
  }
  for(let i=0;i<17;i++){
    const r=.083+.0176*i
    tube('raw',times(53,(_,t)=>[r*cos(t*tau),r*sin(t*tau),.154]),.00183,{sides:4})
  }
  rod('gunmetal',[0,0,.143],[0,0,.169],.063,{segments:32})
  corners(g,[0,0,.085],.864,.824,.013,'enamel')
}
export function rotor(g) {
  for(let i=0;i<6;i++)g.group(O,rz(i*tau/6),()=>{
    g.patch('raw',11,14,(u,v)=>{
      const r=.036+.314*v
      const angle=(u-.5)*(.66-.29*v)+.53*v**1.6
      const arc=r-.048*pow(abs(2*u-1),3)*v**5
      return [arc*cos(angle),arc*sin(angle),.04*(.5-u)*(.5+v)]
    },{flip:true})
  })
  g.rod('dark',[0,0,-.026],[0,0,.024],.081,{segments:24})
}

// A single joint around the hub. Rotation keys every 45° keep shortest-arc
// quaternion interpolation continuous through a complete positive turn.
export function spin({doc,view}) {
  function push(data,type,width,range={}) {
    const bufferView=view(Buffer.from(data.buffer))
    if(type==='VEC4'&&data instanceof Uint8Array)doc.bufferViews[bufferView].target=34962
    return doc.accessors.push({bufferView,componentType:data instanceof Uint8Array?5121:5126,
      count:data.length/width,type,...range})-1
  }
  doc.nodes.push({name:'Spindle'})
  doc.scenes[0].nodes.push(1)
  doc.nodes[0].skin=0
  doc.skins=[{skeleton:1,joints:[1]}]
  for(const {attributes} of doc.meshes[0].primitives){
    const n=4*doc.accessors[attributes.POSITION].count
    attributes.JOINTS_0=push(new Uint8Array(n),'VEC4',4)
    const weights=new Uint8Array(n)
    for(let j=0;j<n;j+=4)weights[j]=255
    attributes.WEIGHTS_0=push(weights,'VEC4',4,{normalized:true})
  }
  doc.animations=['Spin','Stop'].map((name,i)=>{
    const t=times(i?2:9,(_,s)=>s)
    const frames=new Float32Array(t.map(x=>x*(i?1:.875)))
    const input=push(frames,'SCALAR',1,{min:[0],max:[frames.at(-1)]})
    const output=push(new Float32Array(t.flatMap(t=>{
      const angle=i?.14:t*PI
      return [0,0,sin(angle),cos(angle)]
    })),'VEC4',4)
    return {name,channels:[{sampler:0,target:{node:1,path:'rotation'}}],
      samplers:[{input,output,interpolation:'LINEAR'}]}
  })
}
