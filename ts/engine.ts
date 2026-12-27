/** Meters, +Y up, radians for object rotations. Colors are sRGB #rrggbb. */
export type Vec3 = readonly [number, number, number]
export interface Transform {
  position?: Vec3
  /** Full extents (diameter for spheres), or a multiplier for imported models. */
  size?: number | Vec3
  yaw?: number
}
export interface Surface extends Transform {
  color?: `#${string}`
  metallic?: number
  roughness?: number
  /** Omit for visuals only. Fixed bodies collide. Dynamic bodies also fall and rotate. */
  body?: 'fixed' | 'dynamic'
}
export interface ModelAnimation {
  /** Exact glTF clip name. */
  clip: string
  /** Repeat the clip. Defaults to true. */
  loop?: boolean
  /** Playback multiplier. Defaults to 1. Zero holds the starting pose. */
  speed?: number
  /** Initial offset into the clip, in seconds. Defaults to 0. */
  start?: number
}
/** Compare the speed to exactly one nonnegative threshold. */
export type SpeedCondition =
  | { gt: number; gte?: never; lt?: never; lte?: never }
  | { gte: number; gt?: never; lt?: never; lte?: never }
  | { lt: number; gt?: never; gte?: never; lte?: never }
  | { lte: number; gt?: never; gte?: never; lt?: never }
export interface AnimationTransition {
  from: string
  to: string
  /** All conditions must match. An empty object requires exitTime. */
  when: { speed?: SpeedCondition; interacting?: boolean }
  /** Crossfade in seconds. Defaults to 0.35. Zero cuts immediately. */
  fade?: number
  /** Higher wins (0–65535, default 0). Ties use declaration order. */
  priority?: number
  /** Test when the source crosses this normalized time (0–1) each loop. */
  exitTime?: number
}
export interface AnimatorDefinition {
  /** Initial state name. */
  initial: string
  /** Map up to 64 state names to exact glTF clip names. Each name fits in 128 UTF-8 bytes. */
  states: Readonly<Record<string, string>>
  /** Up to 256 ordered rules. The complete definition must fit in 64 KiB of UTF-8 JSON. */
  transitions: readonly AnimationTransition[]
}
export interface AnimatorParameters {
  /** Nonnegative input for transition tests, initially 0. Does not change playback rate. */
  speed?: number
  /** Initially false. */
  interacting?: boolean
}
export interface Animator {
  /** Send changed values only. Manual playback remembers changes for resume(). */
  set(parameters: AnimatorParameters): void
  /** Resume the saved state after play(), evaluating the latest inputs. */
  resume(): void
}
export interface Entity {
  readonly id: number
  /** Dynamic bodies restart at the last authored transform with these edits and zero velocity. */
  set(transform: Transform): void
  remove(): void
}
export interface Model extends Entity {
  /** Crossfade to a named clip in seconds (default 0.35). Zero cuts immediately.
   * Takes manual control until animator.resume(). Repeating a manual target keeps its clock. */
  play(clip: string, options?: { fade?: number }): void
  /** Attach once during setup, before play() and without a model animation option. */
  animator(definition: AnimatorDefinition): Animator
}
export interface PickHit {
  readonly model: Model
  /** Display name. Different nodes can have the same name. */
  readonly part: string
  /** glTF node index within this model, including zero. */
  readonly node: number
  /** Override the part's sRGB color. Pass null to restore the imported material. */
  setColor(color: `#${string}` | null): void
}
export type SoundOptions =
  /** Play once or repeat. Follow an entity for positional audio, omit it for ambience. */
  | { follow?: Entity; loop?: boolean; clip?: never }
  /** Match a model's clip timing, loop and transitions. */
  | { follow: Model; clip: string; loop?: never }
/** Read within onUpdate. Values are refreshed in place for each frame. */
export interface Input {
  readonly orbitX: number
  readonly orbitY: number
  readonly zoom: number
  /** Legacy left/right arrow delta, already scaled by dt. */
  readonly axis: number
  /** Unit direction, D = +X, W = -Y (forward along world -Z). Multiply by speed and dt.
   * Read from the first update to claim WASD. Shift+W/A/D keeps the viewer shortcuts. */
  readonly move: { readonly x: number; readonly y: number }
  /** Viewport coordinates, (0,0) top left, (1,1) bottom right. Both -1 when unavailable.
   * On a click frame this is the release position, even if the pointer has moved on. */
  readonly pointer: { readonly x: number; readonly y: number }
  /** One frame for a primary click. Multiple releases in that frame share the last point. */
  readonly clicked: boolean
  /** A primary press has crossed the drag threshold and is still held. */
  readonly dragging: boolean
}
export interface Frame {
  /** Elapsed seconds. */
  time: number
  /** Seconds since the last update. */
  dt: number
  readonly input: Input
}
export type UiKind = 'panel' | 'row' | 'column' | 'grid' | 'list'
  | 'text' | 'heading' | 'button' | 'checkbox' | 'slider' | 'progress'
export type UiAnchor = 'center' | 'topLeft' | 'topRight' | 'bottomLeft' | 'bottomRight' | 'top' | 'bottom'
export type UiTheme = 'dark' | 'light'
export interface UiPatch {
  text?: string
  /** 0 ile 1 arasında. Onay kutusu için 0 kapalı, 1 açık. */
  value?: number
  hidden?: boolean
  disabled?: boolean
}
export interface UiNode extends UiPatch {
  /** Sahne içinde benzersiz, en fazla 128 UTF-8 baytı. $ ile başlayanlar motora ait. */
  id: string
  kind: UiKind
  /** Boyutlar, aralık ve dolgu mantıksal piksel cinsindendir. */
  width?: number
  height?: number
  grow?: number
  gap?: number
  padding?: number
  columns?: number
  anchor?: UiAnchor
  /** Yalnız kök öğede kullanılabilir. Odağı bu katmanda tutar. */
  modal?: boolean
  children?: readonly UiNode[]
}
export interface UiAction {
  /** Etkin öğenin kimliği. Menü Escape tuşunu yakalarsa $escape gelir. */
  readonly id: string
  readonly value: number
}
export interface Ui {
  /** Yeni bir kök ve alt öğelerini ekler. */
  mount(node: UiNode): void
  /** Yalnız değişen alanları gönderir. */
  set(id: string, patch: UiPatch): void
  /** Öğe ile birlikte alt öğelerini de kaldırır. */
  remove(id: string): void
  theme(theme: UiTheme): void
  /** Duraklatmada onUpdate durur. Arayüz eylemleri işlemeye devam eder. */
  pause(paused: boolean): void
  readonly paused: boolean
  /** Eylemleri oyun güncellemesinden önce alır. Yeni değeri uygulamak için set çağır. */
  onAction(handle: (action: UiAction) => void): void
}
/** Last resolved pose. Positions are absolute world coordinates in metres. */
export interface Character {
  readonly position: Vec3
  /** Horizontal travel after collisions, accumulated since spawn or reset. */
  readonly distance: number
  readonly grounded: boolean
  /** Move the same character, resetting its gait, velocity and follow camera. */
  reset(position: Vec3): void
}

export interface GameSave {
  /** Only a completed write becomes ready. Error preserves the previous record. */
  readonly status: 'empty' | 'ready' | 'pending' | 'invalid' | 'unavailable' | 'error'
  /** A fresh copy of the last committed JSON object, or null. */
  read(): Record<string, unknown> | null
  /** Replace this project's single slot after the frame succeeds. Maximum 16 KiB UTF-8. */
  write(data: Record<string, unknown>): void
  /** Remove this project's record after the frame succeeds. */
  clear(): void
}

export interface PointLightOptions {
  /** Request a shadow. Off by default. A point light uses six atlas faces, a spot uses one. */
  shadow?: boolean
  position?: Vec3
  /** sRGB #rrggbb light color. Defaults to warm white '#fff1dc'. */
  color?: `#${string}`
  /** Luminous strength (>= 0). Defaults to 8 for point lights, 14 for spot lights. */
  intensity?: number
  /** Maximum attenuation radius in metres (> 0). Defaults to 10 for point, 14 for spot. */
  range?: number
}
export interface SpotLightOptions extends PointLightOptions {
  /** World direction the beam points toward. Ignored when target is provided. Defaults to [0, -1, 0]. */
  direction?: Vec3
  /** Optional world-space point the beam aims at (overrides direction). */
  target?: Vec3
  /** Outer cone half-angle in degrees (1..89). Defaults to 35. */
  angle?: number
  /** Soft edge ratio in [0, 1]. Defaults to 0.35. */
  penumbra?: number
}
export interface Light {
  readonly id: number
  set(options: SpotLightOptions): void
  remove(): void
}
export interface CameraOptions {
  position: Vec3
  target?: Vec3
  /** Vertical field of view in degrees, from 5 to 120. Default 45. */
  fov?: number
  /** Deliver the input to the game without additional viewer orbit. */
  controls?: 'manual'
  /** Use the gentler AgX response. Omit for Luma's original look. */
  look?: 'natural'
  /** Compensation applied after metering, from -8 to +8 stops. +1 doubles light. */
  exposureEV?: number
  /** Focus plane in metres along the viewing direction, from 0.01 to 1,000,000.
   * Sets depth of field. Defaults to the target distance when fStop is set. */
  focusDistance?: number
  /** Aperture ratio from 0.7 to 64. Lower values give more blur.
   * Sets depth of field. Defaults to 1.2 when focusDistance is set. */
  fStop?: number
}
export interface Scene {
  /** Local project save. Diagnostics and the sample viewer do not touch the disk. */
  readonly save: GameSave
  /** Kimlikleri korunarak güncellenen oyun arayüzü. */
  readonly ui: Ui
  box(options?: Surface): Entity
  /** A sphere with a body requires the same diameter on all three axes. */
  sphere(options?: Surface): Entity
  ground(options?: Surface & { body?: 'fixed' }): Entity
  /** Add one walker during setup. Position is the feet, in world meters.
   * WASD follows the view. Drag to orbit and scroll to change the distance.
   * An empty scene gets a floor. Use body: 'fixed' for authored floors and obstacles.
   * The character owns the camera. */
  character(options?: { position?: Vec3 }): Character
  model(path?: string, options?: Transform & { body?: never; animation?: ModelAnimation }): Model
  /** During onUpdate, the static model part clicked in the last rendered view, or null. */
  pick(): PickHit | null
  /** WAV asset path. A bare filename resolves under assets/audio/. */
  sound(path: string, options?: SoundOptions): void
  sun(options?: { direction?: Vec3; intensity?: number }): void
  /** Local omnidirectional PBR light (illuminates opaque, glass, water, reflections and DDGI). */
  pointLight(options?: PointLightOptions): Light
  /** Local conical PBR light with inner/outer soft penumbra. */
  spotLight(options?: SpotLightOptions): Light
  /** Manual controls keep drag, scroll and arrow events available to the game
   * without adding viewer orbit. Omit controls on a later call to restore orbit. */
  camera(options: CameraOptions): void
  onUpdate(update: (frame: Frame) => void): void
  /** Only JSON data in state survives a successful hot reload. */
  readonly state: Record<string, number | string | boolean | null>
}

const origin: Vec3 = [0, 0, 0]
const one: Vec3 = [1, 1, 1]
const empty = new Float32Array()
const stride = 16
const precise = 16

// Two f32 parts preserve a JS point to well below a millimetre. Small
// coordinates retain the original packet. Sizes, angles and light directions
// are never positions, even for very large ground planes.
function distant(v: Vec3) {
  return Math.abs(v[0]) > 100 || Math.abs(v[1]) > 100 || Math.abs(v[2]) > 100
}

// Even a small mismatch in a starting gap can change a chain of impacts.
function precisePosition(v: Vec3, body: number) {
  return distant(v) || (body !== 0 && v.some(value => Math.fround(value) !== value))
}

function scale(size: number | Vec3): Vec3 {
  const xyz: Vec3 = typeof size === 'number' ? [size, size, size] : size
  if (!xyz.every(n => n > 0)) throw new RangeError('size must be positive')
  return xyz
}

function same(a: Vec3, b: Vec3) {
  return a[0] === b[0] && a[1] === b[1] && a[2] === b[2]
}

// Spawn commands reserve header slot 14 for the body. Transforms retain that choice in Rust.
function bodyCode(op: number, body: Surface['body']) {
  if (body === undefined) return 0
  if (op === 5) throw new TypeError('Models do not support a body')
  if (body === 'fixed') return 1
  if (op === 3) throw new TypeError('Ground only supports a fixed body')
  if (body === 'dynamic') return 2
  throw new TypeError('Expected a fixed or dynamic body')
}

function fitsFloat(n: number) {
  return Number.isFinite(n) && Number.isFinite(Math.fround(n))
}

function checkBodyTransform(op: number, p: Vec3, s: Vec3, yaw: number) {
  if (p.length !== 3 || s.length !== 3 || !fitsFloat(yaw)) {
    throw new RangeError('Expected a 3D body transform with finite yaw')
  }
  for (let i = 0; i < 3; i++) {
    if (!fitsFloat(p[i]!) || !fitsFloat(s[i]!) || Math.fround(s[i]!) <= 0) {
      throw new RangeError('Body position and positive size must fit in Float32')
    }
  }
  if (op === 2 && (s[0] !== s[1] || s[0] !== s[2])) {
    throw new RangeError('Sphere bodies require a uniform diameter')
  }
}

function rgb(hex: string): Vec3 {
  if (!/^#[a-f\d]{6}$/i.test(hex)) throw new TypeError('Expected a #rrggbb color')
  const value = Number.parseInt(hex.slice(1), 16)
  return [(value >> 16) / 255, ((value >> 8) & 255) / 255, (value & 255) / 255]
}

// Bare JavaScriptCore does not provide the browser's TextEncoder.
function utf8Bytes(text: string): number[] {
  const raw = encodeURIComponent(text).replace(/%([\da-f]{2})/ig, (_, byte) =>
    String.fromCharCode(Number.parseInt(byte, 16)))
  return Array.from(raw, byte => byte.charCodeAt(0))
}

const containers = new Set(['panel', 'row', 'column', 'grid', 'list'])
const controls = new Set(['button', 'slider', 'checkbox'])
const anchors = new Set(['center', 'topLeft', 'topRight', 'bottomLeft', 'bottomRight', 'top', 'bottom'])
const uiDefaults = { text: '', value: 0, hidden: false, disabled: false }
const patchKeys = Object.keys(uiDefaults) as (keyof UiPatch)[]
const nodeKeys = [...patchKeys, 'id', 'kind', 'width', 'height', 'grow', 'gap', 'padding', 'columns',
  'anchor', 'modal', 'children']
const uiLimit = 1024 * 1024

function uiString(value: string, limit: number) {
  if (typeof value !== 'string' || value.length > limit) throw new TypeError('Geçersiz arayüz metni')
  // Eşleşmeyen UTF-16 birimlerini JSON.stringify ile kaçış dizisine çevirmeden reddet.
  let bytes = 0
  for (const char of value) {
    const cp = char.codePointAt(0)!
    if (cp >= 0xd800 && cp <= 0xdfff) throw new TypeError('Geçersiz Unicode')
    bytes += cp < 128 ? 1 : cp < 2048 ? 2 : cp < 65536 ? 3 : 4
    if (bytes > limit) throw new RangeError('Arayüz metni UTF-8 boyut sınırını aşıyor')
  }
  return bytes
}

function checkUi(item: UiPatch, node = false) {
  if (!item || typeof item !== 'object' || Array.isArray(item)) throw new TypeError('Arayüz nesnesi bekleniyor')
  const keys: readonly string[] = node ? nodeKeys : patchKeys
  for (const key of Object.keys(item)) {
    if (!keys.includes(key)) throw new TypeError('Geçersiz arayüz alanı · ' + key)
  }
  if (item.value !== undefined && !(Number.isFinite(item.value) && item.value >= 0 && item.value <= 1)) {
    throw new RangeError('Arayüz değeri 0 ile 1 arasında olmalı')
  }
  for (const flag of [item.hidden, item.disabled]) {
    if (flag !== undefined && typeof flag !== 'boolean') throw new TypeError('Arayüz bayrağı boolean olmalı')
  }
  return item.text === undefined ? 0 : uiString(item.text, 8192)
}

function checkLayout(node: UiNode, depth: number) {
  const { kind, anchor, modal, children, columns } = node
  if (!containers.has(kind) && !controls.has(kind) && kind !== 'text' && kind !== 'heading' && kind !== 'progress') {
    throw new TypeError('Geçersiz arayüz türü')
  }
  if (children !== undefined && (!Array.isArray(children) || (!containers.has(kind) && children.length))) {
    throw new TypeError('Alt öğe için panel, satır, sütun, ızgara veya liste gerekiyor')
  }
  if (anchor !== undefined && !anchors.has(anchor)) throw new TypeError('Geçersiz ekran konumu')
  if (modal !== undefined && (typeof modal !== 'boolean' || (modal && depth > 1))) {
    throw new TypeError('modal yalnız kökte kullanılabilir')
  }
  if (columns !== undefined && !Number.isInteger(columns)) throw new TypeError('Sütun sayısı tam sayı olmalı')
  const range = (x: number | undefined, min: number, max: number) => {
    if (x !== undefined && !(Number.isFinite(x) && x >= min && x <= max)) {
      throw new RangeError('Geçersiz arayüz boyutu · ' + node.id)
    }
  }
  range(node.width, 1, 16384)
  range(node.height, 1, 16384)
  range(node.grow, 0, 100)
  range(node.padding, 0, 1024)
  range(node.gap, 0, 1024)
  range(columns, 1, 32)
}

// Yalnız arayüz kullanan sahneler için oluşturulur. Kimlikler ve değişen alanlar
// TS tarafında kalır. Yerleşim, odak ve çizim iki dilde de aynı Rust yoluna aittir.
function createUi(write: (data: number[]) => void) {
  type Entry = { node: UiNode; parent?: Entry; children: Entry[] }
  const items = new Map<string, Entry>()
  const roots: Entry[] = []
  const actions: Array<(event: UiAction) => void> = []
  const undo: Array<() => void> = []
  let paused = false
  let theme: UiTheme = 'dark'

  function send(command: object) {
    const json = JSON.stringify(command)
    uiString(json, uiLimit)
    write(utf8Bytes(json))
  }
  function find(id: string) {
    const item = items.get(id)
    if (!item) throw new Error('Arayüz öğesi bulunamadı · ' + id)
    return item
  }
  function topModal() {
    for (let i = roots.length - 1; i >= 0; i--) {
      const root = roots[i]!
      if (root.node.modal && !root.node.hidden) return root
    }
  }
  const api: Ui = {
    mount(node) {
      // İşlem eksiksiz doğrulanana kadar canlı dizine dokunma. Oyun daha sonra
      // ilk tanımı veya alt öğe dizisini değiştirirse kayıtlar bundan etkilenmez.
      const pending = new Map<string, Entry>()
      let bytes = 0
      function collect(source: UiNode, depth: number, parent?: Entry): UiNode {
        if (depth > 32 || items.size + pending.size >= 4096) throw new RangeError('Arayüz ağacı sınırı aşıldı')
        const { children, ...state } = source
        const { id } = state
        const copy: UiNode = { ...state, children }
        bytes += checkUi(copy, true) + uiString(id, 128)
        if (bytes > uiLimit) throw new RangeError('Arayüz komutu çok büyük')
        if (!id || id !== id.trim() || id.startsWith('$') || /\p{Cc}/u.test(id)) {
          throw new TypeError('Geçersiz arayüz kimliği')
        }
        if (items.has(id) || pending.has(id)) throw new Error('Yinelenen arayüz kimliği · ' + id)
        checkLayout(copy, depth)
        const entry: Entry = { node: state, parent, children: [] }
        parent?.children.push(entry)
        pending.set(id, entry)
        if (children) copy.children = Array.from(children, child => collect(child, depth + 1, entry))
        return copy
      }
      const tree = collect(node, 1)
      send({ op: 'mount', node: tree })
      for (const [id, item] of pending) items.set(id, item)
      roots.push(find(tree.id))
      undo.push(() => {
        roots.pop()
        for (const id of pending.keys()) items.delete(id)
      })
    },
    set(id, patch) {
      const item = find(id)
      checkUi(patch)
      const before = item.node
      const changes = patchKeys.filter(k =>
        patch[k] !== undefined && patch[k] !== (before[k] ?? uiDefaults[k]))
      if (!changes.length) return
      const changed = Object.fromEntries(changes.map(k => [k, patch[k]]))
      send({ op: 'set', id, patch: changed })
      item.node = { ...before, ...changed }
      undo.push(() => { item.node = before })
    },
    remove(id) {
      const item = find(id)
      send({ op: 'remove', id })
      const removed = [item]
      for (const child of removed) {
        removed.push(...child.children)
        items.delete(child.node.id)
      }
      const siblings = item.parent?.children ?? roots
      const at = siblings.indexOf(item)
      siblings.splice(at, 1)
      undo.push(() => {
        siblings.splice(at, 0, item)
        for (const child of removed) items.set(child.node.id, child)
      })
    },
    theme(next) {
      if (next !== 'dark' && next !== 'light') throw new TypeError('Geçersiz arayüz teması')
      if (theme === next) return
      const previous = theme
      send({ op: 'theme', theme: next })
      theme = next
      undo.push(() => { theme = previous })
    },
    pause(next) {
      if (typeof next !== 'boolean') throw new TypeError('Duraklatma için boolean gerekiyor')
      if (paused === next) return
      send({ op: 'pause', paused: next })
      paused = next
      undo.push(() => { paused = !next })
    },
    get paused() { return paused },
    onAction(handle) {
      if (typeof handle !== 'function') throw new TypeError('Arayüz eylemi için işlev gerekiyor')
      actions.push(handle)
    },
  }
  return {
    api,
    dispatch(json: string) {
      const events: UiAction[] = JSON.parse(json)
      if (!Array.isArray(events)) throw new TypeError('Arayüz eylemleri dizi olmalı')
      const targets = events.map(({ id, value }) => {
        if (typeof id !== 'string' || !Number.isFinite(value) || value < 0 || value > 1) {
          throw new TypeError('Geçersiz arayüz eylemi')
        }
        return items.get(id)
      })
      const modal = topModal(), wasPaused = paused
      for (const [i, { id, value }] of events.entries()) {
        // Aynı karede açılan/kapanan pencereye eski Escape dahil hiçbir eylem geçmez.
        if (i && (wasPaused !== paused || topModal() !== modal)) break
        // Önceki eylem bu öğeyi kaldırmış veya gizlemiş olabilir.
        if (id !== '$escape') {
          let item = items.get(id)
          if (!item || item !== targets[i] || !controls.has(item.node.kind)) continue
          while (item.parent && !item.node.hidden && !item.node.disabled) item = item.parent
          if (item.node.hidden || item.node.disabled || (modal && item !== modal)) continue
        }
        actions.forEach(handle => handle({ id, value }))
      }
    },
    finish(discard: boolean) {
      // Hatalı karede Rust'a ulaşmayan değişiklikleri sonraki set ile tekrar gönderebil.
      if (discard) for (let i = undo.length - 1; i >= 0; i--) undo[i]!()
      undo.length = 0
    },
  }
}

function checkClip(clip: string) {
  if (typeof clip !== 'string' || !clip.trim()) {
    throw new TypeError('Expected a nonempty animation clip name')
  }
}

function soundPath(path: string) {
  if (typeof path !== 'string' || /[\\%?#:\p{Cc}]/u.test(path)) {
    throw new TypeError('Invalid sound path')
  }
  const file = path.includes('/') ? path : 'assets/audio/' + path
  const parts = file.split('/')
  if (parts[0] !== 'assets' || parts.at(-1)!.length <= 4 || !/\.wav$/i.test(file)
      || parts.some(part => !part || part !== part.trim() || part === '.' || part === '..')) {
    throw new TypeError('Expected a WAV sound path under assets/ or a bare filename')
  }
  return file
}

function animationCommand(op: number, animation: ModelAnimation) {
  if (op !== 5) throw new TypeError('Only models support animation')
  checkClip(animation?.clip)
  const { clip, start = 0, speed = 1, loop = true } = animation
  if (typeof loop !== 'boolean') throw new TypeError('Animation loop must be a boolean')
  if (!fitsFloat(start) || start < 0 || !fitsFloat(speed) || speed < 0) {
    throw new RangeError('Animation start and speed must be nonnegative and fit in Float32')
  }
  const params: Vec3 = [start, speed, loop ? 1 : 0]
  return { clip, params, bytes: utf8Bytes(clip) }
}

function animatorFields(value: object, fields?: readonly string[]) {
  if (!value || typeof value !== 'object' || Array.isArray(value)) {
    throw new TypeError('Expected an animator object')
  }
  if (fields) for (const key of Object.keys(value)) {
    if (!fields.includes(key)) throw new TypeError(`Unknown animator field ${key}`)
  }
}

function animatorNumber(value: number, field: string) {
  if (!fitsFloat(value) || value < 0) {
    throw new RangeError(`Animator ${field} must be nonnegative and fit in Float32`)
  }
}

function animatorName(name: string) {
  if (typeof name !== 'string' || !name.trim() || name.length > 128 || utf8Bytes(name).length > 128) {
    throw new TypeError('Expected a nonempty animator name of at most 128 UTF-8 bytes')
  }
}

function animatorCommand(definition: AnimatorDefinition) {
  animatorFields(definition, ['initial', 'states', 'transitions'])
  const { initial, states, transitions } = definition
  animatorFields(states)
  const names = Object.keys(states)
  if (!names.length || names.length > 64) throw new RangeError('Expected 1 to 64 animator states')
  const clips: Record<string, string> = Object.create(null)
  for (const name of names) {
    const clip = states[name]!
    animatorName(name)
    animatorName(clip)
    clips[name] = clip
  }
  if (typeof initial !== 'string' || !Object.hasOwn(clips, initial)) {
    throw new TypeError('Unknown initial animator state')
  }
  if (!Array.isArray(transitions) || transitions.length > 256) {
    throw new RangeError('Expected an array of at most 256 animator transitions')
  }
  const rules = Array.from(transitions, (rule: AnimationTransition) => {
    animatorFields(rule, ['from', 'to', 'when', 'fade', 'priority', 'exitTime'])
    const { from, to, when, fade, priority, exitTime } = rule
    if (typeof from !== 'string' || typeof to !== 'string' || from === to
        || !Object.hasOwn(clips, from) || !Object.hasOwn(clips, to)) {
      throw new TypeError('Animator transition requires two distinct known states')
    }
    if (fade !== undefined) animatorNumber(fade, 'fade')
    if (priority !== undefined && (!Number.isInteger(priority) || priority < 0 || priority > 65535)) {
      throw new RangeError('Animator priority must be an integer in [0, 65535]')
    }
    if (exitTime !== undefined && (!fitsFloat(exitTime) || exitTime < 0 || exitTime > 1)) {
      throw new RangeError('Animator exitTime must be in [0, 1]')
    }
    animatorFields(when, ['speed', 'interacting'])
    const { speed, interacting } = when
    if (interacting !== undefined && typeof interacting !== 'boolean') {
      throw new TypeError('Animator interacting must be a boolean')
    }
    if (speed === undefined && interacting === undefined && exitTime === undefined) {
      throw new TypeError('An empty animator condition requires exitTime')
    }
    let comparison
    if (speed !== undefined) {
      animatorFields(speed, ['gt', 'gte', 'lt', 'lte'])
      const tests = Object.entries(speed)
      if (tests.length !== 1) throw new TypeError('Animator speed requires exactly one comparison')
      const [key, threshold] = tests[0]!
      animatorNumber(threshold, 'speed threshold')
      comparison = { [key]: threshold }
    }
    return { from, to, when: { speed: comparison, interacting }, fade, priority, exitTime }
  })
  const bytes = utf8Bytes(JSON.stringify({ initial, states: clips, transitions: rules }))
  if (bytes.length > 65536) throw new RangeError('Animator JSON exceeds 64 KiB')
  return bytes
}

function feetPosition(value: Vec3): Vec3 {
  if (!Array.isArray(value) || value.length !== 3 ||
      !fitsFloat(value[0]) || !fitsFloat(value[1]) || !fitsFloat(value[2])) {
    throw new RangeError('Character position must have three finite coordinates that fit in Float32')
  }
  return Object.freeze([value[0], value[1], value[2]] as const)
}

// Reject lossy JSON (NaN, missing array entries, Date, methods, lone surrogates).
// A bounded depth also keeps the Rust decoder and the two JS engines in agreement.
function encodeRecord(data: Record<string, unknown>) {
  const parts: string[] = []
  let remaining = 16_384
  // Stop before a shared graph can expand exponentially. Never run getters
  // or toJSON while serializing an otherwise valid object a second time.
  function push(s: string) {
    remaining -= s.length
    if (remaining < 0) throw new RangeError('Save exceeds 16 KiB')
    parts.push(s)
  }
  function quote(s: string) {
    if (s.length > remaining) throw new RangeError('Save exceeds 16 KiB')
    if (/[\ud800-\udfff]/u.test(s)) throw new TypeError('Invalid Unicode in save data')
    push(JSON.stringify(s))
  }
  function visit(value: unknown, depth: number): void {
    if (depth > 32) throw new RangeError('Save data is too deeply nested')
    if (typeof value === 'string') return quote(value)
    if (value === null || typeof value === 'boolean' || Number.isFinite(value)) {
      return push(JSON.stringify(value))
    }
    if (typeof value !== 'object') throw new TypeError('Expected JSON save data')
    const array = Array.isArray(value)
    const proto = Object.getPrototypeOf(value)
    if (array ? proto !== Array.prototype : proto !== Object.prototype && proto !== null) {
      throw new TypeError('Expected plain save data')
    }
    push(array ? '[' : '{')
    let count = 0
    for (const key of Reflect.ownKeys(value)) {
      if (array && key === 'length') continue
      const prop = Object.getOwnPropertyDescriptor(value, key)
      if (typeof key !== 'string' || !prop?.enumerable || !('value' in prop) ||
          (array && key !== String(count))) throw new TypeError('Expected JSON properties')
      if (count++) push(',')
      if (!array) { quote(key); push(':') }
      visit(prop.value, depth + 1)
    }
    if (array && count !== value.length) throw new TypeError('Expected dense save array')
    push(array ? ']' : '}')
  }
  if (!data || typeof data !== 'object' || Array.isArray(data)) throw new TypeError('Expected a save object')
  visit(data, 0)
  const text = parts.join('')
  const bytes = utf8Bytes(text)
  if (bytes.length > 16_384) throw new RangeError('Save exceeds 16 KiB')
  return { text, bytes }
}

export function createScene(setup: (scene: Scene) => void, saved: string, checkpoint?: string) {
  let walker: Vec3 | undefined
  let authoring = true
  let manualCamera = false
  let nextId = 1
  let nextLightId = 1
  // IDs restart on reload. A handle from an old scene cannot follow a new object by accident.
  const members = new WeakMap<Entity, { id: number; model: boolean }>()
  const models = new Map<number, Model>()
  let picked: PickHit | null = null
  let ui: ReturnType<typeof createUi> | undefined
  let data = new Float32Array(stride * 32)
  let used = 0
  let batch = 0
  // Models changed together share one marker. Unchanged frames do no bookkeeping.
  let playBatch = { id: -1, discarded: false }
  const updates: Array<(frame: Frame) => void> = []
  const move = { x: 0, y: 0 }
  let needsMove = false
  let moveClaimed = false
  let sentX = 0, sentY = 0
  const input = {
    orbitX: 0, orbitY: 0, zoom: 0, axis: 0,
    get move() { needsMove = true; return move },
    pointer: { x: -1, y: -1 }, clicked: false, dragging: false,
  }
  const frame: Frame = { dt: 0, time: 0, input }

  function residual(v: Vec3, offset: number) {
    for (let i = 0; i < 3; i++) data[offset + i] = v[i]! - Math.fround(v[i]!)
  }

  // UTF-8 paths and clip names follow the header and any position residuals.
  function write(op: number, id: number, p = origin, s = one, yaw = 0,
                 color = one, metal = 0, rough = 1, extra = 0, bytes?: number[]) {
    // Only object transforms, lights and cameras carry world positions. For transform edits
    // the body mode guides packing only. Rust already owns that binding.
    const transform = (op >= 1 && op <= 3) || op === 5 || op === 7
    const lightOp = op === 33 || op === 34 || op === 41 || op === 42
    const wide = op === 14 || op === 39 ? precisePosition(p, 1)
      : op === 6 ? distant(p) || distant(s)
      : lightOp ? precisePosition(p, 1)
      : transform && precisePosition(p, extra)
    const payload = used + stride + (wide ? op === 6 ? 6 : 3 : 0)
    const end = payload + (bytes?.length ?? 0)
    if (end > data.length) {
      const bigger = new Float32Array(Math.max(end, data.length * 2))
      bigger.set(data)
      data = bigger
    }
    data[used] = wide ? op + precise : op
    data[used + 1] = id
    data.set(p, used + 2)
    data.set(s, used + 5)
    data[used + 8] = yaw
    data.set(color, used + 9)
    data[used + 12] = metal
    data[used + 13] = rough
    data[used + 14] = op === 7 ? 0 : extra
    data[used + 15] = bytes?.length ?? 0
    if (wide) {
      residual(p, used + stride)
      if (op === 6) residual(s, used + stride + 3)
    }
    if (bytes) data.set(bytes, payload)
    used = end
  }

  function spawn(op: 5, options: Transform & { animation?: ModelAnimation }, color: string, metal: number,
                 rough: number, path?: string): Model
  function spawn(op: 1 | 2 | 3, options: Surface, color: string, metal: number, rough: number): Entity
  function spawn(op: number, options: Surface & { animation?: ModelAnimation }, color: string, metal: number,
                 rough: number, path?: string): Entity {
    const body = bodyCode(op, options.body)
    const animation = options.animation === undefined ? undefined : animationCommand(op, options.animation)
    // Snapshot caller-owned vectors. Reusing a mutable tuple on later ticks is safe.
    const position: [number, number, number] = [...(options.position ?? origin)]
    const size: [number, number, number] = [...scale(options.size ?? (op === 3 ? 200 : 1))]
    let yaw = options.yaw ?? 0
    if (body) checkBodyTransform(op, position, size, yaw)
    const id = nextId++
    if (id > 0xffffff) throw new RangeError('Entity ID space exhausted')
    let alive = true
    const metallic = options.metallic ?? metal
    const roughness = options.roughness ?? rough
    if (metallic < 0 || metallic > 1 || roughness < 0 || roughness > 1) {
      throw new RangeError('metallic and roughness must be in [0, 1]')
    }
    let written = batch
    let offset = used
    write(op, id, position, size, yaw, rgb(options.color ?? color), metallic,
      roughness, body, path ? utf8Bytes(path) : undefined)
    if (animation) write(9, id, animation.params, origin, 0, origin, 0, 0, 0, animation.bytes)

    const entity: Entity = {
      id,
      set(transform) {
        if (!alive) throw new Error(`Entity ${id} has been removed`)
        const p = transform.position ?? position
        const s = transform.size === undefined ? size : scale(transform.size)
        const angle = transform.yaw ?? yaw
        if (body) checkBodyTransform(op, p, s, angle)
        // Physics may have moved a dynamic body since the last authored pose.
        if (body !== 2 && angle === yaw && same(p, position) && same(s, size)) return
        if (p !== position) [position[0], position[1], position[2]] = p
        if (s !== size) [size[0], size[1], size[2]] = s
        yaw = angle
        // A compact record cannot grow in place past the next command.
        // On a first long jump append one wide transform, then reuse it.
        if (written === batch && (data[offset]! >= precise || !precisePosition(position, body))) {
          data.set(position, offset + 2)
          if (data[offset]! >= precise) residual(position, offset + stride)
          data.set(size, offset + 5)
          data[offset + 8] = yaw
        } else {
          written = batch
          offset = used
          write(7, id, position, size, yaw, one, 0, 0, body)
        }
      },
      remove() {
        if (alive) write(8, id)
        members.delete(entity)
        if (op === 5) {
          models.delete(id)
          if (picked?.model === entity) picked = null
        }
        alive = false
      },
    }
    members.set(entity, { id, model: op === 5 })
    if (op !== 5) return entity
    let target = animation?.clip
    let parameters: Required<AnimatorParameters> | undefined
    let previousTarget = target
    let previousParameters = parameters
    let selection: typeof playBatch | undefined
    // A later update may throw before Rust receives this model's commands.
    function restore() {
      if (!selection?.discarded) return
      target = previousTarget
      parameters = previousParameters
    }
    function snapshot() {
      if (selection?.id === batch) return
      previousTarget = target
      previousParameters = parameters
      if (playBatch.id !== batch) playBatch = { id: batch, discarded: false }
      selection = playBatch
    }
    const play: Model['play'] = (clip, options = {}) => {
      if (!alive) throw new Error(`Entity ${id} has been removed`)
      checkClip(clip)
      if (!options || typeof options !== 'object' || Array.isArray(options)) {
        throw new TypeError('Expected play options with an optional fade in seconds')
      }
      const { fade = 0.35 } = options
      if (!fitsFloat(fade) || fade < 0) {
        throw new RangeError('Animation fade must be nonnegative and fit in Float32')
      }
      restore()
      if (clip === target) return
      // Preserve interruption order. Only set() may rewrite a transform in place.
      write(10, id, [fade, 0, 0], origin, 0, origin, 0, 0, 0, utf8Bytes(clip))
      snapshot()
      target = clip
    }
    const animator: Model['animator'] = definition => {
      if (!alive) throw new Error(`Entity ${id} has been removed`)
      if (!authoring || parameters || target !== undefined) {
        throw new Error('Call model.animator once during scene setup before any playback')
      }
      write(36, id, origin, origin, 0, origin, 0, 0, 0, animatorCommand(definition))
      parameters = { speed: 0, interacting: false }
      return {
        set(values) {
          if (!alive) throw new Error(`Entity ${id} has been removed`)
          animatorFields(values, ['speed', 'interacting'])
          restore()
          const current = parameters!
          const { speed = current.speed, interacting = current.interacting } = values
          animatorNumber(speed, 'speed')
          if (typeof interacting !== 'boolean') throw new TypeError('Animator interacting must be a boolean')
          if (speed === current.speed && interacting === current.interacting) return
          const delta = {
            speed: speed === current.speed ? undefined : speed,
            interacting: interacting === current.interacting ? undefined : interacting,
          }
          write(37, id, origin, origin, 0, origin, 0, 0, 0, utf8Bytes(JSON.stringify(delta)))
          snapshot()
          parameters = { speed, interacting }
        },
        resume() {
          if (!alive) throw new Error(`Entity ${id} has been removed`)
          restore()
          if (target === undefined) return
          write(38, id, origin, origin, 0, origin, 0, 0)
          snapshot()
          target = undefined
        },
      }
    }
    const model = Object.assign(entity, { play, animator })
    models.set(id, model)
    return model
  }

  function spawnLight(op: 33 | 34, options: SpotLightOptions = {}): Light {
    if (!options || typeof options !== 'object' || Array.isArray(options)) {
      throw new TypeError('Expected light options')
    }
    const spot = op === 34
    const id = nextLightId++
    if (id > 0xffffff) throw new RangeError('Light ID space exhausted')
    let alive = true
    let pos: Vec3 = [0, spot ? 3 : 2, 0]
    let dir: Vec3 = [0, -1, 0]
    let colorRgb = rgb('#fff1dc')
    let intensity = spot ? 14 : 8
    let range = spot ? 14 : 10
    let angle = spot ? 35 : 0
    let penumbra = spot ? 0.35 : 0
    let shadow = false

    function point(v: Vec3): Vec3 {
      if (!Array.isArray(v) || v.length !== 3 || !fitsFloat(v[0]) || !fitsFloat(v[1]) || !fitsFloat(v[2])) {
        throw new RangeError('Light position, target or direction must contain three finite coordinates')
      }
      return [v[0], v[1], v[2]]
    }
    function apply(next: SpotLightOptions) {
      if (!next || typeof next !== 'object' || Array.isArray(next)) {
        throw new TypeError('Expected light options')
      }
      // A rejected partial change must not leak into the next valid update.
      const p = next.position === undefined ? pos : point(next.position)
      const c = next.color === undefined ? colorRgb : rgb(next.color)
      const power = next.intensity === undefined ? intensity : next.intensity
      const r = next.range === undefined ? range : next.range
      const cast = next.shadow === undefined ? shadow : next.shadow
      if (typeof cast !== 'boolean') throw new TypeError('Light shadow must be a boolean')
      if (!fitsFloat(power) || power < 0) {
        throw new RangeError('Light intensity must be finite and nonnegative')
      }
      if (!fitsFloat(r) || Math.fround(r) <= 0) {
        throw new RangeError('Light range must be finite and positive')
      }
      let d = dir, degrees = angle, edge = penumbra
      if (spot) {
        if (next.direction !== undefined) d = point(next.direction)
        if (next.target !== undefined) {
          const t = point(next.target)
          d = [t[0] - p[0], t[1] - p[1], t[2] - p[2]]
        }
        const length = Math.hypot(...d)
        if (!Number.isFinite(length) || length <= 1e-8) {
          throw new RangeError('Spot light direction or target offset must be nonzero')
        }
        d = [d[0] / length, d[1] / length, d[2] / length]
        if (next.angle !== undefined) degrees = next.angle
        if (next.penumbra !== undefined) edge = next.penumbra
        if (!fitsFloat(degrees) || degrees < 1 || degrees > 89) {
          throw new RangeError('Spot light angle must be between 1 and 89 degrees')
        }
        if (!fitsFloat(edge) || edge < 0 || edge > 1) {
          throw new RangeError('Spot light penumbra must be in [0, 1]')
        }
      }
      // The original 33/34 packet remains byte-identical when shadows are off.
      write(cast ? op + 8 : op, id, p, d, r, c, power, degrees * Math.PI / 180, edge)
      shadow = cast
      pos = p
      dir = d
      range = r
      colorRgb = c
      intensity = power
      angle = degrees
      penumbra = edge
    }
    apply(options)
    return {
      id,
      set(next) {
        if (!alive) throw new Error(`Light ${id} has been removed`)
        apply(next)
      },
      remove() {
        if (alive) write(35, id, origin, origin, 0, origin, 0, 0, 0)
        alive = false
      },
    }
  }

  function decodePick(hit: string): PickHit | null {
    // Only the first two colons delimit fields. glTF names may contain any Unicode.
    const fields = /^([1-9]\d*):(0|[1-9]\d*):([\s\S]*)$/.exec(hit)
    if (!fields) return null
    const id = Number(fields[1])
    const node = Number(fields[2])
    const model = models.get(id)
    if (!model || node > 0xffffff) return null
    return {
      model, node, part: fields[3]!,
      setColor(color) {
        if (!models.has(id)) throw new Error(`Entity ${id} has been removed`)
        const tint = color === null ? origin : rgb(color)
        write(13, id, [node, Number(color !== null), 0], origin, 0, tint, 0, 0)
      },
    }
  }

  let position = origin, distance = 0, grounded = false
  let committed: string | undefined
  let status: GameSave['status'] = 'unavailable'
  if (checkpoint !== undefined) {
    if (checkpoint === '') status = 'empty'
    else {
      try {
        if (checkpoint.length > 16_384) throw new RangeError()
        const data = JSON.parse(checkpoint)
        encodeRecord(data)
        committed = checkpoint
        status = 'ready'
      } catch { status = 'invalid' }
    }
  }
  let pending: string | undefined
  let staged: number[] | undefined, stagedText = ''
  const save: GameSave = {
    get status() { return staged ? 'pending' : status },
    read() { return committed ? JSON.parse(committed) : null },
    write(data) {
      const record = encodeRecord(data)
      if (status !== 'unavailable') {
        staged = record.bytes
        stagedText = record.text
      }
    },
    clear() { if (status !== 'unavailable') { staged = []; stagedText = '' } },
  }
  const scene: Scene = {
    save,
    state: JSON.parse(saved),
    get ui() {
      ui ??= createUi(bytes => write(32, 0, origin, origin, 0, origin, 0, 0, 0, bytes))
      return ui.api
    },
    pick: () => picked,
    box: (o = {}) => spawn(1, o, '#e4d6bc', 0, 0.39),
    sphere: (o = {}) => spawn(2, o, '#c57847', 0.83, 0.25),
    ground: (o = {}) => spawn(3, o, '#999187', 0, 0.72),
    character({ position: start = origin } = {}) {
      if (!authoring) throw new Error('Call scene.character once during scene setup')
      if (walker) throw new Error('Only one character per scene is supported')
      if (manualCamera) throw new Error('scene.character controls the camera. Remove scene.camera')
      walker = position = feetPosition(start)
      return character
    },
    model(path = 'assets/sample.glb', options = {}) {
      if (!path.startsWith('assets/') || path.split('/').includes('..') || path.includes('\\')) {
        throw new Error('Model paths must be relative to the project and start with assets/')
      }
      return spawn(5, options, '#ffffff', 1, 1, path === 'assets/sample.glb' ? undefined : path)
    },
    sound(path, options = {}) {
      const file = soundPath(path)
      if (!options || typeof options !== 'object' || Array.isArray(options)) {
        throw new TypeError('Expected sound options')
      }
      const { follow, loop, clip } = options
      const member = follow === undefined ? undefined : members.get(follow)
      if (follow !== undefined && !member) throw new TypeError('Sound must follow a live entity in this scene')
      if (loop !== undefined && typeof loop !== 'boolean') throw new TypeError('Sound loop must be a boolean')
      if (clip !== undefined) {
        checkClip(clip)
        if (!member?.model) throw new TypeError('Sound with a clip must follow a model')
        if (loop !== undefined) throw new TypeError('The clip controls sound looping')
      }
      const name = clip === undefined ? [] : utf8Bytes(clip)
      const bytes = utf8Bytes(file).concat(name)
      if (bytes.length > 0xffffff) throw new RangeError('Sound path and clip exceed the packet byte limit')
      write(11, member?.id ?? 0, [loop ? 1 : 0, name.length, 0], origin, 0, origin, 0, 0, 0, bytes)
    },
    sun({ direction = [-2.8, 3.3, 3.6] as const, intensity = 1 } = {}) {
      if (!Math.hypot(...direction)) throw new RangeError('sun direction must be nonzero')
      if (intensity < 0) throw new RangeError('sun intensity must be nonnegative')
      write(4, 0, direction, one, 0, one, 0, 1, intensity)
    },
    pointLight: (o = {}) => spawnLight(33, o),
    spotLight: (o = {}) => spawnLight(34, o),
    camera({ position, target = origin, fov = 45, controls, look, exposureEV, focusDistance, fStop }) {
      if (controls !== undefined && controls !== 'manual') throw new TypeError("Expected camera controls 'manual' or undefined")
      if (walker) throw new Error('scene.character controls the camera. Remove scene.camera')
      if (!Number.isFinite(fov) || fov < 5 || fov > 120) throw new RangeError('fov must be between 5 and 120 degrees')
      if (look !== undefined && look !== 'natural') throw new TypeError("Expected camera look 'natural' or undefined")
      if (exposureEV !== undefined && (!Number.isFinite(exposureEV) || exposureEV < -8 || exposureEV > 8)) {
        throw new RangeError('exposureEV must be between -8 and 8 stops')
      }
      if (focusDistance !== undefined && (!Number.isFinite(focusDistance) || focusDistance < .01 || focusDistance > 1e6)) {
        throw new RangeError('focusDistance must be between 0.01 and 1000000 metres')
      }
      if (fStop !== undefined && (!Number.isFinite(fStop) || fStop < .7 || fStop > 64)) {
        throw new RangeError('fStop must be between 0.7 and 64')
      }
      if (position.every((value, i) => value === target[i])) {
        throw new RangeError('camera position and target must be distinct')
      }
      const manual = controls === 'manual' ? 1 : 0
      // Camera records have no surface material. Mark the optional lens
      // fields in slot 12 so packets from existing games remain identical.
      if (look || exposureEV !== undefined || focusDistance !== undefined || fStop !== undefined) {
        write(6, 0, position, target, manual, [focusDistance ?? 0, fStop ?? 0, exposureEV ?? 0],
              1, look === 'natural' ? 1 : 0, fov)
      } else {
        write(6, 0, position, target, manual, one, 0, 1, fov)
      }
      manualCamera = true
    },
    onUpdate(fn) { updates.push(fn) },
  }

  const character: Character = {
    get position() { return position },
    get distance() { return distance },
    get grounded() { return grounded },
    reset(feet) {
      const next = feetPosition(feet)
      if (authoring) walker = position = next
      else write(39, 0, next, origin, 0, origin, 0, 0)
    },
  }
  write(0, 0)
  setup(scene)
  authoring = false
  if (walker) {
    // Wait for setup to finish so a floor authored after the player also
    // suppresses the default. Never stack two ground planes.
    if (nextId === 1) scene.ground({ position: walker, body: 'fixed' })
    write(14, 0, walker, origin, 0, origin, 0, 0)
    needsMove = moveClaimed = true
  }

  // The returned view stays valid until the next tick. No per-object FFI calls.
  return function tick(dt?: number, time = 0, x = 0, y = 0, zoom = 0, axis = 0,
                       keys = 0, px = -1, py = -1, flags = 0, hit?: string, events?: string,
                       pose?: string, result?: string) {
    if (dt === undefined) return JSON.stringify(scene.state)
    if (batch && walker && pose) {
      const [x, y, z, travelled, supported] = JSON.parse(pose)
      position = Object.freeze([x, y, z] as const)
      distance = travelled
      grounded = supported
    }
    if (pending !== undefined && result) {
      if (result === 'ok') {
        committed = pending || undefined
        status = committed ? 'ready' : 'empty'
      } else status = 'error'
      pending = undefined
    }
    frame.dt = dt
    frame.time = time
    input.orbitX = x
    input.orbitY = y
    input.zoom = zoom
    input.axis = axis
    // Shared across JavaScriptCore and browsers. W,A,S,D bits include short taps.
    const side = ((keys >> 3) & 1) - ((keys >> 1) & 1)
    const forward = ((keys >> 2) & 1) - (keys & 1)
    const scale = side && forward ? Math.SQRT1_2 : 1
    move.x = side * scale
    move.y = forward * scale
    input.pointer.x = px
    input.pointer.y = py
    input.clicked = !!(flags & 1)
    input.dragging = !!(flags & 2)
    try {
      // Yeni kurulmuş sahne, önceki ekranın eylem ve model kimliklerini devralmaz.
      if (batch && events) ui?.dispatch(events)
      if (!ui?.api.paused) {
        if (batch && input.clicked && typeof hit === 'string') picked = decodePick(hit)
        for (const update of updates) {
          update(frame)
          if (ui?.api.paused) break
        }
      }
      // Signal ownership once in the same packet. No JS callback from a key event.
      if (needsMove && !moveClaimed) write(12, 0, origin, origin, 0, origin, 0, 0)
      if (walker && !ui?.api.paused && (sentX !== move.x || sentY !== move.y)) {
        write(15, 0, [move.x, move.y, 0], origin, 0, origin, 0, 0)
      }
      if (staged) write(40, 0, origin, origin, 0, origin, 0, 0, 0, staged)
      if (!used) return empty
      for (let i = 0; i < used; i++) {
        if (!Number.isFinite(data[i])) throw new RangeError('Commands must contain finite numbers')
      }
      moveClaimed = needsMove
      if (!ui?.api.paused) {
        sentX = move.x
        sentY = move.y
      }
      if (staged) {
        pending = stagedText
        status = 'pending'
      }
      ui?.finish(false)
      return data.subarray(0, used)
    } catch (error) {
      if (playBatch.id === batch) playBatch.discarded = true
      ui?.finish(true)
      throw error
    } finally {
      staged = undefined
      picked = null
      batch++
      used = 0
    }
  }
}
