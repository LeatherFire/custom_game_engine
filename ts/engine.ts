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
}
export interface Entity {
  readonly id: number
  set(transform: Transform): void
  remove(): void
}
export interface Frame {
  /** Elapsed seconds. */
  time: number
  /** Seconds since the last update. */
  dt: number
  input: { orbitX: number; orbitY: number; zoom: number; axis: number }
}
export interface Scene {
  box(options?: Surface): Entity
  sphere(options?: Surface): Entity
  ground(options?: Surface): Entity
  model(path?: string, options?: Transform): Entity
  sun(options?: { direction?: Vec3; intensity?: number }): void
  camera(options: { position: Vec3; target?: Vec3; fov?: number }): void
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

function scale(size: number | Vec3): Vec3 {
  const xyz: Vec3 = typeof size === 'number' ? [size, size, size] : size
  if (!xyz.every(n => n > 0)) throw new RangeError('size must be positive')
  return xyz
}

function same(a: Vec3, b: Vec3) {
  return a[0] === b[0] && a[1] === b[1] && a[2] === b[2]
}

function rgb(hex: string): Vec3 {
  if (!/^#[a-f\d]{6}$/i.test(hex)) throw new TypeError('Expected a #rrggbb color')
  const value = Number.parseInt(hex.slice(1), 16)
  return [(value >> 16) / 255, ((value >> 8) & 255) / 255, (value & 255) / 255]
}

// Bare JavaScriptCore does not provide the browser's TextEncoder.
function pathBytes(path: string): number[] {
  const raw = encodeURIComponent(path).replace(/%([\da-f]{2})/ig, (_, byte) =>
    String.fromCharCode(Number.parseInt(byte, 16)))
  return Array.from(raw, byte => byte.charCodeAt(0))
}

export function createScene(setup: (scene: Scene) => void, saved: string) {
  let nextId = 1
  let data = new Float32Array(stride * 32)
  let used = 0
  let batch = 0
  const updates: Array<(frame: Frame) => void> = []
  const frame: Frame = { dt: 0, time: 0, input: { orbitX: 0, orbitY: 0, zoom: 0, axis: 0 } }

  function residual(v: Vec3, offset: number) {
    for (let i = 0; i < 3; i++) data[offset + i] = v[i]! - Math.fround(v[i]!)
  }

  // Wire format matches the Rust decoder. Paths immediately follow their header.
  function write(op: number, id: number, p = origin, s = one, yaw = 0,
                 color = one, metal = 0, rough = 1, extra = 0, bytes?: number[]) {
    const wide = op === 6 ? distant(p) || distant(s) : op !== 4 && distant(p)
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
    data[used + 14] = extra
    data[used + 15] = bytes?.length ?? 0
    if (wide) {
      residual(p, used + stride)
      if (op === 6) residual(s, used + stride + 3)
    }
    if (bytes) data.set(bytes, payload)
    used = end
  }

  function spawn(op: number, options: Surface, color: string, metal: number,
                 rough: number, path?: string): Entity {
    const id = nextId++
    if (id > 0xffffff) throw new RangeError('Entity ID space exhausted')
    // Snapshot caller-owned vectors. Reusing a mutable tuple on later ticks is safe.
    const position: [number, number, number] = [...(options.position ?? origin)]
    const size: [number, number, number] = [...scale(options.size ?? (op === 3 ? 200 : 1))]
    let yaw = options.yaw ?? 0
    let alive = true
    const metallic = options.metallic ?? metal
    const roughness = options.roughness ?? rough
    if (metallic < 0 || metallic > 1 || roughness < 0 || roughness > 1) {
      throw new RangeError('metallic and roughness must be in [0, 1]')
    }
    let written = batch
    let offset = used
    write(op, id, position, size, yaw, rgb(options.color ?? color), metallic,
      roughness, 0, path ? pathBytes(path) : undefined)

    return {
      id,
      set(transform) {
        if (!alive) throw new Error(`Entity ${id} has been removed`)
        const p = transform.position ?? position
        const s = transform.size === undefined ? size : scale(transform.size)
        const angle = transform.yaw ?? yaw
        if (angle === yaw && same(p, position) && same(s, size)) return
        if (p !== position) [position[0], position[1], position[2]] = p
        if (s !== size) [size[0], size[1], size[2]] = s
        yaw = angle
        // A compact record cannot grow in place past the next command.
        // On a first long jump append one wide transform, then reuse it.
        if (written === batch && (data[offset]! >= precise || !distant(position))) {
          data.set(position, offset + 2)
          if (data[offset]! >= precise) residual(position, offset + stride)
          data.set(size, offset + 5)
          data[offset + 8] = yaw
        } else {
          written = batch
          offset = used
          write(7, id, position, size, yaw)
        }
      },
      remove() {
        if (alive) write(8, id)
        alive = false
      },
    }
  }

  const scene: Scene = {
    state: JSON.parse(saved),
    box: (o = {}) => spawn(1, o, '#e4d6bc', 0, 0.39),
    sphere: (o = {}) => spawn(2, o, '#c57847', 0.83, 0.25),
    ground: (o = {}) => spawn(3, o, '#999187', 0, 0.72),
    model(path = 'assets/sample.glb', options = {}) {
      if (!path.startsWith('assets/') || path.split('/').includes('..') || path.includes('\\')) {
        throw new Error('Model paths must be relative to the project and start with assets/')
      }
      return spawn(5, options, '#ffffff', 1, 1, path === 'assets/sample.glb' ? undefined : path)
    },
    sun({ direction = [-2.8, 3.3, 3.6] as const, intensity = 1 } = {}) {
      if (!Math.hypot(...direction)) throw new RangeError('sun direction must be nonzero')
      if (intensity < 0) throw new RangeError('sun intensity must be nonnegative')
      write(4, 0, direction, one, 0, one, 0, 1, intensity)
    },
    camera({ position, target = origin, fov = 45 }) {
      if (fov < 5 || fov > 120) throw new RangeError('fov must be between 5 and 120 degrees')
      if (position.every((value, i) => value === target[i])) {
        throw new RangeError('camera position and target must be distinct')
      }
      write(6, 0, position, target, 0, one, 0, 1, fov)
    },
    onUpdate(fn) { updates.push(fn) },
  }

  write(0, 0)
  setup(scene)

  // The returned view stays valid until the next tick. No per-object FFI calls.
  return function tick(dt?: number, time = 0, x = 0, y = 0, zoom = 0, axis = 0) {
    if (dt === undefined) return JSON.stringify(scene.state)
    frame.dt = dt
    frame.time = time
    frame.input.orbitX = x
    frame.input.orbitY = y
    frame.input.zoom = zoom
    frame.input.axis = axis
    try {
      for (const update of updates) update(frame)
      if (!used) return empty
      for (let i = 0; i < used; i++) {
        if (!Number.isFinite(data[i])) throw new RangeError('Commands must contain finite numbers')
      }
      return data.subarray(0, used)
    } finally {
      batch++
      used = 0
    }
  }
}
