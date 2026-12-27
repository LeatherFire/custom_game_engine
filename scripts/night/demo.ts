import type { Scene, UiNode } from 'luma'
import { build, type Notice } from './night'
import { duration } from './night-camera'

export default function start(scene: Scene) {
  const { state, ui } = scene
  let english = !!state.english
  let expanded = false
  let hidden = false
  let last = ''
  let messageTime = 0
  let tour = false
  const t = (tr: string, en: string) => english ? en : tr
  const labels = () => ({
    guide: expanded ? t('Kapat', 'Back') : t('Kılavuz', 'Guide'),
    visit: t(`Tur · ${duration} sn`, `Tour · ${duration} s`),
    lang: t('EN', 'TR'),
    title: t('16   Gece Vardiyası', '16   Night Shift'),
    move: t('WASD ile yürü. Bakmak için sürükle, yakınlaşmak için kaydır.',
            'Walk with WASD. Drag to look and scroll to zoom.'),
    interact: t('Koltuğa, telsize, ekranlara, fana veya zırha tıkla.',
                'Click the chair, radio, desk, fan and armour to use them.'),
    goal: t('Sehpadaki kartı alıp koridorun sonundaki asansörü aç.',
            'Pick up the pass on the coffee table. Open the lift at the end of the hall.'),
    entry: t('Giriş', 'Entry'),
    desk: t('Konsol', 'Console'),
    window: t('Pencere', 'Window'),
    plan: t('Üstten', 'Above'),
    hide: t('Gizle · Esc', 'Hide · Esc'),
    lamps: t('Işıklar', 'Lights'),
    footer: t('Menüyü geri getirmek için zemine tıkla.', 'Click the floor to show controls.'),
  })
  const status = (key: Notice, on: boolean) => ({
    visit: '', free: '', map: '', window: '',
    chair: on ? t('Kalkmak için yürümeye başla.', 'Start walking to get up.') : '',
    fan: on ? t('Havalandırma açık', 'Fan running') : t('Havalandırma durdu', 'Fan stopped'),
    radio: t('Kanal 16 · Sinyal alındı', 'Channel 16 · Signal received'),
    turn: on ? t('Kaide dönüyor', 'Turning the display') : '',
    lights: on ? t('Tavan ışıkları açık', 'Ceiling lights on') : t('Gece ışıkları', 'Night lights'),
    desk: on ? t('Konsol çevrimiçi', 'Console online') : t('Beklemede', 'On standby'),
    pass: t('Geçiş kartı sende. Asansöre gidebilirsin.', 'Pass acquired. Head to the lift.'),
    door: on ? t('Asansör açılıyor', 'Lift opening') : t('Asansör kapanıyor', 'Lift closing'),
    locked: t('Kilitli. Sehpadaki kartı al.', 'Locked. Get the pass on the coffee table.'),
    clearance: t('Önce eşikten uzaklaş.', 'Step clear of the doorway.'),
    inside: t('Vardiya bitti. Odayı keşfetmeye devam edebilirsin.', 'Shift over. You can keep exploring.'),
  })[key]
  let text = labels()
  type Label = keyof typeof text
  function notify(key: Notice, on: boolean) {
    if (tour) return
    last = status(key, on)
    messageTime = last ? 3.3 : 0
    ui.set('message', { text: last })
    ui.set('toast', { hidden: hidden || !last })
  }
  const room = build(scene, 0, notify)
  const button = (id: Label, width?: number): UiNode => ({
    id, kind: 'button', text: text[id], ...(width ? {width} : {grow: 1}),
  })
  const block = (id: Label): UiNode => ({id, kind: 'text', text: text[id]})
  ui.mount({
    id: 'hud', kind: 'panel', anchor: 'topRight', padding: 7, width: 308, gap: 6,
    children: [
      {id: 'bar', kind: 'row', gap: 6, children: [button('visit', 120), button('guide'), button('lang', 62)]},
      {id: 'details', kind: 'column', gap: 7, padding: 4, hidden: true, children: [
        {id: 'title', kind: 'heading', text: text.title},
        block('move'), block('interact'), block('goal'),
        {id: 'views', kind: 'grid', columns: 2, gap: 6,
         children: [button('entry'), button('desk'), button('window'), button('plan')]},
        {id: 'lower', kind: 'grid', columns: 2, gap: 6, children: [button('lamps'), button('hide')]},
        block('footer'),
      ]},
    ],
  })
  ui.mount({
    id: 'toast', kind: 'panel', anchor: 'bottom', padding: 12, width: 356, hidden: true,
    children: [{ id: 'message', kind: 'text', text: '' }],
  })
  function hud() {
    ui.set('hud', {hidden: hidden || tour})
    ui.set('toast', {hidden: hidden || tour || !messageTime})
  }
  function updateText() {
    const next = labels()
    for (const id of Object.keys(next) as Label[]) {
      if (text[id] !== next[id]) ui.set(id, {text: next[id]})
    }
    text = next
  }
  ui.onAction(({id}) => {
    if (id === 'hide' || id === '$escape') {
      if (room.filming) room.act('visit')
      else hidden = !hidden
      expanded = false
      ui.set('details', {hidden: true})
      updateText()
      hud()
    } else if (id === 'lang') {
      state.english = english = !english
      messageTime = 0
      updateText()
      hud()
    } else if (id === 'guide') {
      expanded = !expanded
      ui.set('details', {hidden: !expanded})
      updateText()
    } else if (id === 'lamps') {
      room.act('lights')
    } else if (id === 'visit') {
      expanded = false
      ui.set('details', {hidden: true})
      updateText()
      room.act('visit')
    } else {
      const angle = ['entry', 'desk', 'window', 'plan'].indexOf(id)
      if (angle >= 0) {
        room.select(angle)
        expanded = false
        ui.set('details', {hidden: true})
        updateText()
      }
    }
  })
  scene.onUpdate(({input, dt}) => {
    if (tour !== room.filming) {
      tour = room.filming
      messageTime = 0
      hud()
    }
    if (hidden && input.clicked && !room.usedClick) {
      hidden = false
      hud()
    }
    if (messageTime > 0) {
      messageTime = Math.max(0, messageTime - dt)
      if (messageTime === 0) ui.set('toast', {hidden: true})
    }
  })
}
