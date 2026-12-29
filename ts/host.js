import { validate_reload } from './luma.js'

// Load the same IIFE that JavaScriptCore evaluates, in an isolated module scope.
const gameUrl = new URL('game.js', import.meta.url)
let previousSource, bindings
let pending

async function fetchGame() {
  const response = await fetch(gameUrl, { cache: 'no-store' })
  if (!response.ok) throw new Error(`Fetching game.js failed (${response.status})`)
  const source = await response.text()
  if (source === previousSource) return
  previousSource = source
  const code = new Blob([source, '\nexport default __game.default'], { type: 'text/javascript' })
  const url = URL.createObjectURL(code)
  try {
    pending = (await import(url)).default
  } finally {
    URL.revokeObjectURL(url)
  }
}

await fetchGame()
let factory = pending
let slot = 0
let current = factory('{}', slot, globalThis.lumaCheckpoint?.())
pending = undefined

globalThis.selectScene = index => {
  const next = factory('{}', index)
  current = next
  slot = index
}

globalThis.engineFrame = (dt, time, x, y, z, w, mask = 0, px = -1, py = -1, flags = 0, hit, events, pose, ack, actions, changed) => {
  if (changed !== undefined) bindings = changed
  if (pending) {
    try {
      const next = pending(current(), slot, globalThis.lumaCheckpoint?.())
      // Seçim ve arayüz eylemleri önceki sahneye ait. Aday kimlikleri tekrar kullanabilir.
      const packet = next(dt, time, x, y, z, w, mask, px, py, flags,
                          undefined, undefined, undefined, undefined, actions, bindings)
      if (!(packet instanceof Float32Array)) throw new Error('Invalid command buffer')
      validate_reload(packet)
      current = next
      factory = pending
      return packet
    } catch (error) {
      console.error('Kept previous game', error)
    } finally {
      pending = undefined
    }
  }
  if (!(flags & 1) || typeof hit !== 'string') hit = undefined
  if (actions || changed) return current(dt, time, x, y, z, w, mask, px, py, flags, hit, events, pose, ack, actions, changed)
  if (pose || ack) return current(dt, time, x, y, z, w, mask, px, py, flags, hit, events, pose, ack)
  if (events) return current(dt, time, x, y, z, w, mask, px, py, flags, hit, events)
  if (hit !== undefined) return current(dt, time, x, y, z, w, mask, px, py, flags, hit)
  return current(dt, time, x, y, z, w, mask, px, py, flags)
}

if (['localhost', '127.0.0.1', '[::1]'].includes(location.hostname)) {
  async function watch() {
    try {
      if (!document.hidden) await fetchGame()
    } catch (error) {
      console.warn('Waiting for game.js', error)
    } finally {
      setTimeout(watch, 400)
    }
  }
  setTimeout(watch, 400)
}
