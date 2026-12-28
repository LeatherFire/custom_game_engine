// Original pit architecture in metres. A coarse static proxy stays under the
// seating deck or inside the race-control building. Both face the home straight.
import {rx,ry,rz} from '../interiors/geometry.mjs'
import {hash} from '../mesh-kit.mjs'
const {PI}=Math
const O=[0,0,0], sides=[-1,1]

export function tribune({group,box,rod,text}){
  group([0,-2.325,0],ry(0),()=>{
    // Raked lower bowl, two fan sections, an accessible front deck and stair.
    box('concrete',[0,.728,0],[9.2,1.495,23.99])
    box('trim',[-4.626,.788,0],[.115,1.268,23.9])
    box('line',[-4.69,1.261,0],[.01,.048,23.91])
    for(const sign of sides){
      text('white',[-4.688,.742,sign*5.7],'LUMA   /   CIRCUIT',.534,ry(-PI/2),1.18)
    }
    for(let row=0;row<10;row++){
      const x=-3.07+row*.786,y=1.477+row*.387
      box('concrete',[x,y*.5,0],[.789,y,23.909])
      for(const s of sides) {
        box('steel',[x-.388,y-.202,s*5.96],[.013,.201,10.72])
        box('line',[x-.591,y-.175,s*.024],[.379,.057,1.06])
        for(let col=0;col<17;col++){
          const z=s*(.901+col*.634)
          const color=(row===1 || row===7 || col===15)?'white':(col+Math.floor(row/2))%11<4?'amber-seat':hash(col,row)>.49?'bucket':'blue'
          box(color,[x+.038,y+.333,z],[.382,.074,.533])
          box(color,[x+.217,y+.588,z],[.079,.483,.523])
          box('steel',[x+.144,y+.162,z],[.166,.32,.092])
        }
      }
    }
    // Thin tubular rails on the decks and stair runs.
    for(const z of [-11.46,-.583,.583,11.46]){
      for(let n=0;n<=5;n++)rod('silver',[-3.194+n*1.51,1.239+n*.759,z],[-3.194+n*1.51,2.543+n*.745,z],.038,{segments:6})
      rod('silver',[-3.194,2.543,z],[4.356,6.268,z],.041,{segments:8})
    }
    for(let n=0;n<13;n++){
      const z=n*1.94-11.64
      box('steel',[-4.48,1.953,z],[.064,1.06,.057])
    }
    for(const y of [2.015,2.521])box('silver',[-4.48,y,0],[.054,.048,23.367])
    box('trim',[4.427,3.274,0],[.109,6.62,23.9])
    for(const z of [-11.75,-6,0,6,11.75]){
      box('steel',[4.323,4.521,z],[.312,9.174,.221])
      rod('steel',[4.3,7.1,z],[-5.31,8.891,z],.123,{segments:8,end:.054})
      rod('silver',[4.3,10.27,z],[4.3,8.482,z],.097,{segments:8})
      rod('silver',[4.3,10.27,z],[-3.895,8.965,z],.046,{segments:8})
      for(let j=0;j<10;j++){
        const x=4.25-j*.824
        rod('steel',[x,8.514+.042*j,z],[x-.41,7.169+.152*j,z],.045,{segments:6})
      }
    }
    group([-.2,8.822,0],rz(-.056),()=>{
      box('silver',O,[10.42,.246,23.972])
      box('blue',[-5.27,-.19,0],[.18,.556,23.987])
      box('line',[-5.371,-.391,0],[.039,.133,23.994])
      for(let i=0;i<8;i++)box('steel',[-4.7+i*1.34,-.189,0],[.089,.142,23.944])
    })
  })
}

export function tower({box,group,text,rod,drum}){
  group([0,-4.021,0],ry(0),()=>{
    box('concrete',O,[7.22,.482,12.42])
    box('charcoal',[0,3.161,0],[6.78,6.363,11.76])
    for(const s of sides){
      box('red',[0,3.101,s*5.954],[3.32,6.362,.195])
      text('white',[0,4.315,s*6.058],'01',1.827,ry(s>0?0:PI),.968)
    }
    for(let j=0;j<7;j++){
      const z=j*1.64-4.909
      box('concrete',[-3.41,1.313,z],[.154,2.706,1.53])
      box('glass',[-3.46,4.676,z],[.041,1.524,1.49])
    }
    for(const h of [2.65,6.32,9.06]){
      box('white',[-.45,h,0],[8.19,.26,12.483],.032)
      box('seal',[-.45,h-.211,0],[8.03,.144,12.311])
    }
    box('charcoal',[-.452,7.766,0],[7.842,2.62,11.858])
    for(let j=0;j<10;j++){
      const z=j*1.153-5.19
      group([-4.403,7.868,z],rz(.139),()=>{
        box('tinted',O,[.079,1.669,1.114])
        box('steel',[0,0,.56],[.1,1.683,.023])
      })
    }
    for(const s of sides)for(let i=0;i<6;i++)box('tinted',[-3.795+i*1.31,7.867,s*5.957],[1.232,1.72,.065])
    box('blue',[-4.487,6.943,0],[.085,.804,11.95])
    text('white',[-4.537,6.96,0],'RACE    CONTROL',.488,ry(-PI/2),1.3)
    for(let i=0;i<3;i++){
      const z=i*3.98-4.012
      box('silver',[.46,9.701,z],[2.108,1.12,1.923],.064)
      for(let j=0;j<8;j++)box('trim',[-.608,9.393+j*.085,z],[.036,.036,1.664])
    }
    for(const s of sides){
      rod('steel',[-2.94,9.04,s*5.652],[-2.94,14.739,s*5.652],.058,{segments:8})
      for(let j=0;j<3;j++){
        const y=13.419+j*.53
        rod('silver',[-3.454,y,s*5.652],[-2.429,y,s*5.652],.028,{segments:6})
      }
      drum('brake',[-2.94,14.796,s*5.652],.108,.129,.021)
    }
    group([-.312,11.476,0],ry(-PI/2),()=>{
      box('seal',O,[8.039,2.232,.443],.039)
      text('line',[0,.466,.225],'SECTOR  02',.595)
      text('white',[0,-.442,.225],'BRAKE  100 M',.541)
    })
  })
}

export function banner({box,text,group}){
  for(const s of sides)box('steel',[0,-.474,s*3.539],[.099,2.033,.142])
  box('seal',O,[.149,1.605,8.09],.017)
  for(const s of sides)group([s*.087,0,0],ry(s*PI/2),()=>{
    box('blue',O,[8.007,1.507,.035])
    box('line',[-3.454,0,.02],[.943,1.468,.042])
    text('seal',[-3.461,0,.043],'01',.48)
    text('white',[.47,0,.021],'LUMA SPORT',.689)
  })
}
