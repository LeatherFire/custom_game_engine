// Dosya ve dönüşümler korunur. Yalnız deney kamerası modelin metre cinsinden
// sınırlarına göre uzaklaşır. Oyunun model API'sinde değişiklik yoktur.
import {createScene, type Vec3} from '../../ts/engine'

export function packet(path:string, bounds?:[Vec3,Vec3]) {
  const [lo,hi] = bounds ?? [[-1,-1,-1],[1,1,1]]
  const target: Vec3 = [(lo[0]+hi[0])/2,(lo[1]+hi[1])/2,(lo[2]+hi[2])/2]
  const x=(hi[0]-lo[0])/2,y=(hi[1]-lo[1])/2,z=(hi[2]-lo[2])/2
  const yaw=0.28, pitch=0.21
  const ca=Math.cos(yaw),sa=Math.sin(yaw),cb=Math.cos(pitch),sb=Math.sin(pitch)
  const depth=sa*x+ca*z, width=ca*x+sa*z, height=cb*y+sb*depth
  const d=cb*depth+sb*y+Math.max(0.06,1.08*Math.max(width/1.5,height)/Math.tan(Math.PI/8))
  return createScene(scene=>{
    scene.model(path)
    scene.camera({target,position:[target[0]+d*sa*cb,target[1]+d*sb,target[2]+d*ca*cb],fov:45})
  },'{}')(Math.fround(1/60),0,0,0,0,0)
}
