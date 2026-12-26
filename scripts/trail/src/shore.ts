import type { Scene, Vec3, Surface } from 'luma'
import { banks } from './banks'

const level = .88
const at = (x: number, z: number, height = 0): Vec3 => [x, level + height, z]
export const starts = [at(0,25), at(0,17), at(-8,5), at(2,-4)]
export const stations = [[1.42,16],[-9.42,4],[3.42,-6]] as const

export function shore(scene: Scene) {
  scene.sun({ direction: [-.33,.29,-1], intensity: 1.14 })
  scene.model('assets/nature/lakebed.glb')
  for (const [name,x,y,z,size,yaw] of banks) {
    scene.model('assets/nature/'+name+'.glb', { position:[x,y,z], size, yaw })
  }

  const solid = (position: Vec3, size: Vec3, color: Surface['color'] = '#62412d') =>
    scene.box({ position, size, color, body:'fixed', roughness:.72 })

  // Alt taşıyıcılar çarpışma yüzeyidir. Hafif yuvarlatılmış tahtalar yalnız çizime aittir.
  const tiles = new Map<string, [number, number, boolean]>()
  function jetty(x: number, z: number, width: number, depth: number) {
    solid(at(x + width/2, z + depth/2,-.135), [width,.27,depth], '#422c21')
    for(let a=x+1; a<x+width; a+=2) for(let b=z+1; b<z+depth; b+=2) {
      tiles.set(a+','+b, [a,b,width>depth])
    }
  }
  jetty(-2,14,4,14)
  jetty(-6,14,4,4)
  jetty(-10,2,4,16)
  jetty(-6,2,6,4)
  jetty(0,-8,4,14)
  for (const [x,z,sideways] of tiles.values()) {
    scene.model('assets/trail/cedar.glb', { position:at(x,z,.006), yaw:sideways ? Math.PI/2 : 0 })
    for (const [a,b] of [[1,0],[-1,0],[0,1],[0,-1]] as const) {
      if (tiles.has((x+2*a)+','+(z+2*b))) continue
      const xp = x + .924*a, zp = z + .924*b
      solid(at(xp,zp,.139), a ? [.148,.278,2] : [2,.278,.148])
      scene.model('assets/trail/rail.glb', {position:at(xp,zp),yaw:a ? Math.PI/2 : 0})
    }
  }

  const marks = stations.map(([x,z],i) => {
    const name = ['pine','wave','sun'][i]
    solid(at(x,z,.11),[.6,.22,.55], '#284044')
    solid(at(x,z,.395),[.13,.38,.13])
    return scene.model('assets/trail/'+name+'-mark.glb',{position:at(x,z),yaw:x<0 ? .25 : -.25})
  })
  // Nöbetçi ahşap bankın ucunda. Selam ve oyuncunun mesafeye bağlı yürüyüşü bağımsız.
  solid(at(.86,-6.94,.21),[1.17,.42,.53], '#815437')
  const guide=scene.model('assets/animation/walker.glb',{position:at(.88,-6.44),yaw:.28})
  const greeting=guide.animator({
    initial:'watch', states:{ watch:'Idle', salute:'Wave' },
    transitions:[
      { from:'watch',to:'salute',when:{interacting:true},fade:.16 },
      { from:'salute',to:'watch',when:{interacting:false},fade:.24 },
    ],
  })
  scene.sound('water.wav',{loop:true})
  scene.sound('wind.wav',{loop:true})
  return {marks,greeting}
}
