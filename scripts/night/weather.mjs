import {hash,ry,rz,rx,face,halves,add,times,tau,O} from './craft.mjs'
const {PI,cos,sin}=Math

// A street behind the siding, towers on three blocks and a distant horizon.
// Movement at the sill gives a different parallax for each depth.
export function district(g) {
  const {box,rod,group}=g
  box('fog',[0,2,-184],[355,287,1])
  box('fog',[0,81,-91],[337,1,181])
  box('mist',[0,-41,-91],[337,1,181])
  for(const s of halves)box('fog',[s*122,1,-90],[1,167,181])
  let id=0
  function tower(x,z,w,top,yaw,style,depth) {
    const i=id++,d=w*(.69+.46*hash(i,4))
    const power=[.65,3.225,4.788,6.661][depth]
    const key='lit:metropolis:'+power
    const h=top+39
    group([x,top-h/2,z],ry(yaw),()=>{
      box('coal',O,[w,h,d])
      for(let k=0;k<4;k++) {
        const a=k%2===0?w:d,front=k%2===0?d:w
        const panel=(style+(k===2||k===1?1:0))%6
        const v0=hash(i,51)+.11*k
        const rows=[36,50,29,33,44,57][panel]
        const step=1.37+hash(i,64)*.374
        group(O,ry(PI*k/2),()=>{
          face(g,key,[0,0,front/2+.013],a,h,{uv:[(panel+.012)/6,v0,.976/6,h/(rows*step)]})
          if(k===2)return
          for(const s of halves)box('coal',[s*(a/2-.074),0,front/2],[.152,h,.246])
          if((i%7===0||i===32||i===34||i===35)&&k===0){
            const offset=.5*a-.33
            box('cityblue',[offset,0,front/2+.202],[.082,h-.5,.124])
            box('cityblue',[offset-.32,0,front/2+.19],[.039,h-.5,.116])
          }
          for(let j=0;j<5;j++) {
            const level=(.48-j*.2-.15*hash(j,i))*h
            box('coal',[0,level,front/2+.125],[a,.135,.28])
            if(hash(i+12,j)>.773)box(i%5===1?'cityred':'ice',
              [(hash(i,j+51)-.5)*a*.37,level+.22,front/2+.299],[a*.6,.074,.027])
          }
          if(k||i%4!==0)return
          for(let j=0;j<4;j++)box('hull',[(j-2)*a*.212,0,front/2+.216],[.105,h,.085])
        })
      }
      box('enamel',[0,h/2+.81,0],[w*.794,1.62,d*.61])
      box('coal',[0,h/2+1.928,.11],[w*.381,.79,d*.41])
      if(i%3===1)box('ice',[0,h*.5-.15,d*.5+.2],[w-.03,.156,.083])
      for(let k=0;k<4;k++){
        const a=[w*(hash(i,k+77)-.5)*.72,h/2,d*(hash(i,k+67)-.5)*.791]
        const b=add(a,[0,1.97+5.92*hash(i,k),0])
        rod('gunmetal',a,b,.051,{segments:5})
        if(k<2)box('cityred',b,[.19,.27,.19])
      }
    })
  }
  for(let i=-8;i<=9;i++)tower(i*13.7+2,-154+10*hash(i,176),11+2*hash(i,65),19+hash(i,11)*41,.26*sin(i*1.8),Math.abs(i*7+1)%6,3)
  for(let i=-6;i<=7;i++)tower(i*14.4-2,-96+4*hash(i,4),7+3.03*hash(i,34),2.7+hash(i,17)*34,-.6+hash(i,43),(i+6)%6,2)
  // Hand-set gaps at station scale, with a vertical service chase on the east.
  tower(-10.39,-61.86,5.96,17.16,.32,5,1)
  tower(2.98,-73.5,6.88,23.21,-.274,1,1)
  tower(17.626,-63.1,8.17,12.31,-.325,3,1)
  tower(-22.62,-58.32,9.21,7.15,.28,2,1)
  tower(29.65,-69.17,8.69,24.158,-.56,2,1)
  for(const s of halves) {
    tower(20.783*s,-29.962,9.38,17,.488*s,s>0?1:0,0)
    tower(14.38*s,-11.983,8.728,23,.336*s,3,0)
  }
  for(let j=0;j<2;j++) {
    const y=-.761-2.133*j,z=-13.453-10.369*j
    box('tile',[0,y,z],[61,.136,1.58])
    box('gunmetal',[0,y-.143,z+.619],[61,.148,.344])
    box('trace',[0,y-.161,z+.794],[61,.019,.026])
    box('raw',[0,y+.103,z-.782],[61,.027,.106])
    box('trace',[0,y+.154,z-.801],[61,.012,.036])
    for(let i=-6;i<=6;i++) {
      const x=i*4.874+.73*j
      box('gunmetal',[x,y-.156,z+.806],[.126,.158,.043])
      box(i%3?'mist':'curb',[x+.811,y+.069,z+.592],[1.168,.01,.047])
      if((i+j+1)%3!==0)continue
      box('gunmetal',[x,y-11.065,z-.194],[.273,21.975,.221])
      for(const s of halves)rod('gunmetal',[x,y-1.615,z-.157],[x+s*1.801,y-.118,z+.32],.054,{segments:6})
    }
    for(let i=-12;i<=12;i++){
      box('raw',[i*2.58,y+.028,z+.81],[.063,.261,.084])
      box(i%5===0?'cityred':'curb',[i*2.58,y+.136,z+.865],[.053,.046,.044])
    }
  }
}
export function cab(g) {
  const {box,group}=g
  box('gunmetal',[0,.169,0],[1.307,.214,.551],.085,{steps:3})
  box('teal',[-.011,.245,0],[1.278,.112,.532],.051)
  box('screen',[-.079,.312,0],[.833,.253,.458],.101)
  box('teal',[-.091,.438,0],[.598,.041,.38],.02)
  box('trace',[-.111,.453,0],[.087,.021,.112],.01)
  for(const s of halves) {
    for(let j=0;j<2;j++)group([.081-.334*j,.358,.224*s],ry(s<0?PI:0),()=>{
      box('trace',O,[.281,.077,.016],.006)
      box('dark',[.069,-.018,.006],[.039,.051,.013],.006)
    })
    for(const x of [-.414,.418]) {
      g.rod('rubber',[x,.113,.183*s],[x,.113,.283*s],.113,{segments:16})
      g.rod('steel',[x,.113,.282*s],[x,.113,.288*s],.076,{segments:16})
      g.rod('coal',[x,.113,.288*s],[x,.113,.289*s],.056,{segments:12})
    }
    box('traffic',[.618,.224,.217*s],[.072,.036,.104],.011)
    box('brake',[-.619,.239,.199*s],[.086,.049,.107],.009)
    box('curb',[.446,.261,.259*s],[.058,.014,.016])
  }
  box('cityblue',[0,.071,0],[.629,.011,.517])
}

export function rain(g) {
  // One continuous sheet of falling streaks, repeated along its fall vector.
  for(let i=0;i<480;i++) {
    const x=hash(i,22)*10-5,y=hash(i,46)*4.4,z=-.228-hash(i,69)*4.456,h=.027+.142*hash(i,78)**3
    g.patch('rainfall',1,1,(u,v)=>[x+.005*u-.095*v*h,y+v*h,z])
  }
}
export function trickle({patch}) {
  // Droplets slide on the room side of the pane. A rounded, optically
  // transmissive head and a thin tail catch different parts of the sky.
  for(let i=0;i<22;i++) {
    const x=hash(275,i)*2.68-1.34,y=hash(83,i)*2.87
    const r=.0017+.0036*hash(i,261),h=.016+.104*hash(9,i)**1.4
    const shift=t=>.0016*sin(7*t+i)+.00086*sin(14.2*t+13*i)
    patch('bead',7,7,(u,v)=>{
      const a=PI*(u-.5),b=PI*(v-.5),broad=r*cos(.965*b)*(1-.33*v)
      return [x+shift(v*.143)+broad*sin(a),y+1.87*r*sin(b),.8*broad*cos(a)]
    })
    patch('drop',2,9,(u,v)=>[x+shift(v)+r*(.83-.7*v)*(u-.5),
      y+r+v*h,.00068*sin(PI*u)])
  }
}
