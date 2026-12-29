import type { Scene, Vec3 } from 'luma'

// Both chase views use the authored finish. No style filter on the HUD.
export default function start(scene: Scene) {
  const block = scene.load('main')
  const car = block.vehicle('vela')
  const lens = block.node('camera').components.camera
  let shot = 0, yaw = 0, rise = 0, scale = 1
  scene.onUpdate(({ input }) => {
    if (input.pressed('reset')) car.reset()
    if (input.pressed('reset') || input.pressed('camera')) {
      yaw = rise = 0
      scale = 1
    }
    const throttle = input.value('throttle')
    const steer = input.value('steer')
    const brake = input.value('brake')
    car.drive({ throttle:brake ? 0 : throttle, steer, brake, handbrake:input.held('handbrake') })
    if (input.pressed('camera')) shot = shot === 1 ? 2 : 1
    if (!shot && (throttle || steer)) shot = 1
    if (!shot) return
    yaw += input.orbitX / 320
    rise = Math.max(-.56, Math.min(3.4, rise + input.orbitY * 3 / 320))
    scale = Math.max(.6, Math.min(1.5, scale * Math.exp(.001 * input.zoom)))
    const turn = (x:number, y:number, z:number): Vec3 =>
      [x*Math.cos(yaw)-z*Math.sin(yaw), y, x*Math.sin(yaw)+z*Math.cos(yaw)]
    scene.camera({
      vehicle:car, horizon:true, style:lens?.style, exposureEV:lens?.exposureEV,
      look:lens?.natural ? 'natural' : undefined,
      position:shot === 1 ? turn(0,1.92+rise,7.23*scale) : turn(-3.27*scale,.96+rise,-6.56*scale),
      target:turn(0,.36,shot === 1 ? -1.7 : 0), fov:shot === 1 ? 44 : 32,
    })
  })
}
