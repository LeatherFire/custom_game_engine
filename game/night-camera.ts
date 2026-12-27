import type { Scene, Vec3, Frame } from '../ts/engine'

export const views = [
  { position: [-2.947, 1.482, 3.814], target: [-0.106, 1.252, 0.378], fov: 54.71 },
  { position: [-0.636, 1.178, 0.981], target: [2.509, 1.054, -0.196], fov: 63.87 },
  { position: [-1.019, 1.194, 3.932], target: [-0.677, 1.184, -0.211], fov: 45.3 },
  { position: [-2.668, 2.762, 3.925], target: [-0.221, 0.954, 0.979], fov: 54.44 },
] as const

interface Shot { position: Vec3; target: Vec3; fov: number; focusDistance?:number; fStop?:number }
type Point = [number,number]
type Optics = {aperture:number; from:Vec3; to:Vec3}
type Take = [number,Shot,Shot,Optics?]
const lens = (position: Vec3, target: Vec3, fov: number): Shot => ({position, target, fov})

// A camera move per shot. Interpolate the lens and the point of interest
// independently. Times are seconds of simulation, independent of frame rate.
const takes: Take[] = [
  [5, lens([-2.83,1.501,4.086],[-.315,1.276,.341],45.7), views[0]],
  [4, lens([-1.776,1.37,-1.896],[-.806,1.435,-3.493],51),
      lens([-1.297,1.506,-1.972],[-.991,1.606,-3.408],42),
      {aperture:2.8,from:[-.978,1.617,-3.338],to:[-.921,1.64,-3.389]}],
  [4, lens([-.488,.791,1.538],[-1.512,.542,1.268],37),
      lens([-.565,.844,.925],[-1.531,.596,.796],35),
      {aperture:1.81,from:[-1.409,.49,1.408],to:[-1.687,.569,.722]}],
  [4, lens([-.457,1.147,1.459],[2.386,1.093,-.343],54),views[1]],
  [3, lens([1.542,1.229,.494],[2.354,1.207,.148],54),
      lens([1.604,1.273,.321],[2.343,1.19,.21],48),
      {aperture:2.49,from:[2.259,1.019,.71],to:[2.346,1.179,.171]}],
  [4, lens([1.686,1.24,2.905],[2.531,1.267,1.623],51.3),
      lens([2.115,1.604,2.761],[2.529,1.658,1.649],46.7),
      {aperture:1.97,from:[2.473,1.205,1.748],to:[2.491,1.621,1.72]}],
  [4, lens([-.245,.758,-.394],[1.302,.678,-2.143],43.5),
      lens([-.463,1.358,-.491],[1.35,.841,-2.076],52.1),
      {aperture:1.57,from:[.541,.588,-1.714],to:[2.016,.663,-2.044]}],
  [3, lens([.275,1.793,-1.224],[.832,2.062,-1.697],32.2),
      lens([-.163,2.064,-1.692],[.86,2.748,-2.741],36.25),
      {aperture:2.218,from:[.81,2.033,-1.606],to:[.872,2.759,-2.568]}],
  [4, views[3],lens([-2.166,2.81,3.725],[-.347,1.096,1.219],49)],
  [4, lens([-.153,1.363,3.538],[-.913,1.41,-1.717],46), views[2]],
  [4, lens([3.975,1.537,3.112],[-1.562,1.401,2.438],58.61),
      lens([1.863,1.542,3.652],[-1.581,1.325,1.247],62.6)],
  [5, lens([-2.398,1.436,3.741],[.355,1.326,.461],51.8), views[0]],
]
export const duration = takes.reduce((sum,[seconds])=>sum+seconds,0)
const clamp = (k:number,lo:number,hi:number) => Math.max(lo,Math.min(hi,k))
function footage(time:number): Shot {
  for (const [seconds,a,b,optics] of takes) {
    if (time >= seconds) { time -= seconds; continue }
    const t = time/seconds
    // Non-zero lead-in and lead-out speed keeps the dolly moving through a cut.
    const x = t*(.41+.59*t*(3-2*t))
    const blend = (a:number,b:number) => a+x*(b-a)
    const slide = (a:Vec3,b:Vec3):Vec3 => [blend(a[0],b[0]),blend(a[1],b[1]),blend(a[2],b[2])]
    const shot=lens(slide(a.position,b.position),slide(a.target,b.target),blend(a.fov,b.fov))
    if(optics) {
      // The lens uses axial depth. Match two marks in space even as the
      // camera moves, then ease the pull in dioptres during the middle.
      const [x,y,z]=shot.position
      const [u,v,w]=shot.target
      const du=u-x,dv=v-y,dw=w-z,len=Math.hypot(du,dv,dw)
      const depth=([i,j,k]:Vec3)=>Math.max(.1,((i-x)*du+(j-y)*dv+(k-z)*dw)/len)
      const p=clamp((t-.186)/.584,0,1), pull=p*p*(3-2*p)
      shot.focusDistance=1/((1-pull)/depth(optics.from)+pull/depth(optics.to))
      shot.fStop=optics.aperture
    }
    return shot
  }
  return views[0]
}

// The visitor has a 19 cm horizontal radius. Fixed furniture is modelled
// with footprints and circles. There are no invisible rendered blockers.
const walls = [
  [2.64,-3.59,8.56,1.216], [2.63,1.189,3.287,1.985],[-3.199,2.568,-2.856,2.899],
  [-3.19,-3.49,-2.184,-2.48], // locker
  [-3.2,-.123,-2.207,2.575], [-1.941,.372,-.974,2.294],
  [-.172,-3.48,2.695,-1.161], [.813,-1.214,1.482,-.881],
  [1.834,-.725,2.677,1.073], [2.147,1.198,3.156,1.927],
  [2.759,1.958,3.218,2.431], [-1.375,4.108,.516,4.453],[-3.202,3.885,-1.455,4.423],
  [.882,3.763,2.354,4.34],[4.139,4.226,5.538,4.44],
  [6.49,1.178,8.56,2.143], [6.49,3.396,8.56,4.5],
] as const
const round = [[-.822,-1.59,.493],[1.356,-.172,.443]] as const
const radius=.19
export function canStand(x:number,z:number,open:boolean) {
  const margin=radius-1e-7
  if(x< -3.161+margin||x>(open?8.077:6.532)-margin||z< -3.276+margin||z>4.325-margin)return false
  for(const [l,b,r,t] of walls) {
    const dx=x-clamp(x,l,r),dz=z-clamp(z,b,t)
    if(dx*dx+dz*dz<margin*margin)return false
  }
  for(const [cx,cz,w] of round) {
    if((x-cx)**2+(z-cz)**2<(w+margin)**2)return false
  }
  return true
}
function project(x:number,z:number,open:boolean):Point {
  // Project out of rounded rectangles. Recover from an arbitrary preset
  // inside a footprint by resolving against its nearest face first.
  for(let pass=0;pass<4;pass++) {
    const lastX=x,lastZ=z
    x=clamp(x,-3.161+radius,(open?8.077:6.532)-radius)
    z=clamp(z,-3.276+radius,4.325-radius)
    for (const [l,b,r,t] of walls) {
      if(x<=l-radius||x>=r+radius||z<=b-radius||z>=t+radius)continue
      const dx=x-clamp(x,l,r), dz=z-clamp(z,b,t), d=Math.hypot(dx,dz)
      if(!d) {
        const depth=Math.min(x-l,r-x,z-b,t-z)
        if(depth===x-l)x=l-radius
        else if(depth===r-x)x=r+radius
        else if(depth===z-b)z=b-radius
        else z=t+radius
      } else if(d<radius) {
        x+=dx*(radius/d-1)
        z+=dz*(radius/d-1)
      }
    }
    for(const [cx,cz,r] of round) {
      const d=Math.hypot(x-cx,z-cz)
      if(!d)x+=radius+r
      else if(d<radius+r){
        x=cx+(x-cx)*(radius+r)/d
        z=cz+(z-cz)*(radius+r)/d
      }
    }
    if(lastX===x&&lastZ===z)break
  }
  return [x,z]
}

// A cinematic lens can be over a bed or in a narrow gap between objects.
// Only on takeover, search for a nearby clear spot if projections disagree.
// A normal step is never allowed to teleport out through the opposite wall.
export function stand(x:number,z:number,open:boolean,previous?:Point):Point {
  if(canStand(x,z,open))return [x,z]
  const [px,pz]=project(x,z,open)
  if(canStand(px,pz,open)&&(!previous||Math.hypot(px-previous[0],pz-previous[1])<.031))return [px,pz]
  if(previous)return previous
  for(let ring=1;ring<=64;ring++)for(let i=0;i<32;i++){
    const a=i*Math.PI/16
    const sx=x+ring*.047*Math.cos(a),sz=z+ring*.047*Math.sin(a)
    if(canStand(sx,sz,open))return [sx,sz]
  }
  // Centre aisle. All authored shots have clear floor within a metre.
  return [.14,.62]
}

export function cameraRig(scene:Scene, initial:number, step:(side:boolean)=>void) {
  let shot: Shot=views[initial]??footage(0)
  let time=initial===4?0:-1
  let seated=false, walking=false, y=0, pitch=0, yaw=0, distance=0, sway=0
  function show(camera:Shot) {
    shot=camera
    scene.camera({...shot,controls:'manual', look:'natural', exposureEV: -.17})
  }
  function select(index:number) {
    seated=walking=false
    time=index===4?0:-1
    show(views[index]??footage(0))
  }
  function stop() {
    time=-1
    if(shot.fStop)show(lens(shot.position,shot.target,shot.fov))
  }
  function sit() {
    time=-1
    walking=false
    seated=!seated
    show(seated?lens([-.898,1.173,-1.703],[1.501,1.071,.949],63):
      lens([-.562,1.537,-.745],[1.674,1.2,.244],61))
    return seated
  }
  show(shot)
  function update({dt,input}:Frame, open:boolean) {
    const move=input.move // Claim WASD before the first input event.
    const moving=!!(move.x||move.y)
    const active=moving||input.axis||input.orbitX||input.orbitY||input.zoom
    if(active)stop()
    if(time>=0) {
      if(dt>0) {
        time+=dt
        if(time>=duration)time=-1
        show(time<0?views[0]:footage(time))
      }
      return
    }
    if(!active&&!walking)return
    let [x,,z]=shot.position
    const [tx,ty,tz]=shot.target
    if(!walking) {
      const h=shot.position[1]
      yaw=Math.atan2(tx-x,z-tz)
      pitch=Math.atan2(ty-h,Math.hypot(tx-x,tz-z))
      y=h
      distance=sway=0
    }
    yaw+=input.orbitX*.0041+input.axis*1.59
    pitch=clamp(pitch-input.orbitY*.0041,-1.448,1.444)
    const fov=clamp(shot.fov*Math.exp(input.zoom*.001),23,78)
    const a=Math.sin(yaw), b=Math.cos(yaw)
    const speed=1.74
    const stride=speed*Math.min(.115,dt)
    const dx=(move.x*b-move.y*a)*stride, dz=(move.x*a+move.y*b)*stride
    let traveled=0
    if(moving) {
      if(!walking) {
        if(seated) {
          x=-.562
          z=-.745
          seated=false
        }
        ;[x,z]=stand(x,z,open)
        walking=true
      }
      // At most 3 cm per sweep, including during a long frame.
      const count=Math.max(1,Math.ceil(stride/.03))
      for(let i=0;i<count;i++) {
        const [nx,nz]=stand(x+dx/count,z+dz/count,open,[x,z])
        traveled+=Math.hypot(nx-x,nz-z)
        x=nx; z=nz
      }
    }
    if(walking) {
      const k=1-Math.exp(-dt*12)
      const height=1.527-.065*clamp(Math.max(z-2.742,x-2.545)*5.67,0,1)
      const before=Math.floor(distance/.693)
      distance+=traveled
      if(Math.floor(distance/.693)>before)step(before%2===0)
      const motion=traveled>.00001?.0095*Math.sin(distance/.693*2*Math.PI):0
      sway+=k*(motion-sway)
      y+=k*(height-y)
      if(!active&&Math.abs(y-height)<.0001&&Math.abs(sway)<.0001)return
    }
    const w=Math.cos(pitch), eye=y+sway
    show(lens([x,eye,z],[x+a*w,eye+Math.sin(pitch),z-b*w],fov))
  }
  return {select, update, stop, sit, get x(){return shot.position[0]}, get time(){return time}}
}
