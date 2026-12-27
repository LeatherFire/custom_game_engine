// The mesh describes the fixture. Photometric controls live in the scene
// and can be selected independently in the editor.
import {tau,rx} from './geometry.mjs'
const {sin,cos,PI}=Math

// The datum is the bottom of the paper lantern. An open throat and fine
// split-bamboo ribs remain visible when the camera is below the lantern.
export function pendant({lathe,drum,rod,tube}) {
  const outer=[[.126,0],[.226,.021],[.332,.062],[.432,.132],[.465,.203],[.454,.271],
    [.416,.336],[.338,.414],[.233,.484],[.118,.544],[.053,.567]]
  const inner=outer.map(([r,h])=>[r-.006,h+.003]).reverse()
  lathe('flax',[0,0,0],[...outer,...inner,outer[0]],{segments:80,smooth:true,tile:.48})
  for(let i=0;i<34;i++) {
    const a=i*tau/34
    tube('dune',outer.map(([r,y])=>[(r+.001)*cos(a),y,(r+.001)*sin(a)]),.0026,{sides:5})
  }
  for(const [r,y] of outer) {
    tube('honey',Array.from({length:81},(_,i)=>[r*cos(i*tau/80),y,r*sin(i*tau/80)]),.002,{sides:5})
  }
  drum('walnut',[0,.59,0],.058,.071,.011)
  rod('ink',[0,.615,0],[0,1.171,0],.0067)
  drum('bronze',[0,1.152,0],.098,.045,.007)
}

export function standard(g,lit) {
  const {lathe,rod,drum,ball}=g
  drum('basalt',[0,.032,0],.216,.064,.013,{segments:56})
  drum('brass',[0,.068,0],.149,.012,.003)
  lathe('walnut',[0,.073,0],[[0,0],[.063,0],[.057,.035],[.022,.19],[.016,1.115],
    [.036,1.233],[0,1.233]],{segments:24})
  rod('brass',[0,1.267,0],[0,1.569,0],.017)
  ball(lit?'light':'porcelain',[0,1.491,0],[.135,.197,.135])
  const y=1.263
  lathe(lit?'silk':'flax',[0,y,0],[[.285,0],[.212,.427],[.206,.427],[.28,0],[.285,0]],{segments:92})
  for(let i=0;i<80;i++){
    const t=tau*i/80
    rod(lit?'amber':'dune',[.285*cos(t),y,.285*sin(t)],[.211*cos(t),y+.427,.211*sin(t)],.002,{segments:5})
  }
  for(const [r,h] of [[.285,0],[.211,.427]]) {
    lathe('bronze',[0,y+h,0],[[r-.003,-.002],[r+.003,-.002],[r+.003,.003],
      [r-.003,.003],[r-.003,-.002]],{segments:76})
  }
  rod('brass',[.111,1.224,0],[.111,1.514,0],.0012)
  ball('brass',[.111,1.21,0],[.018,.027,.018])
}

export function mushroom({drum,lathe,ball}) {
  drum('brass',[0,.013,0],.115,.026,.006)
  lathe('lacquer',[0,.018,0],[[0,0],[.099,0],[.099,.154],[.046,.252],[.046,.299],[0,.299]])
  drum('brass',[0,.318,0],.063,.052,.006)
  ball('light',[0,.351,0],[.19,.122,.19])
  const outer=Array.from({length:23},(_,i)=>{
    const t=i*PI/44
    return [i===22?0:.258*cos(t),.313+.233*sin(t)]
  })
  lathe('brass',[0,0,0],[[.246,.31],[.257,.31],...outer],{segments:64,smooth:true})
  lathe('amber',[0,0,0],[[0,.382],[.245,.312],[.255,.31]],{segments:64})
}

export function sconce({group,drum,rod,ball}) {
  group([0,0,.024],rx(PI/2),()=>{
    drum('brass',[0,0,0],.182,.048,.013,{segments:64})
    drum('bronze',[0,.027,0],.143,.038,.011,{segments:56})
  })
  rod('brass',[0,0,0],[0,0,.19],.034)
  ball('amber',[0,0,.198],[.225,.225,.225],{segments:44,rings:25})
  for(const y of [-.14,.14]) drum('brass',[0,y,.198],.077,.022,.007)
  for(let i=0;i<15;i++) {
    const a=tau*i/15
    rod('brass',[.117*sin(a),-.139,.198+.117*cos(a)],[.117*sin(a),.139,.198+.117*cos(a)],.0027,{segments:6})
  }
}
