// R06 test entry, paired with examples/support/lamps.rs. The right car is a
// negative control sharing the exact same models and lamp material names.
import type {Scene} from 'luma'

export default function start(scene: Scene) {
  const doc = scene.load('main')
  const car = doc.vehicle('left')
  const height = doc.node('left').transform.position[1]
  scene.ground({color:'#525a65',metallic:.16,roughness:.27,body:'fixed'})
  scene.box({position:[0,4,-4.4],size:[26,8,.25],color:'#3e444f'})
  scene.sun({direction:[-.5,.83,-.44],intensity:.055})
  for(const x of [-2.7,2.7]) scene.spotLight({
    position:[x,4,1],target:[x*.6,height,0],color:'#b4d4ff',intensity:18,
    range:12,angle:50,shadow:true,
  })
  scene.camera({position:[0,height+.59,9.5],target:[0,height+.02,.8],fov:25.8,
    controls:'manual',look:'natural',exposureEV:-.38})
  scene.onUpdate(({input})=>{
    if(input.clicked)car.reset()
    car.drive({brake:input.move.y<0?1:0, gear:input.move.x>0?-1:1,handbrake:1})
  })
}
