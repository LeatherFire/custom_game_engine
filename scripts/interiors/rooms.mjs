// Floor, envelope, joinery and daylight openings. Fixtures, props and
// seating are independent objects so that their transforms remain editable.
import {hash} from '../mesh-kit.mjs'
import {tau} from './geometry.mjs'
import {rgb} from './surfaces.mjs'

const {sin,cos,PI,min,max,floor}=Math

function parquet(g,stock,width,back,front,plank) {
  const count=Math.ceil(width/plank),span=width/count
  g.box('smoked',[0,-.118,(front+back)/2],[width,.172,front-back])
  for(let i=0;i<count;i++){
    let z=back,j=0
    const x=-width/2+span*(i+.5)
    while(z<front-.001){
      const h=hash(i,j)
      let l=min(front-z,j===0?.61+(i%3)*.77:1.91+.55*h)
      if(front-z-l<.4)l=front-z
      g.box(stock,[x,-.017,z+l/2],[span-.0015,.034,l-.002],.002,
        {tint:.7+.3*hash(i+713,j++),grain:2})
      z+=l
    }
  }
}

// An extruded vault surround. 'base' is the elevation of the spring line.
// The geometry is open all the way through, with a narrow bevel on the face.
function arch(g,key,x,z,base,r,border,depth) {
  const {patch,box}=g
  const sections=[[r,-depth],[r,0],[r+.013,.013],[r+border-.012,.013],[r+border,0],
    [r+border,-depth],[r,-depth]]
  for(let j=1;j<sections.length;j++){
    const [a,b]=sections[j-1],[c,d]=sections[j]
    patch(key,54,1,(u,v)=>{
      const t=u*PI,h=a+(c-a)*v
      return [x+h*cos(t),base+h*sin(t),z+b+(d-b)*v]
    },{flip:true,uv:(u,v,p)=>[p[0]+p[2],p[1]+p[2]]})
  }
  for(const sign of [-1,1])
    box(key,[x+sign*(r+border/2),base/2,z-depth/2+.0065],[border,base+.008,depth+.013],.01)
}

function frame(g,x,y,z,w,h,key) {
  g.box('ash',[x,y,z],[w,h,.042],.008)
  g.box(key,[x,y,z+.029],[w-.066,h-.066,.024],0,{fit:true})
  for(const s of [-1,1]) {
    g.box('walnut',[x+s*(w/2-.011),y,z+.027],[.024,h,.049],.004)
    g.box('walnut',[x,y+s*(h/2-.011),z+.027],[w,.024,.049],.004)
  }
}
export function canvas(g,key='art') {frame(g,0,0,0,2.17,1.392,key)}

// Full-height drapes with varying gathers, a lower hem and a stitched edge.
export function drape(g) {
  const curve=(u,v)=>{
    const a=(7*u+.035*sin(2*tau*u)+.047*sin(v*PI*1.3+3*u))*tau
    const x=(.083+.034*(1-v))*cos(a)+.027*cos(2*a-.43)+.033*sin(3*v+2*u)
    const y=.027+v*3.145+.009*(1-v)*cos(a*1.7)
    const z=(u-.5)*(1.135-.279*v)+.032*(1-v)*sin(tau*v*1.25)
    return [x,y,z]
  }
  for(const flip of [true,false]) g.patch('flax',140,25,curve,{flip,
    uv:(u,v)=>[u*5.9,v*7.7],tint:(u,v)=>.73+.23*max(0,cos(7*u*tau))+.04*v})
  for(const v of [.014,.021,.954,.963])
    g.tube('thread',Array.from({length:141},(_,i)=>curve(i/140,v)),.003,{sides:5})
}

export function loft(g) {
  const {box}=g
  parquet(g,'aspen',8.36,-3.45,6.1,.214)
  box('plaster',[0,3.447,1.26],[8.5,.21,9.49],.01)
  box('plaster',[0,1.66,-3.41],[8.47,3.425,.28],.016)
  box('plaster',[0,1.66,6.01],[8.47,3.41,.21])
  box('plaster',[4.142,1.66,1.41],[.23,3.41,9.384])
  // Area on the left is open to the garden. Slender sliding panels
  // occupy the ends of the opening. The centre admits unfiltered sun.
  box('plaster',[-4.074,3.202,1.37],[.28,.311,9.34])
  box('plaster',[-4.074,1.661,4.756],[.28,3.35,2.58])
  for(const x of [-4.146,-4.04,-3.94]) {
    box('gunmetal',[x,.009,.078],[.033,.021,6.83],.005)
    box('ink',[x,3.027,.078],[.053,.082,6.83],.006)
  }
  for(const z of [-3.18,-1.55,.073,1.711,3.364]){
    box('ink',[-4.005,1.511,z],[.116,3.032,.053],.007)
    box('bronze',[-3.943,1.511,z+.017],[.01,3.032,.012],.002)
  }
  box('ink',[-4.005,2.627,.078],[.096,.052,6.68],.008)
  box('ink',[-3.729,3.249,.12],[.064,.173,6.726],.014)
  // Wall reveal and fluted transition to a shallow stone niche.
  box('honey',[0,.054,-3.235],[8.08,.109,.072],.009)
  box('walnut',[2.665,1.661,-3.137],[2.803,3.343,.235],.012)
  for(let i=0;i<35;i++) {
    const x=1.312+i*.0793
    box('teak',[x,1.663,-2.991],[.051,3.335,.089],.005,{tint:.77+.23*hash(i,52)})
  }
  arch(g,'stone',2.519,-2.66,1.94,.898,.129,.307)
  box('stone',[2.52,.188,-2.801],[1.791,.375,.342],.014)
  box('pale',[2.52,.406,-2.741],[1.847,.065,.437],.015)
  for(const y of [1.074,1.691]){
    box('walnut',[2.52,y,-2.771],[1.833,.049,.393],.007)
    box('brass',[2.52,y-.02,-2.571],[1.824,.012,.009])
  }
  for(let i=0;i<9;i++) {
    const z=-3.04+i*.903
    box('honey',[0,3.303,z],[8.04,.071,.041],.005)
  }
  box('smoked',[0,3.298,-3.22],[8.03,.087,.123],.003)
  // Recessed return along the right wall.
  box('basalt',[3.853,.264,.68],[.388,.528,6.84],.009)
  box('stone',[3.824,.579,.68],[.49,.118,6.872],.01)
  for(let i=0;i<6;i++) box('marl',[3.965,1.969,-2.08+i*1.12],[.139,2.666,1.114],.003)

  // Planting shelf beyond the terrace parapet.
  box('sage',[-27.02,-4.168,-3.2],[38,.4,52])
  box('plaster',[-7.75,-.217,.7],[7.58,.26,12.2])
  for(let j=0;j<6;j++) for(let i=0;i<9;i++)
    box('stone',[-4.593-j*1.102,-.081,-4.343+i*1.187],[1.094,.112,1.177],.005,{tint:.8+.2*hash(i+29,j)})
  box('stone',[-6.093,.227,-3.342],[4.245,.49,.967],.021)
  box('plaster',[-8.626,.403,.41],[.209,.87,10.866],.011)
  box('plaster',[-6.528,1.07,-5.041],[5.228,2.22,.28],.014)
  for(let i=0;i<9;i++) {
    const z=-4.22+i*.97
    box('honey',[-5.11,3.335,z],[2.318,.196,.095],.006)
  }
}

function recordRow(g,p,length,seed,albums=false) {
  const colors=['a64428','dfae69','39494a','336865','c16c3e','9b6c48','d5ceac','564434',
    '272624','1c2a32','6e3833','8a9280','b29c76','2b3734','5b4036']
  let x=-length/2
  for(let i=0;x<length/2-.06;i++){
    const tone=hash(seed,i),tint=rgb(colors[floor(tone*colors.length)])
    const width=albums?.019+hash(i,seed+33)*.022:.031+hash(i,seed+3)*.042
    const h=albums?.309+.012*hash(42+seed,i):.217+.096*hash(33+seed,i)
    const d=albums?.308:.186+.048*hash(i,seed)
    const f=.006+.03*hash(17+i,seed+15)
    const mid=p[0]+x+width/2
    g.box('binding',[mid,p[1]+h/2,p[2]+f-d/2],[width-.002,h,d],.003,{tint})
    if(tone>.58){
      for(const y of [.152,.824])
        g.box('brass',[mid,p[1]+y*h,p[2]+f+.0007],[width-.006,.0034,.0014])
    }
    if(!albums && tone<.68) {
      const w=width*.65
      g.box('binding',[mid,p[1]+h*.64,p[2]+f+.001],[w,.048,.0015],0,{tint:rgb(tone<.32?'dbc684':'212223')})
      for(let j=0;j<4;j++) g.box('brass',[mid,p[1]+h*.622+j*.004,p[2]+f+.002],[w*.7,.0018,.001])
    }
    x+=width
  }
}
export function volumes(g) {recordRow(g,[0,0,0],.681,54)}
export function records(g) {recordRow(g,[0,0,0],.732,34,true)}

export function library(g) {
  const {box}=g
  parquet(g,'walnut',7.374,-3.522,4.78,.177)
  box('sage',[0,1.656,-3.42],[7.302,3.46,.216],.007)
  box('sage',[0,1.656,4.654],[7.302,3.46,.22],.007)
  box('smoked',[0,3.384,.597],[7.446,.16,8.373])
  for(let i=0;i<32;i++){
    box('walnut',[0,3.29,-3.407+i*.262],[7.313,.054,.255],.005,{tint:.74+.26*hash(i,56)})
  }
  for(const s of [-1,1]) {
    box('sage',[s*3.619,1.66,.544],[.188,3.44,8.21],.006)
    box('teak',[s*3.491,.398,.554],[.099,.801,8.142],.014)
    for(let i=0;i<15;i++) {
      const z=-3.049+i*.511
      box('walnut',[s*3.405,.386,z],[.09,.668,.482],.013)
      box('sage',[s*3.351,.386,z],[.034,.546,.366],.004)
    }
    box('brass',[s*3.391,.809,.568],[.207,.016,8.118])
    box('smoked',[s*3.398,.852,.568],[.238,.073,8.118],.015)
    box('teak',[s*3.44,3.138,.571],[.242,.273,8.14],.018)
    box('brass',[s*3.34,2.991,.571],[.073,.031,8.124],.005)
    for(let i=0;i<4;i++) box('walnut',[s*3.452,1.929,-2.304+i*1.987],[.151,2.11,.08],.014)
  }
  for(const [x,z] of [[.048,-1.071],[-.032,1.878],[.783,1.376]]) {
    const h=z<0?3.137:z>1.6?3.04:2.554
    g.rod('gunmetal',[x,h+.053,z],[x,3.29,z],.008)
    g.drum('gunmetal',[x,h+.071,z],.067,.137,.01)
    g.drum('light',[x,h,z],.048,.008)
  }
  // Sunken band and continuous acoustic millwork behind the listening seat.
  for(let i=0;i<39;i++) {
    const x=(i-19)*.09
    box('walnut',[x,1.679,-3.242],[.063,3.32,.131],.007,{tint:.67+.33*hash(i,189)})
  }
  box('sage',[0,1.66,-3.143],[3.245,3.32,.104],.008)
  arch(g,'teak',0,-2.983,1.616,1.382,.185,.243)
  arch(g,'brass',0,-2.964,1.616,1.383,.017,.031)
  for(const y of [.062,3.157]) box('walnut',[0,y,-3.03],[7.22,.121,.352],.018)
}

// One case can be placed on either side of the stereo or used on its own.
export function bookcase(g) {
  const {box}=g
  box('smoked',[0,1.587,-.209],[1.592,3.174,.052],.003)
  for(const s of [-1,1]) {
    box('teak',[s*.757,1.588,0],[.093,3.176,.518],.008)
    box('brass',[s*.762,1.612,.261],[.011,3.134,.01],.002)
  }
  for(let k=0;k<2;k++) {
    const x=(k-.5)*.701
    box('walnut',[x,.361,0],[.697,.707,.487],.012)
    box('rosewood',[x,.374,.241],[.604,.597,.035],.009)
    box('brass',[x,.622,.27],[.19,.014,.059],.004)
  }
  for(let i=0;i<=5;i++) {
    const y=.718+i*.487
    box('teak',[0,y,.006],[1.52,.052,.534],.006)
    if(i) box('amber',[0,y-.028,.161],[1.388,.011,.026],.004)
  }
  for(const [i,width,shift] of [[0,1.343,0],[1,.701,-.337],[2,.951,.186],[3,1.136,-.09],[4,.61,.381]]) {
    recordRow(g,[shift,.744+i*.487,.172],width,27+i*528,i===0||i===3)
  }
}
