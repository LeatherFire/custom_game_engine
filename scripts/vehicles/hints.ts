import type { Input, Ui } from 'luma'

// The game chooses how much to display. Each action may have more bindings
// than fit on the dashboard. Prefer a keyboard key, then a controller.
const names: Record<string, string> = {
  ArrowLeft:'Sol ok', ArrowRight:'Sağ ok', ArrowUp:'Yukarı ok', ArrowDown:'Aşağı ok', Space:'Boşluk',
  ShiftLeft:'Sol Shift', ShiftRight:'Sağ Shift', Backspace:'Backspace', PadLeftTrigger:'LT', PadRightTrigger:'RT',
  PadLeftShoulder:'LB', PadRightShoulder:'RB', PadLeftX:'LS X', PadLeftY:'LS Y',
  PadRightX:'RS X', PadRightY:'RS Y', MouseLeft:'M1', MouseRight:'M2', MouseMiddle:'M3',
}
export function hints(input: Input, ui: Ui, circuit: boolean) {
  function key(id: string, sign = 0) {
    const sources = input.bindings(id).filter(b => !sign || Math.sign(b.scale) === sign ||
      /^Pad(Left|Right)[XY]$/.test(b.source))
    const code = (sources.find(b => !b.source.startsWith('Pad')) ?? sources[0])?.source
    return code ? names[code] ?? code.replace(/^(Key|Digit|Pad)/, '') : '-'
  }
  function axis(id: string, sign: number) {
    const first = key(id, sign), second = key(id, -sign)
    return first === second ? first : first + '/' + second
  }
  ui.set(circuit ? 'road' : 'drive', {
    text: axis('throttle', 1)+' gaz   '+axis('steer', -1)+' yön\n'+key('brake')+' fren   '+key('handbrake')+' el freni',
  })
  function button(id: string, name: string) {
    const shortcut = key(id)
    if (shortcut !== '-' && shortcut.length <= 3) ui.set(id, {text:name+' '+shortcut})
  }
  button('camera', 'Kamera')
  button('reset', 'Sıfırla')
  if (circuit) {
    button('change', 'Araç')
    button('down', '- Vites')
    button('up', '+ Vites')
  }
}
