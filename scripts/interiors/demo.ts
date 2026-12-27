import type { Scene, Light, PointLightOptions, SpotLightOptions } from 'luma'
import { loft, listening, views } from './rooms'

// Switch rooms without rebuilding the application or changing the engine.
export default function start(scene: Scene) {
  const { state, ui } = scene
  const props: { remove(): void }[] = []
  const lights: { lamp: Light, power: number }[] = []
  let sun: Parameters<Scene['sun']>[0]
  let night = !!state.night, close = !!state.close
  let lit = true, hidden = false

  function add(lamp: Light, power: number) {
    lights.push({ lamp, power })
    return lamp
  }
  const room: Scene = {
    ...scene,
    sun(options) {
      sun = options
      scene.sun(sun)
    },
    model(path, transform) {
      const instance = scene.model(path, transform)
      props.push(instance)
      return instance
    },
    pointLight(options: PointLightOptions = {}) {
      return add(scene.pointLight(options), options.intensity ?? 8)
    },
    spotLight(options: SpotLightOptions = {}) {
      return add(scene.spotLight(options), options.intensity ?? 14)
    },
  }

  function focus() {
    scene.camera(night ? (close ? views.listeningDetail : views.listening)
                       : (close ? views.loftDetail : views.loft))
  }
  function open() {
    for (const prop of props) prop.remove()
    for (const { lamp } of lights) lamp.remove()
    props.length = lights.length = 0
    lit = true
    if (night) listening(room)
    else loft(room)
    if (close) focus()
  }
  open()

  const caption = () => night ? 'Plak Odası' : 'Bahçe Salonu'
  const angle = () => close ? 'Geniş açı' : 'Yakın plan'
  const toggle = () => night ? (lit ? 'Işıkları kapat' : 'Işıkları aç') : (lit ? 'Güneşi kıs' : 'Tam güneş')
  ui.mount({ id: 'controls', kind: 'panel', anchor: 'bottomLeft', width: 304, padding: 14, gap: 8, children: [
    { id: 'room', kind: 'heading', text: caption() },
    { id: 'actions', kind: 'grid', columns: 2, gap: 8, children: [
      { id: 'other', kind: 'button', text: 'Oda değiştir' },
      { id: 'angle', kind: 'button', text: angle() },
      { id: 'light', kind: 'button', text: toggle() },
      { id: 'reset', kind: 'button', text: 'İlk bakış' },
    ] },
    { id: 'tip', kind: 'text', text: 'Esc ile gizle, tıklayarak geri getir.' },
  ] })
  // A hidden HUD releases keyboard focus back to the game.
  scene.onUpdate(({ input }) => {
    if (hidden && input.clicked) {
      hidden = false
      ui.set('controls', { hidden })
    }
  })
  ui.onAction(({ id }) => {
    if (id === '$escape') {
      hidden = true
      ui.set('controls', { hidden })
    } else if (id === 'angle') {
      close = state.close = !close
      focus()
      ui.set('angle', { text: angle() })
    } else if (id === 'reset') {
      close = state.close = false
      focus()
      ui.set('angle', { text: angle() })
    } else if (id === 'light') {
      lit = !lit
      if (night) for (const { lamp, power } of lights) lamp.set({ intensity: lit ? power : 0 })
      else scene.sun(lit ? sun : { ...sun, intensity: (sun?.intensity ?? 1) * 0.17 })
      ui.set('light', { text: toggle() })
    } else if (id === 'other') {
      night = state.night = !night
      open()
      ui.set('room', { text: caption() })
      ui.set('light', { text: toggle() })
    }
  })
}
