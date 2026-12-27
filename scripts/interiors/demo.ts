import type { Scene, Light, PointLightOptions, SpotLightOptions } from 'luma'
import { loft, listening, views } from './rooms'

// Switch rooms without rebuilding the application or changing the engine.
export default function start(scene: Scene) {
  const { state, ui } = scene
  const props: { remove(): void }[] = []
  const lights: { lamp: Light, power: number, caster: boolean }[] = []
  let sun: Parameters<Scene['sun']>[0]
  let night = !!state.night, close = !!state.close
  let lit = true, hidden = false, alternate = false
  let english = !!state.english

  function add(lamp: Light, power: number, caster = false) {
    lights.push({ lamp, power, caster })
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
      return add(scene.pointLight(options), options.intensity ?? 8, options.shadow)
    },
    spotLight(options: SpotLightOptions = {}) {
      return add(scene.spotLight(options), options.intensity ?? 14, options.shadow)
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
    alternate = false
    if (night) listening(room)
    else loft(room)
    if (close) focus()
  }
  open()

  function relight() {
    if (night) {
      // Keep every lamp's power unchanged when comparing its shadow.
      for (const { lamp, power, caster } of lights)
        lamp.set({ intensity: lit ? power : 0, shadow: caster && !alternate })
    } else {
      const [x, y, z] = sun?.direction ?? [-1, 1, 0]
      scene.sun({ direction: [x, y, alternate ? -z : z], intensity: (sun?.intensity ?? 1) * (lit ? 1 : .17) })
    }
  }

  function labels() {
    const t = (tr: string, en: string) => english ? en : tr
    return {
      room: night ? t('Plak Odası', 'Listening Room') : t('Bahçe Salonu', 'Garden Room'),
      other: t('Oda değiştir', 'Switch room'),
      angle: close ? t('Geniş açı', 'Wide view') : t('Yakın plan', 'Close-up'),
      light: night
        ? (lit ? t('Işıkları kapat', 'Lights off') : t('Işıkları aç', 'Lights on'))
        : (lit ? t('Güneşi kıs', 'Dim sun') : t('Tam güneş', 'Full sun')),
      reset: t('İlk bakış', 'Reset view'),
      shadow: night
        ? (alternate ? t('Gölgeyi aç', 'Shadows on') : t('Gölgeyi kapat', 'Shadows off'))
        : (alternate ? t('Yönü geri al', 'Restore sun') : t('Güneşi çevir', 'Turn sun')),
      lang: t('English', 'Türkçe'),
      tip: t('Esc ile gizle, tıklayarak geri getir.', 'Esc to hide. Click to show.'),
    }
  }
  let text = labels()
  const buttons = ['other', 'angle', 'light', 'reset', 'shadow', 'lang'] as const
  ui.mount({ id: 'controls', kind: 'panel', anchor: 'bottomLeft', width: 304, padding: 14, gap: 8, children: [
    { id: 'room', kind: 'heading', text: text.room },
    { id: 'actions', kind: 'grid', columns: 2, gap: 8,
      children: buttons.map(id => ({ id, kind: 'button', text: text[id] })) },
    { id: 'tip', kind: 'text', text: text.tip },
  ] })
  // A hidden HUD releases keyboard focus back to the game.
  scene.onUpdate(({ input }) => {
    if (hidden && input.clicked) {
      hidden = false
      ui.set('controls', { hidden })
    }
  })
  ui.onAction(({ id }) => {
    const disabled = night && !lit
    if (id === '$escape') {
      hidden = true
      ui.set('controls', { hidden })
      return
    } else if (id === 'angle' || id === 'reset') {
      close = state.close = id === 'angle' && !close
      focus()
    } else if (id === 'light') {
      lit = !lit
      relight()
    } else if (id === 'shadow' && !disabled) {
      alternate = !alternate
      relight()
    } else if (id === 'lang') {
      english = state.english = !english
    } else if (id === 'other') {
      night = state.night = !night
      open()
    }
    const next = labels()
    for (const key of ['room', ...buttons, 'tip'] as const)
      if (text[key] !== next[key]) ui.set(key, { text: next[key] })
    text = next
    if (disabled !== (night && !lit)) ui.set('shadow', { disabled: night && !lit })
  })
}
