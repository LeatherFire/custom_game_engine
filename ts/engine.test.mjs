import assert from 'node:assert/strict'
import { readFile } from 'node:fs/promises'
import test from 'node:test'
import { runInNewContext } from 'node:vm'
import { transform } from 'esbuild'
import { isGalleryFile, resource } from '../scripts/dev.mjs'

const source = await readFile('ts/engine.ts', 'utf8')
const { code } = await transform(source, { loader: 'ts', format: 'esm' })
const { createScene } = await import('data:text/javascript,' + encodeURIComponent(code))

test('generated game runs with no DOM or Node globals', async () => {
  const start = runInNewContext(await readFile('dist/game.js', 'utf8'))
  const frame = start('{}')
  const packet = frame(0, 0, 0, 0, 0, 0)
  assert.equal(Object.prototype.toString.call(packet), '[object Float32Array]')
  assert.equal(packet[0], 0)
  assert.doesNotThrow(() => JSON.parse(frame()))
})

test('each demo starts with a reset, survives reload and idles without per-object calls', async () => {
  const start = runInNewContext(await readFile('dist/game.js', 'utf8'))
  const sceneCount = 31
  const scenes = new Set()
  for (let slot = 0; slot < sceneCount; slot++) {
    const frame = start('{}', slot)
    const packet = frame(0)
    assert.equal(packet[0], 0)
    if (slot === 19) assert.ok([...commands(packet)].some(({ op }) => op === 9), 'Turna Göleti needs a clip')
    scenes.add(packet.join(','))
    assert.equal(frame(0).length, 0)
    assert.deepEqual(start(frame(), slot)(0), packet)
  }
  assert.equal(scenes.size, sceneCount)
  assert.throws(() => start('{}', sceneCount), /Invalid scene/)
})

test('character alone supplies a single floor and snapshots precise feet in either authoring order', () => {
  const setup = createScene(scene => scene.character(), '{}')(0)
  const records = [...commands(setup)]
  assert.deepEqual(records.map(r => r.op), [0,3,14])
  assert.equal(setup[records[1].i + 14], 1)
  for (const x of [.000031, 60_000.000031]) {
    for (const first of [true, false]) {
      const packet = createScene(scene => {
        const position = [x, .14, -80]
        if (first) scene.character({ position })
        scene.ground({ position, body: 'fixed' })
        if (!first) scene.character({ position })
        position.fill(9)
      }, '{}')(0)
      const list = [...commands(packet)]
      assert.deepEqual(list.map(c => c.op), [0,3,14])
      const i = list.at(-1).i
      assert.equal(packet[i], 30)
      assert.ok(Math.abs(packet[i+2] + packet[i+16] - x) < 1e-9)
      assert.equal(packet[i+4], -80)
    }
  }
  const elevated = createScene(scene => scene.character({ position: [6,2,-4] }), '{}')(0)
  assert.deepEqual(Array.from(elevated.slice(18,21)), [6,2,-4])
})

test('character rejects malformed feet, two players, camera conflicts and repeated spawning in a tick', () => {
  for (const position of [null, [], [0,0], [0,0,0,1], [1,,3], [1,0,Infinity], [NaN,0,0], [0,1e45,0], ['1',0,2]]) {
    assert.throws(() => createScene(s => s.character({ position }), '{}'), /Character position/)
  }
  assert.throws(() => createScene(s => { s.character(); s.character() }, '{}'), /one character/)
  for (const first of [true, false]) {
    assert.throws(() => createScene(s => {
      if (first) s.character()
      s.camera({ position: [0,2,4] })
      if (!first) s.character()
    }, '{}'), /controls the camera/)
  }
  const tick = createScene(s => s.onUpdate(() => s.character()), '{}')
  assert.throws(() => tick(0), /during scene setup/)
})

test('walk sends one precise spawn and only movement changes, including release and reload', async () => {
  const start = runInNewContext(await readFile('dist/game.js', 'utf8'))
  const tick = start('{}', 21)
  const send = keys => tick(1/60, 0, 0, 0, 0, 0, keys)
  const setup = send(1).slice()
  const records = [...commands(setup)]
  const players = records.filter(c => c.op === 14)
  assert.equal(players.length, 1)
  const index = players[0].i
  assert.deepEqual(Array.from(setup.slice(index, index+5)), [30,0,60_000,0,-80_000])
  assert.deepEqual(Array.from(setup.slice(records.at(-1).i, records.at(-1).i+4)), [15,0,0,-1])
  assert.equal(send(1).length, 0)
  const d = Math.fround(Math.SQRT1_2)
  assert.deepEqual(Array.from(send(9).slice(0,4)), [15,0,d,-d])
  assert.equal(send(9).length, 0)
  assert.deepEqual(Array.from(send(0)), [15, ...Array(15).fill(0)])
  assert.equal(send(0).length, 0)
  assert.deepEqual(start(tick(),21)(1/60,0,0,0,0,0,1), setup)
})

test('A1 movement is a unit direction, claimed once, including after a failed update', () => {
  let last
  let fail = true
  const tick = createScene(scene => {
    scene.onUpdate(({input}) => {
      last = input.move
      if (fail) throw new Error('retry')
    })
  }, '{}')
  assert.throws(() => tick(0), /retry/)
  fail = false
  const move = last
  for (let mask = 0; mask < 16; mask++) {
    const packet = tick(.25, 0, 0, 0, 0, 0, mask)
    assert.equal(last, move)
    if (!mask) assert.deepEqual([...packet], [12,...Array(15).fill(0)])
    else assert.equal(packet.length, 0)
    const x = Number(!!(mask&8)) - Number(!!(mask&2))
    const y = Number(!!(mask&4)) - Number(!!(mask&1))
    assert.equal(Math.sign(move.x), x)
    assert.equal(Math.sign(move.y), y)
    assert.ok(Math.abs(Math.hypot(move.x, move.y) - (x || y ? 1 : 0)) < 1e-9)
  }
})

test('A1 keeps legacy scenes and one-shot click data independent of movement', () => {
  let seen
  const tick = createScene(scene => {
    scene.onUpdate(({input}) => {
      const {orbitX,orbitY,zoom,axis,clicked,dragging,pointer} = input
      seen = [orbitX,orbitY,zoom,axis,clicked,dragging,pointer.x,pointer.y]
    })
  }, '{}')
  assert.equal(tick(0,0,4,5,6,.125,3,.2,.3,1).length,16)
  assert.deepEqual(seen,[4,5,6,.125,true,false,.2,.3])
  assert.equal(tick(.01,0,0,0,0,0,8,.7,.5,2).length,0)
  assert.deepEqual(seen,[0,0,0,0,false,true,.7,.5])
  assert.equal(tick(0).length,0)
  assert.deepEqual(seen,[0,0,0,0,false,false,-1,-1])
})

test('pick resolves a single click to a live model instance and writes exact part colors', () => {
  let scene, car, hit
  const tick = createScene(s => {
    scene = s
    s.model()
    car = s.model()
    s.onUpdate(() => {
      hit = s.pick()
      assert.equal(s.pick(), hit)
      if (!hit) return
      assert.throws(() => hit.setColor('#abcd'), /#rrggbb/)
      hit.setColor(hit.node === 0 ? '#005fb8' : null)
    })
  }, '{}')
  const click = name => tick(.01, 0, 0, 0, 0, 0, 0, .25, .5, 1, name)
  tick(0)
  assert.deepEqual([...click('2:0:Ön:cam 🚙\0\n')], [
    13, 2, 0, 1, 0, 0, 0, 0, 0, 0, Math.fround(95 / 255), Math.fround(184 / 255), 0, 0, 0, 0,
  ])
  assert.equal(hit.model, car)
  assert.equal(hit.node, 0)
  assert.equal(hit.part, 'Ön:cam 🚙\0\n')
  assert.equal(scene.pick(), null)
  assert.equal(tick(.01).length, 0)
  assert.equal(hit, null)
  assert.deepEqual([...click('2:150:Ön:cam 🚙')], [13, 2, 150, ...Array(13).fill(0)])
  assert.equal(hit.node, 150)
})

test('pick ignores stale hits, misses, malformed data, primitives and removed models', () => {
  let model, hit
  const tick = createScene(scene => {
    scene.box()
    model = scene.model()
    scene.onUpdate(() => {
      hit = scene.pick()
      if (hit) {
        model.remove()
        assert.equal(scene.pick(), null)
      }
    })
  }, '{}')
  const input = (value, flags = 1) => tick(0, 0, 0, 0, 0, 0, 0, .2, .4, flags, value)
  input('2:5:old')
  assert.equal(hit, null, 'first frame cannot select an object in the previous scene')
  assert.equal(input('2:5:drag', 2).length, 0)
  for (const bad of [undefined, null, '1:0:box', '3:5:missing', '2:5', '2:-1:px', '2:1.2:a', '2:16777217:b']) {
    assert.equal(input(bad).length, 0)
    assert.equal(hit, null)
  }
  assert.equal(input('2:5:door')[0], 8)
  assert.throws(() => hit.setColor('#ff0000'), /removed/)
  assert.equal(input('2:5:door').length, 0)
  assert.equal(hit, null)
})

test('car toggles independent nodes even with identical names and resets paint on reload', async () => {
  const start = runInNewContext(await readFile('dist/game.js', 'utf8'))
  const tick = start('{}', 1)
  const setup = tick(0).slice()
  const model = [...commands(setup)].find(c => c.op === 5)
  const id = setup[model.i + 1]
  const click = (frame, node) => frame(.01, 0, 0, 0, 0, 0, 0, .2, .3, 1, `${id}:${node}:Cam`)
  for (const [node, paint] of [[0, 1], [1, 1], [0, 0], [1, 0], [0, 1]]) {
    const command = click(tick, node)
    assert.equal(command.length, 16)
    assert.deepEqual([...command.slice(0, 4)], [13, id, node, paint])
    assert.deepEqual([...command.slice(9, 12)], paint
      ? [0, Math.fround(95 / 255), Math.fround(184 / 255)] : [0, 0, 0])
    assert.equal(tick(.01).length, 0)
  }
  const next = start(tick(), 1)
  assert.deepEqual(click(next, 0), setup)
  assert.equal(click(next, 0)[3], 1)
})

test('Q emits one transform per active frame and keeps position on hot reload', async () => {
  const start = runInNewContext(await readFile('dist/game.js', 'utf8'))
  const frame = start('{}',20)
  const setup = frame(0)
  assert.equal([...commands(setup)].filter(c=>c.op===12).length, 1)
  const step = frame(.1,.1,0,0,0,0,9,.25,.5,1)
  assert.equal(step.length, 16)
  assert.equal(step[0], 7)
  assert.ok(Math.abs(Math.hypot(step[2], step[4]) - .25) < 1e-6)
  assert.ok(step[3] > .78 && step[2] > 0 && step[2] === -step[4])
  const reload = start(frame(),20)
  const next = reload(0)
  const ball = [...commands(next)].find(c => c.op === 2)
  assert.equal(next[ball.i+2],step[2])
  assert.equal(next[ball.i+4],step[4])
  assert.equal(reload(.1).length,0)
  for (let i=0;i<15;i++) frame(.1)
  assert.equal(frame(.1).length,0)
})

function* commands(packet) {
  let i = 0
  while (i < packet.length) {
    const op = packet[i] & ~16
    const path = i + 16 + (packet[i] & 16 ? op === 6 ? 6 : 3 : 0)
    yield { i, op, path }
    i = path + packet[i + 15]
  }
  assert.equal(i, packet.length)
}

async function demoModels(slot) {
  const start = runInNewContext(await readFile('dist/game.js', 'utf8'))
  const packet = start('{}', slot)(0)
  const models = []
  for (const {i,op,path} of commands(packet)) {
    if (op === 5) models.push(Buffer.from(packet.subarray(path, path + packet[i + 15])).toString())
  }
  return models
}

test('forest lake loads its bed exactly once alongside the forest', async () => {
  const path = 'assets/nature/lakebed.glb'
  const models = await demoModels(13)
  assert.equal(models.filter(model => model === path).length, 1)
  assert.ok(models.includes('assets/nature/pine.glb'))
  const { type, body } = await resource('/' + path)
  assert.equal(type, 'model/gltf-binary')
  assert.equal(body.toString('ascii', 0, 4), 'glTF')
  const gltf = JSON.parse(body.toString('utf8', 20, 20 + body.readUInt32LE(12)))
  const markers = gltf.nodes.filter(node => node.name === 'LumaLake')
  assert.equal(markers.length, 1)
  assert.equal(markers[0].mesh, undefined)
})

test('forest river loads one sloping water mesh with velocity and foam attributes', async () => {
  const path = 'assets/nature/riverbed.glb'
  const models = await demoModels(14)
  assert.equal(models.filter(model => model === path).length, 1)
  assert.ok(models.includes('assets/nature/pine.glb'))
  assert.ok(models.includes('assets/nature/stone.glb'))
  const { type, body } = await resource('/' + path)
  assert.equal(type, 'model/gltf-binary')
  assert.equal(body.toString('ascii', 0, 4), 'glTF')
  const gltf = JSON.parse(body.toString('utf8', 20, 20 + body.readUInt32LE(12)))
  assert.ok(gltf.extensionsUsed.includes('LUMA_river'))
  const rivers = gltf.nodes.filter(node => node.extensions?.LUMA_river)
  assert.equal(rivers.length, 1)
  const { rise, run } = rivers[0].extensions.LUMA_river
  assert.ok(rise > 0 && run > 0)
  const mesh = gltf.meshes[rivers[0].mesh]
  assert.equal(mesh.primitives.length, 1)
  const { POSITION, TEXCOORD_0, COLOR_0 } = mesh.primitives[0].attributes
  const surface = gltf.accessors[POSITION]
  assert.equal(surface.min[1], 0)
  assert.ok(Math.abs(surface.max[1] - rise) < 0.002)
  assert.ok(surface.min[2] <= -run && surface.max[2] > 0)
  const flow = gltf.accessors[TEXCOORD_0]
  const foam = gltf.accessors[COLOR_0]
  assert.equal(flow.type, 'VEC2')
  assert.equal(flow.componentType, 5126)
  assert.equal(foam.type, 'VEC4')
  assert.equal(foam.normalized, true)
  assert.equal(flow.count, surface.count)
  assert.equal(foam.count, surface.count)
})

test('sea loads one bathymetry grid with submerged and dry cells', async () => {
  const path = 'assets/nature/seabed.glb'
  const models = await demoModels(15)
  assert.equal(models.filter(model => model === path).length, 1)
  const { type, body } = await resource('/' + path)
  assert.equal(type, 'model/gltf-binary')
  assert.equal(body.toString('ascii', 0, 4), 'glTF')
  const gltf = JSON.parse(body.toString('utf8', 20, 20 + body.readUInt32LE(12)))
  assert.ok(gltf.extensionsUsed.includes('LUMA_sea'))
  const grids = gltf.nodes.filter(node => node.extensions?.LUMA_sea)
  assert.equal(grids.length, 1)
  const { primitives } = gltf.meshes[grids[0].mesh]
  assert.equal(primitives.length, 1)
  const [grid] = primitives
  assert.equal(grid.mode, 0) // POINTS, never triangles in the opaque pass
  assert.equal(grid.indices, undefined)
  const position = gltf.accessors[grid.attributes.POSITION]
  assert.equal(position.type, 'VEC3')
  assert.equal(position.componentType, 5126)
  assert.equal(position.count, 385 * 241)
  assert.ok(position.min[1] < 0 && position.max[1] > 0)
  assert.deepEqual([position.min[0], position.min[2]], [-24, -18])
  assert.deepEqual([position.max[0], position.max[2]], [24, 12])
})

test('open ocean uses one world-aligned marker without a shallow water grid', async () => {
  const path = 'assets/nature/ocean.glb'
  assert.deepEqual(await demoModels(16), [path])
  const { type, body } = await resource('/' + path)
  assert.equal(type, 'model/gltf-binary')
  assert.equal(body.toString('ascii', 0, 4), 'glTF')
  const gltf = JSON.parse(body.toString('utf8', 20, 20 + body.readUInt32LE(12)))
  assert.ok(gltf.extensionsUsed.includes('LUMA_ocean'))
  const markers = gltf.nodes.filter(node => node.extensions?.LUMA_ocean)
  assert.equal(markers.length, 1)
  const [marker] = markers
  assert.ok(gltf.scenes[gltf.scene].nodes.includes(gltf.nodes.indexOf(marker)))
  for (const key of ['mesh', 'matrix', 'translation', 'rotation', 'scale']) assert.equal(marker[key], undefined)
  assert.ok(!gltf.nodes.some(node => node.extensions?.LUMA_sea))
})

test('mountain valley loads the terrain once alongside the forest', async () => {
  const path = 'assets/nature/valley.glb'
  const models = await demoModels(17)
  assert.equal(models.filter(model => model === path).length, 1)
  assert.ok(models.includes('assets/nature/pine.glb'))
  const { type, body } = await resource('/' + path)
  assert.equal(type, 'model/gltf-binary')
  assert.equal(body.toString('ascii', 0, 4), 'glTF')
})

test('glass workshop loads a GLB with transmissive volume materials', async () => {
  const path = 'assets/atelier/still-life.glb'
  assert.ok((await demoModels(10)).includes(path))
  const { type, body } = await resource('/' + path)
  assert.equal(type, 'model/gltf-binary')
  assert.equal(body.toString('ascii', 0, 4), 'glTF')
  const gltf = JSON.parse(body.toString('utf8', 20, 20 + body.readUInt32LE(12)))
  assert.ok(gltf.materials.some(({ extensions }) =>
    extensions?.KHR_materials_transmission?.transmissionFactor > 0 &&
    extensions?.KHR_materials_volume?.thicknessFactor > 0))
})

test('finished workshop binds varnish masks and normalized tints to actual meshes', async () => {
  const { body } = await resource('/assets/atelier/still-life.glb')
  const gltf = JSON.parse(body.toString('utf8', 20, 20 + body.readUInt32LE(12)))
  const binary = 28 + body.readUInt32LE(12)
  const layers = new Set()
  let tinted = 0
  for (const { material, attributes } of gltf.meshes[0].primitives) {
    const coat = gltf.materials[material].extensions?.KHR_materials_clearcoat
    if (coat) {
      assert.ok(coat.clearcoatFactor > 0 && coat.clearcoatRoughnessFactor > 0)
      assert.notEqual(attributes.TEXCOORD_0, undefined)
      for (const layer of [coat.clearcoatTexture, coat.clearcoatRoughnessTexture]) {
        const image = gltf.images[gltf.textures[layer.index].source]
        const view = gltf.bufferViews[image.bufferView]
        const at = binary + view.byteOffset
        assert.ok(at + view.byteLength <= body.length)
        assert.equal(body.toString('ascii', at + 1, at + 4), 'PNG')
        layers.add(layer.index)
      }
    }
    if (attributes.COLOR_0 !== undefined) {
      const color = gltf.accessors[attributes.COLOR_0]
      assert.equal(color.count, gltf.accessors[attributes.POSITION].count)
      assert.equal(color.componentType, 5121)
      assert.equal(color.type, 'VEC4')
      assert.equal(color.normalized, true)
      const view = gltf.bufferViews[color.bufferView]
      const start = binary + view.byteOffset
      const data = body.subarray(start, start + view.byteLength)
      assert.equal(data.length, color.count * 4)
      assert.ok(data.some((value, i) => i % 4 !== 3 && value < 255))
      assert.ok(data.every((value, i) => i % 4 !== 3 || value === 255))
      tinted++
    }
  }
  assert.ok(layers.size >= 4 && tinted > 0)
})

test('workshop close-up changes only the camera', async () => {
  const start = runInNewContext(await readFile('dist/game.js', 'utf8'))
  const wide = start('{}', 10)(0)
  const detail = start('{}', 11)(0)
  for (const {i,op} of commands(wide)) {
    if (op !== 6) continue
    assert.equal(detail[i], 6)
    assert.notDeepEqual(wide.slice(i + 2, i + 15), detail.slice(i + 2, i + 15))
    wide.set(detail.slice(i + 2, i + 15), i + 2)
  }
  assert.deepEqual(wide, detail)
})

test('daylight and sunset keep camera and scenery fixed', async () => {
  const start = runInNewContext(await readFile('dist/game.js', 'utf8'))
  const day = start('{}', 7)(0)
  const sunset = start('{}', 8)(0)
  const sun = [...commands(day)].find(cmd => cmd.op === 4)?.i
  assert.ok(sun >= 0)
  assert.notDeepEqual(day.slice(sun + 2, sun + 5), sunset.slice(sun + 2, sun + 5))
  day.set(sunset.slice(sun + 2, sun + 5), sun + 2)
  assert.deepEqual(day, sunset)
})

test('the two light studies change only the off-camera reflector RGB', async () => {
  const start = runInNewContext(await readFile('dist/game.js', 'utf8'))
  const warm = start('{}', 4)(0)
  const cool = start('{}', 5)(0)
  assert.equal(warm.length, cool.length)
  const diff = Array.from(warm.keys()).filter(i => warm[i] !== cool[i])
  assert.deepEqual(diff, [4 * 16 + 9, 4 * 16 + 10, 4 * 16 + 11])
})

test('initial batch, only changed transforms, removal and idle', () => {
  let obj
  const tick = createScene(scene => {
    scene.ground()
    scene.sun()
    obj = scene.box({ size: [1, 2, 3], color: '#ff0000' })
    scene.sphere({ size: 2 })
  }, '{}')
  const data = tick(0)
  assert.equal(data.length, 80)
  assert.deepEqual([data[0], data[16], data[32], data[48], data[64]], [0, 3, 4, 1, 2])
  assert.deepEqual(Array.from(data.slice(57, 60)), [1, 0, 0])
  obj.set({ position: [9, 8, 7] })
  assert.deepEqual(Array.from(tick(0).slice(0, 8)), [7, obj.id, 9, 8, 7, 1, 2, 3])
  obj.remove()
  obj.remove()
  assert.deepEqual(Array.from(tick(0).slice(0, 2)), [8, obj.id])
  assert.throws(() => obj.set({ yaw: 0 }))
  assert.equal(tick(0).length, 0)
})

test('coalesces writes and snapshots reusable position vectors', () => {
  let box
  const position = [1, 2, 3]
  const tick = createScene(scene => {
    box = scene.box({ position })
    box.set({ yaw: 1 })
  }, '{}')
  assert.equal(tick(0).length, 32)
  box.set({ position, yaw: 1 })
  assert.equal(tick(0).length, 0)
  position[0] = 4
  box.set({ position })
  box.set({ size: 5 })
  box.set({ yaw: 2 })
  const batch = tick(0)
  assert.equal(batch.length, 16)
  assert.deepEqual(Array.from(batch.slice(2, 9)), [4, 2, 3, 5, 5, 5, 2])
})

test('body modes use the existing spawn header, including at 100 km, and idle in JS', () => {
  let ball, ground
  const point = [100000.0005, 3, 0]
  const tick = createScene(scene => {
    ground = scene.ground({ body: 'fixed' })
    scene.box({ body: 'dynamic' })
    ball = scene.sphere({ body: 'dynamic', position: point })
    ball.set({ size: [2, 2, 2] })
    scene.box({ body: 'fixed' })
    scene.sphere({ size: [2, 1, 1] })
  }, '{}')
  const packet = tick(0)
  assert.deepEqual([...commands(packet)].map(({ i }) => [packet[i], packet[i + 14]]),
    [[0, 0], [3, 1], [1, 2], [18, 2], [1, 1], [2, 0]])
  assert.equal(packet.length, 6 * 16 + 3)
  ground.set({ position: [0, 0, 0] })
  assert.equal(tick(1 / 60).length, 0)
  // Explicitly returning to the initial position must restart a falling body.
  ball.set({ position: point })
  const move = tick(1 / 60)
  assert.equal(move.length, 19)
  assert.deepEqual(Array.from(move.slice(0, 2)), [23, ball.id])
  assert.ok(Math.abs(move[2] + move[16] - point[0]) < 1e-8)
  assert.deepEqual(Array.from(move.slice(5, 8)), [2, 2, 2])
  assert.equal(move[14], 0)
  ball.remove()
  assert.deepEqual(Array.from(tick(0).slice(0, 2)), [8, ball.id])
})

test('fractional contact gaps survive local spawns and a compact edit becoming wide', () => {
  let tile
  const tick = createScene(scene => {
    scene.box({ body: 'fixed', position: [-0.96, 0.41, 1.21] })
    tile = scene.box({ body: 'dynamic' })
    scene.box({ position: [0.1, 0.2, 0.3] })
    tile.set({ position: [0.1, 1, 0] })
    tile.set({ position: [0.34, 1, 0] })
  }, '{}')
  const a = tick(0)
  assert.deepEqual([...commands(a)].map(({i}) => a[i]), [0, 17, 1, 1, 23])
  assert(Math.abs(a[18] + a[32] + 0.96) < 1e-13)
  const last = a.length - 19
  assert.equal(a[last + 14], 0)
  assert(Math.abs(a[last + 2] + a[last + 16] - 0.34) < 1e-13)
})

test('unsupported body modes and invalid poses fail before writing a command', () => {
  let ball
  const tick = createScene(scene => {
    assert.throws(() => scene.ground({ body: 'dynamic' }), /fixed/)
    assert.throws(() => scene.box({ body: 'kinematic' }), /body/)
    assert.throws(() => scene.model(undefined, { body: 'fixed' }), /Models/)
    assert.throws(() => scene.sphere({ body: 'fixed', size: [1, 1, 2] }), /diameter/)
    assert.throws(() => scene.box({ body: 'dynamic', size: 1e-60 }), /Float32/)
    assert.throws(() => scene.ground({ body: 'fixed', position: [1e40, 0, 0] }), /Float32/)
    ball = scene.sphere({ body: 'dynamic', position: [1, 2, 3] })
  }, '{}')
  assert.equal(tick(0).length, 32)
  assert.throws(() => ball.set({ position: [4, 5, 6], size: [1, 2, 1] }), /diameter/)
  assert.throws(() => ball.set({ position: [NaN, 0, 0] }), /Float32/)
  assert.throws(() => ball.set({ yaw: 1e40 }), /yaw/)
  assert.throws(() => ball.set({ size: 1e40 }), /Float32/)
  assert.equal(tick(0).length, 0)
  ball.set({ yaw: 0.5 })
  ball.set({ size: 3 })
  assert.throws(() => ball.set({ size: 1e-60 }), /Float32/)
  const move = tick(0)
  assert.equal(move.length, 16)
  assert.deepEqual(Array.from(move.slice(0, 9)), [7, ball.id, 1, 2, 3, 3, 3, 3, 0.5])
})

test('model path is UTF-8, next record starts after its last byte', () => {
  const path = 'assets/ışıltı 2/çığ.glb'
  const data = createScene(scene => {
    scene.model(path)
    scene.camera({ position: [1, 1, 1], fov: 60 })
  }, '{}')(0)
  const bytes = Buffer.from(path)
  assert.equal(data[31], bytes.length)
  assert.deepEqual(Array.from(data.slice(32, 32 + bytes.length)), Array.from(bytes))
  assert.equal(data[32 + bytes.length], 6)
  assert.equal(data[32 + bytes.length + 14], 60)
})

test('model clips share the spawn packet and survive UTF-8 paths, growth and edits at 100 km', () => {
  const path = 'assets/gölet/turna.glb'
  const clip = 'Süzülüş 🪶 '.repeat(48)
  const x = 100000.0005
  let near, far
  const tick = createScene(scene => {
    near = scene.model(path, { animation: { clip: 'Walk' } })
    near.set({ yaw: 1 })
    far = scene.model(path, {
      position: [100000, 0, 1],
      animation: { clip, loop: false, start: 120.5, speed: 0 },
    })
    far.set({ position: [x, 2, 3] })
    near.set({ position: [-x, 1, 0] })
    near.set({ size: 2 })
    scene.sun()
  }, '{}')
  const packet = tick(0)
  const records = [...commands(packet)]
  assert.deepEqual(records.map(({ i }) => packet[i]), [0, 5, 9, 21, 9, 23, 4])
  const text = ({ path, i }) => Buffer.from(packet.subarray(path, path + packet[i + 15])).toString()
  assert.deepEqual(records.slice(1, 5).map(text), [path, 'Walk', path, clip])
  for (const [index, id, start, speed, loop, name] of [
    [2, near.id, 0, 1, 1, 'Walk'], [4, far.id, 120.5, 0, 0, clip],
  ]) {
    const { i } = records[index]
    assert.deepEqual(Array.from(packet.slice(i, i + 16)),
      [9, id, start, speed, loop, ...Array(10).fill(0), Buffer.byteLength(name)])
  }
  assert.equal(packet[records[1].i + 8], 1)
  for (const [index, position] of [[3, x], [5, -x]]) {
    const { i } = records[index]
    assert.ok(Math.abs(packet[i + 2] + packet[i + 16] - position) < 1e-8)
  }
  assert.equal(packet[records[5].i + 5], 2)
  assert.equal(tick(1 / 60).length, 0)
  far.set({ yaw: 2 })
  const move = tick(1 / 60)
  assert.equal(move.length, 19)
  assert.deepEqual(Array.from(move.slice(0, 2)), [23, far.id])
})

test('invalid animation options fail before writing a model or allocating its ID', () => {
  const tick = createScene(scene => {
    for (const animation of [null, {}, { clip: '  ' }, { clip: 1 }, { clip: '', start: 1 }]) {
      assert.throws(() => scene.model(undefined, { animation }), /clip/)
    }
    const animation = { clip: 'Walk' }
    for (const spawn of [scene.box, scene.sphere, scene.ground]) {
      assert.throws(() => spawn({ animation }), /Only models/)
    }
    const spawn = options => scene.model(undefined, { animation: { ...animation, ...options } })
    assert.throws(() => spawn({ loop: 1 }), /boolean/)
    for (const value of [-1, NaN, Infinity, 1e40, null, '1']) {
      assert.throws(() => spawn({ speed: value }), /speed/)
      assert.throws(() => spawn({ start: value }), /start/)
    }
    assert.equal(scene.box().id, 1)
  }, '{}')
  assert.equal(tick(0).length, 32)
})

test('play is model-only, accepts a first clip after spawn and tracks each target independently', () => {
  let lead, second
  const path = 'assets/animation/crane.glb'
  const tick = createScene(scene => {
    for (const obj of [scene.box(), scene.sphere(), scene.ground()]) assert.ok(!('play' in obj))
    lead = scene.model(path, { animation: { clip: 'Flight' } })
    second = scene.model(path)
    lead.play('Flight')
  }, '{}')
  assert.deepEqual([...commands(tick(0))].map(({ op }) => op), [0, 1, 2, 3, 5, 9, 5])
  second.play('Flight')
  second.play('Flight', { fade: 0 })
  const first = tick(1 / 60)
  assert.deepEqual(Array.from(first), [10, second.id, Math.fround(.35), ...Array(12).fill(0), 6, ...Buffer.from('Flight')])
  lead.play('Glide', { fade: 0 })
  second.play('Glide', { fade: .5 })
  const both = tick(1 / 60)
  assert.deepEqual([...commands(both)].map(({ i }) => Array.from(both.slice(i, i + 3))),
    [[10, lead.id, 0], [10, second.id, .5]])
  lead.play('Glide')
  second.play('Glide', { fade: 1 })
  assert.equal(tick(1 / 60).length, 0)
  lead.remove()
  assert.throws(() => lead.play('Glide'), /removed/)
  assert.throws(() => lead.play('Flight'), /removed/)
  assert.deepEqual([...commands(tick(0))].map(({ op }) => op), [8])
})

test('a discarded update retries play without invalidating previously delivered targets', () => {
  let lead, second
  const tick = createScene(scene => {
    lead = scene.model(undefined, { animation: { clip: 'Flight' } })
    second = scene.model()
    second.play('Flight')
    scene.onUpdate(({ time }) => {
      if (time === 1) {
        lead.play('Landing')
        lead.play('Glide')
        second.play('Glide')
        throw new Error('discard this frame')
      }
      if (time === 2) throw new Error('unrelated failure')
      if (time >= 3) {
        lead.play('Glide', { fade: .25 })
        lead.play('Glide')
        second.play('Flight')
      }
    })
  }, '{}')
  tick(0)
  assert.throws(() => tick(1 / 60, 1), /discard this frame/)
  assert.throws(() => tick(1 / 60, 2), /unrelated failure/)
  const retry = tick(1 / 60, 3)
  assert.deepEqual(Array.from(retry), [10, lead.id, .25, ...Array(12).fill(0), 5, ...Buffer.from('Glide')])
  assert.equal(tick(1 / 60, 4).length, 0)
})

test('interrupted transitions keep order across coalesced transforms and UTF-8 buffer growth', () => {
  const path = 'assets/gölet/turna.glb', glide = 'Süzülüş 🪶'.repeat(48)
  const x = 100000.0005
  const tick = createScene(scene => {
    const bird = scene.model(path, { animation: { clip: 'Flight' } })
    bird.play(glide, { fade: 123.5 })
    bird.set({ yaw: 1 })
    bird.play('Flight', { fade: 0 })
    bird.set({ position: [x, 1, 2] })
    bird.play(glide)
    bird.set({ size: 2 })
    bird.play(glide)
    scene.sun()
  }, '{}')
  const data = tick(0)
  const records = [...commands(data)]
  assert.deepEqual(records.map(({ i }) => data[i]), [0, 5, 9, 10, 10, 23, 10, 4])
  const text = ({ i, path }) => Buffer.from(data.subarray(path, path + data[i + 15])).toString()
  assert.deepEqual(records.filter(({ op }) => [5, 9, 10].includes(op)).map(text),
    [path, 'Flight', glide, 'Flight', glide])
  for (const [index, fade, clip] of [[3, 123.5, glide], [4, 0, 'Flight'], [6, .35, glide]]) {
    const { i } = records[index]
    assert.deepEqual(Array.from(data.slice(i, i + 16)),
      [10, 1, Math.fround(fade), ...Array(12).fill(0), Buffer.byteLength(clip)])
  }
  assert.equal(data[records[1].i + 8], 1)
  const move = records[5].i
  assert.ok(Math.abs(data[move + 2] + data[move + 16] - x) < 1e-8)
  assert.deepEqual(Array.from(data.slice(move + 5, move + 9)), [2, 2, 2, 1])
})

test('invalid play requests leave the packet and the previous target intact', () => {
  let bird
  const tick = createScene(scene => { bird = scene.model(undefined, { animation: { clip: 'Flight' } }) }, '{}')
  tick(0)
  for (const clip of [undefined, null, '', '  ', 1]) assert.throws(() => bird.play(clip), /clip/)
  for (const options of [null, [], .35]) assert.throws(() => bird.play('Glide', options), /options/)
  for (const fade of [-.1, NaN, Infinity, 1e40, null, '0.35']) {
    assert.throws(() => bird.play('Glide', { fade }), /fade/)
  }
  assert.throws(() => bird.play('Flight', { fade: -1 }), /fade/)
  bird.play('Flight')
  assert.equal(tick(0).length, 0)
  bird.play('Glide')
  assert.deepEqual([...commands(tick(0))].map(({ op }) => op), [10])
})

const machine = () => ({
  initial: 'bekle',
  states: { bekle: 'Bekle 🪶', uç: 'Uçuş' },
  transitions: [
    { from: 'bekle', to: 'uç', when: { speed: { gt: .1 }, interacting: false }, fade: .35, priority: 2, exitTime: .6 },
    { from: 'uç', to: 'bekle', when: { speed: { lte: .1 } } },
  ],
})

function animationRecords(packet) {
  return [...commands(packet)].map(({ i, op, path }) => {
    const size = packet[i + 15]
    const text = Buffer.from(packet.subarray(path, path + size)).toString()
    if (op >= 36 && op <= 38) {
      assert.deepEqual(Array.from(packet.slice(i + 2, i + 15)), Array(13).fill(0))
      assert.equal(size, Buffer.byteLength(text))
      if (op === 38) assert.equal(size, 0)
      else return [op, packet[i + 1], JSON.parse(text)]
    }
    if (op === 10) return [op, packet[i + 1], text]
    return [op, packet[i + 1]]
  })
}

test('N03 · Bir kez kurulan tanım ve değişen parametreler her modele ayrı iletilir', () => {
  let bird, first, second
  const tick = createScene(scene => {
    const definition = machine()
    bird = scene.model('assets/turna.glb', { position: [100000.0005, 0, 0] })
    first = bird.animator(definition)
    second = scene.model().animator(definition)
    definition.states.uç = 'Başka'
    definition.transitions.length = 0
    first.set({})
    first.set({ speed: 0, interacting: false })
    first.resume()
    second.set({ speed: 2, interacting: true })
  }, '{}')
  assert.deepEqual(animationRecords(tick(0)), [
    [0, 0], [5, 1], [36, 1, machine()], [5, 2], [36, 2, machine()], [37, 2, { speed: 2, interacting: true }],
  ])
  first.set({ speed: 2, interacting: false })
  first.set({ speed: 2 })
  second.set({ speed: 2, interacting: false })
  assert.deepEqual(animationRecords(tick(.1)), [[37, 1, { speed: 2 }], [37, 2, { interacting: false }]])
  bird.play('Bekle 🪶')
  bird.play('Bekle 🪶')
  first.set({ interacting: true })
  first.set({ speed: 0, interacting: true })
  first.resume()
  first.resume()
  bird.play('Bekle 🪶')
  assert.deepEqual(animationRecords(tick(.1)), [
    [10, 1, 'Bekle 🪶'], [37, 1, { interacting: true }], [37, 1, { speed: 0 }], [38, 1], [10, 1, 'Bekle 🪶'],
  ])
  first.set({ speed: 0, interacting: true })
  second.set({ speed: 2 })
  assert.equal(tick(.1).length, 0)
  bird.remove()
  assert.throws(() => first.set({ speed: 1 }), /removed/)
  assert.throws(() => first.resume(), /removed/)
  assert.throws(() => bird.animator(machine()), /removed/)
  assert.deepEqual(animationRecords(tick(.1)), [[8, 1]])
})

test('N03 · Atılan karedeki parametre ve denetim değişiklikleri yeniden iletilir', () => {
  const tick = createScene(scene => {
    const bird = scene.model()
    const controller = bird.animator(machine())
    scene.onUpdate(({ time }) => {
      if (time < 1) return
      if (time < 3) {
        controller.set({ speed: 2 })
        bird.play('Uçuş')
      } else {
        controller.resume()
        controller.set({ speed: 0 })
        controller.set({ interacting: true })
      }
      if (time === 1 || time === 3) throw Error('discard')
    })
  }, '{}')
  tick(0)
  assert.throws(() => tick(.1, 1), /discard/)
  assert.deepEqual(animationRecords(tick(.1, 2)), [[37, 1, { speed: 2 }], [10, 1, 'Uçuş']])
  assert.throws(() => tick(.1, 3), /discard/)
  assert.deepEqual(animationRecords(tick(.1, 4)), [[38, 1], [37, 1, { speed: 0 }], [37, 1, { interacting: true }]])
  assert.equal(tick(.1, 5).length, 0)
})

test('N03 · Çakışan oynatma, geç kurulum ve geçersiz tanım komut üretmez', () => {
  let late
  const tick = createScene(scene => {
    assert.ok(!('animator' in scene.box()))
    const initial = scene.model(undefined, { animation: { clip: 'Idle' } })
    const manual = scene.model()
    manual.play('Idle')
    for (const model of [initial, manual]) assert.throws(() => model.animator(machine()), /before any playback/)
    late = scene.model()
    const bird = scene.model()
    const definition = machine()
    const rule = definition.transitions[0]
    const invalidRule = patch => ({ ...definition, transitions: [{ ...rule, ...patch }] })
    for (const config of [
      null, [], {}, { ...definition, unknown: true }, { ...definition, states: {} },
      { ...definition, states: { bekle: '  ' } }, { ...definition, initial: 'toString' },
      { ...definition, transitions: null }, { ...definition, transitions: Array(1) },
      invalidRule({ from: 'unknown' }), invalidRule({ to: 'bekle' }), invalidRule({ from: 'constructor' }),
      invalidRule({ when: null }), invalidRule({ when: undefined }), invalidRule({ when: {}, exitTime: undefined }),
      invalidRule({ when: { speed: { gt: .1, lt: 1 } } }), invalidRule({ when: { speed: { eq: 0 } } }),
      invalidRule({ when: { speed: {} } }), invalidRule({ when: { interacting: 1 } }),
      invalidRule({ when: { foo: true } }), invalidRule({ name: 'extra' }),
      invalidRule({ priority: .5 }), invalidRule({ priority: 65536 }), invalidRule({ exitTime: 1.1 }),
    ]) assert.throws(() => bird.animator(config))
    const invalid = [-1, NaN, Infinity, 1e40, null, '1']
    for (const value of invalid) {
      for (const key of ['priority', 'fade', 'exitTime']) assert.throws(() => bird.animator(invalidRule({ [key]: value })))
      assert.throws(() => bird.animator(invalidRule({ when: { speed: { lt: value } } })))
    }
    const animator = bird.animator(definition)
    assert.throws(() => bird.animator(definition), /once/)
    for (const patch of [null, [], { unknown: 1 }, { speed: 1, interacting: 1 }, ...invalid.map(speed => ({ speed }))]) {
      assert.throws(() => animator.set(patch))
    }
    animator.set({ speed: 0, interacting: false })
  }, '{}')
  assert.throws(() => late.animator(machine()), /setup/)
  assert.deepEqual([...commands(tick(0))].map(r => r.op), [0, 1, 5, 9, 5, 10, 5, 5, 36])
})

test('N03 · Durum, geçiş ve UTF-8 sınırları ayrı doğrulanır', () => {
  const name = 'ü'.repeat(64)
  const states = Object.fromEntries(Array.from({ length: 63 }, (_, i) => ['s' + i, 'Clip' + i]))
  states[name] = name
  const rule = { from: 's0', to: 's1', when: {}, exitTime: 1, priority: 65535, fade: 0 }
  const transitions = Array(256).fill(rule)
  transitions[0] = { ...rule, when: { speed: { gte: 0 } }, exitTime: 0 }
  transitions[1] = { ...rule, when: { speed: { lt: 1 } } }
  const definition = { initial: name, states, transitions }
  const tick = createScene(scene => {
    const bird = scene.model()
    for (const patch of [
      { states: { ...states, extra: 'Clip' } }, { transitions: [...transitions, rule] },
      { states: { ...states, s0: name + '!' } }, { states: { [name + '!']: 'Clip' } },
      { states: { ...states, s1: '\ud800' } },
    ]) assert.throws(() => bird.animator({ ...definition, ...patch }))
    bird.animator(definition)
    const second = scene.model()
    const to = 's'.repeat(22)
    const long = { ...definition, states: { [name]: name, [to]: 'Clip' },
      transitions: Array(256).fill({ ...rule, from: name, to, when: { speed: { gt: 0 }, interacting: true } }) }
    long.states[to] += 'X'.repeat(65536 - Buffer.byteLength(JSON.stringify(long)))
    assert.ok(JSON.stringify(long).length < 65536)
    assert.equal(Buffer.byteLength(JSON.stringify(long)), 65536)
    const overflow = { ...long, states: { ...long.states, [to]: long.states[to] + '!' } }
    assert.throws(() => second.animator(overflow), /64 KiB/)
    second.animator(long)
  }, '{}')
  const packet = tick(0)
  assert.equal(packet[[...commands(packet)].at(-1).i + 15], 65536)
  assert.deepEqual(animationRecords(packet).slice(0, 3), [[0, 0], [5, 1], [36, 1, definition]])
})

test('sound commands share the packet and separate path and clip by UTF-8 byte count', () => {
  const path = 'assets/gölet/rüzgâr 1.wav', clip = 'Süzülüş 🪶'.repeat(48)
  let bird, box
  const tick = createScene(scene => {
    bird = scene.model(undefined, { position: [100000.0005, 2, 3] })
    box = scene.box()
    scene.sound('sazlık.WAV', { loop: true })
    scene.sound(path, { follow: bird, clip })
    scene.sound('taş.wav', { follow: box })
    scene.sound('assets/music/intro.wav')
    bird.set({ yaw: 1 })
    scene.sun()
    scene.onUpdate(({ time }) => {
      if (time === 1) scene.sound('step.wav', { follow: box, loop: true })
    })
  }, '{}')
  const packet = tick(0)
  const records = [...commands(packet)]
  assert.deepEqual(records.map(({ i }) => packet[i]), [0, 21, 1, 11, 11, 11, 11, 4])
  assert.equal(packet[records[1].i + 8], 1)
  const sound = (file, id = 0, repeat = 0, name = '') => {
    const bytes = Buffer.from(file + name)
    return [11, id, repeat, Buffer.byteLength(name), ...Array(11).fill(0), bytes.length, ...bytes]
  }
  assert.deepEqual(Array.from(packet.subarray(records[3].i, records[7].i)), [
    ...sound('assets/audio/sazlık.WAV', 0, 1),
    ...sound(path, bird.id, 0, clip),
    ...sound('assets/audio/taş.wav', box.id),
    ...sound('assets/music/intro.wav'),
  ])
  assert.equal(tick(1/60).length, 0)
  assert.deepEqual(Array.from(tick(1/60, 1)), sound('assets/audio/step.wav', box.id, 1))
  bird.set({ position: [100000.001, 2, 3] })
  bird.play(clip)
  assert.deepEqual([...commands(tick(1/60, 2))].map(({ op }) => op), [7, 10])
  assert.equal(tick(1/60, 3).length, 0)
})

test('invalid sounds cannot target a foreign or removed entity or leave a partial command', () => {
  let foreign
  createScene(scene => { foreign = scene.model() }, '{}')
  const tick = createScene(scene => {
    const bird = scene.model(), box = scene.box()
    assert.equal(foreign.id, bird.id)
    for (const path of [null, 1, '', '.wav', 'bird.mp3', '/a.wav', 'foo/a.wav', 'https://a.wav',
      'assets/../a.wav', 'assets/./a.wav', 'assets//a.wav', 'assets/.wav', 'assets/ a.wav',
      'a.wav ', 'a\\b.wav', 'a:b.wav', 'a\0b.wav', 'a\u0085b.wav', '%2e.wav', 'a?b.wav', 'a#b.wav']) {
      assert.throws(() => scene.sound(path), /path/i)
    }
    for (const options of [null, [], true]) assert.throws(() => scene.sound('a.wav', options), /options/)
    for (const loop of [null, 1, 'true']) assert.throws(() => scene.sound('a.wav', { loop }), /loop/)
    for (const clip of [null, '', '  ', 0]) assert.throws(() => scene.sound('a.wav', { follow: bird, clip }), /clip/)
    for (const follow of [undefined, box]) {
      assert.throws(() => scene.sound('a.wav', { follow, clip: 'Flight' }), /model/i)
    }
    for (const loop of [false, true]) {
      assert.throws(() => scene.sound('a.wav', { follow: bird, clip: 'Flight', loop }), /loop/)
    }
    bird.remove()
    for (const follow of [null, foreign, bird, { ...box }, { id: box.id }]) {
      assert.throws(() => scene.sound('a.wav', { follow }), /follow/)
    }
    assert.equal(scene.sphere().id, 3)
  }, '{}')
  assert.deepEqual([...commands(tick(0))].map(({ op }) => op), [0, 5, 1, 8, 2])
})

test('flight binds two wing tracks and two ambient loops only once on either camera route', async () => {
  const { bundle, inspect, inspectRoute } = await import('../scripts/check-flight.mjs')
  const { createScene, flight } = await bundle()
  for (const distance of [0, 100000]) {
    for (const paused of [false, true]) {
      const tick = createScene(scene => flight(scene, distance, paused), '{}')
      const { assets, birds } = inspect(tick(0), paused)
      assert.ok([...assets].every(path => path.endsWith('.glb')))
      inspectRoute(tick(1/60, 1/60), birds, distance, 1)
      const switchClip = tick(1/60, 2)
      assert.deepEqual([...commands(switchClip)].map(({ op }) => op), [10, 7, 7, 6])
    }
  }
})

test('update gets input and restores explicit state from a JSON snapshot', () => {
  function setup(scene) {
    const obj = scene.box()
    scene.onUpdate(({ dt, input }) => {
      scene.state.yaw = (scene.state.yaw ?? 0) + dt * input.axis
      obj.set({ yaw: scene.state.yaw })
    })
  }
  const tick = createScene(setup, '{}')
  tick(0.5, 0, 0, 0, 0, 1)
  const next = createScene(setup, tick())
  assert.equal(next(0.25, 0, 0, 0, 0, 1)[24], 0.75)
})

test('large scene crosses the bridge once and uses stable IDs', () => {
  const tick = createScene(scene => {
    const boxes = Array.from({ length: 10000 }, () => scene.box())
    scene.onUpdate(({ time }) => {
      for (const box of boxes) box.set({ yaw: time })
    })
  }, '{}')
  assert.equal(tick(0, 0).length, 10001 * 16)
  const batch = tick(0.1, 1)
  assert.equal(batch.length, 10000 * 16)
  assert.equal(batch.at(-15), 10000)
  assert.equal(batch.at(-8), 1)
})

test('invalid parameters rejected before commands reach Rust', () => {
  assert.throws(() => createScene(scene => scene.box({ color: '#FFF' }), '{}'))
  assert.throws(() => createScene(scene => scene.sphere({ size: 0 }), '{}'))
  assert.throws(() => createScene(scene => scene.model('assets/../scene.glb'), '{}'))
  assert.throws(() => createScene(scene => scene.sun({ direction: [0, 0, 0] }), '{}'))
  assert.throws(() => createScene(scene => scene.box({ yaw: Infinity }), '{}')(0))
})

test('development routes resolve only from the declared static roots', async () => {
  assert.match((await resource('/')).type, /html/)
  assert.match((await resource('/app.js')).type, /javascript/)
  assert.match((await resource('/game.js?t=1')).type, /javascript/)
  assert.match((await resource('/reference/three.html')).type, /html/)
  assert.match((await resource('/three/three.module.js')).type, /javascript/)
  assert.match((await resource('/assets/sample.glb')).type, /gltf-binary/)
  await assert.rejects(resource('/assets/%2e%2e%2fCargo.toml'))
  assert.match((await resource('/compare/')).type, /html/)
  for (const id of ['metal', 'lantern', 'car', 'architecture', 'nature', 'studio', 'studio-blue', 'chrome']) {
    assert.ok(isGalleryFile(`ssr/${id}.png`))
    assert.ok(isGalleryFile(`static/${id}.png`))
  }
  for (const id of ['sky', 'sunset']) {
    assert.ok(isGalleryFile(`${id}.png`))
    assert.ok(isGalleryFile(`playwright/${id}.png`))
    assert.ok(isGalleryFile(`static/${id}.png`))
  }
  for (const mode of ['simple', 'dof']) {
    for (const id of ['metal', 'lantern', 'car', 'architecture', 'nature', 'studio', 'chrome', 'sky', 'hall', 'atelier']) {
      assert.ok(isGalleryFile(`${mode}/${id}.png`))
    }
    for (const id of ['studio-blue', 'sunset', 'sky-later', 'web']) {
      assert.ok(!isGalleryFile(`${mode}/${id}.png`))
    }
  }
  for (const file of ['chrome.png', 'playwright/chrome.png', 'ssgi/chrome.png', 'sky-later.png', 'hall.png', 'playwright/hall.png']) {
    assert.ok(isGalleryFile(file))
  }
  assert.ok(!isGalleryFile('before/hall.png'))
  for (const id of ['metal', 'chrome', 'atelier-detail', 'atelier', 'car', 'architecture', 'hall', 'studio']) {
    assert.ok(isGalleryFile(`light-before/${id}.png`))
  }
  await assert.rejects(resource('/compare/light-before/benchmark.txt'), /Invalid gallery path/)
  await assert.rejects(resource('/compare/light-before/nature.png'), /Invalid gallery path/)
  for (const mode of ['static', 'ssr', 'ssgi']) {
    for (const id of ['hall', 'atelier', 'atelier-detail']) {
      assert.ok(!isGalleryFile(`${mode}/${id}.png`))
    }
  }
  for (const id of ['atelier', 'atelier-detail']) {
    for (const prefix of ['', 'before/', 'playwright/']) {
      assert.ok(isGalleryFile(`${prefix}${id}.png`))
    }
  }
  for (const file of ['opaque/atelier.png', 'dof/atelier-detail.png',
    'wind-shadows/previous.png', 'wind-shadows/current.png']) {
    assert.ok(isGalleryFile(file))
  }
  assert.ok(!isGalleryFile('wind-shadows/other.png'))
  assert.ok(isGalleryFile('horizon/metal.png'))
  assert.ok(isGalleryFile('horizon/lantern.png'))
  await assert.rejects(resource('/compare/horizon/other.png'), /Invalid gallery path/)
  assert.ok(!isGalleryFile('simple/atelier-detail.png'))
  assert.ok(!isGalleryFile('opaque/atelier-detail.png'))
  await assert.rejects(resource('/compare/opaque/hall.png'), /Invalid gallery path/)
  await assert.rejects(resource('/compare/static/sky-later.png'), /Invalid gallery path/)
  await assert.rejects(resource('/compare/ssr/sky.png'), /Invalid gallery path/)
  await assert.rejects(resource('/compare/before/chrome.png'), /Invalid gallery path/)
  await assert.rejects(resource('/compare/ssr/benchmark.txt'), /Invalid gallery path/)
  await assert.rejects(resource('/compare/Luma.app/Contents/MacOS/Luma'), /Invalid gallery path/)
  await assert.rejects(resource('/compare/../Cargo.toml'))
  await assert.rejects(resource('/Cargo.toml'))
  await assert.rejects(resource('/reference/README.md'))
})

test('wide positions preserve movement and coalesce edits without moving UTF-8 paths', () => {
  let item, camera
  const point = [-80000.0001, 0.000123, 60000.123456]
  const path = 'assets/orman/çalı.glb'
  const tick = createScene(s => {
    item = s.model(path, { position: point })
    camera = s.camera
    s.sun({ direction: [1, 3, 2] })
  }, '{}')
  const unpack = (data,offset,n) => Array.from({length:n},(_,i)=>data[offset+2+i]+data[offset+16+i])
  const accurate = (actual,expected) => actual.forEach((x,i)=>assert.ok(Math.abs(x-expected[i])<1e-8))
  point[0] += .0005
  item.set({position: point})
  camera({position: point, target: [point[0], 0, 0]})
  const data = tick(1/60)
  assert.equal(data[16], 16+5)
  accurate(unpack(data,16,3),point)
  const next = 16+19+Buffer.byteLength(path)
  assert.equal(Buffer.from(data.slice(35,next)).toString(), path)
  assert.equal(data[next],4)
  assert.equal(data[next+16],16+6)
  accurate(unpack(data,next+16,6),[...point,point[0],0,0])
  assert.equal(data.length,next+16+22)
  point[0] += .0005
  item.set({position:point})
  point[0] -= .001
  item.set({position:point})
  const move = tick(1/60)
  assert.equal(move.length,19)
  accurate(unpack(move,0,3),point)
  assert.equal(tick(1/60).length,0)
})

test('precision follows the target even with a local camera and changing transforms', () => {
  const tick = createScene(s=>{
    const box=s.box()
    s.camera({position:[1,2,3],target:[100000.0005,1,0]})
    box.set({position:[100000.0005,0,0]})
    box.set({position:[2,3,4]})
    s.sun({direction:[500,1,1]})
  },'{}')
  const data=tick(0)
  assert.equal(data[32],22)
  assert.ok(Math.abs(data[37]+data[51]-100000.0005)<1e-8)
  assert.equal(data[54],23)
  assert.deepEqual(Array.from(data.slice(56,59)),[2,3,4])
  assert.deepEqual(Array.from(data.slice(70,73)),[0,0,0])
  assert.equal(data[73],4)
})

test('U05 K1 · veri kopyalanır, son istek saklanır ve yalnız başarılı kayıt okunur', () => {
  let api, action
  const tick = createScene(s => { api = s.save; s.onUpdate(() => action?.()) }, '{"temp":5}', '')
  const update = ack => tick(0,0,0,0,0,0,0,-1,-1,0,undefined,undefined,undefined,ack)
  assert.equal(api.status,'empty')
  update()
  const data = {level:2, label:'Kıyı 🎒', items:[false,null,{n:1}]}
  action = () => { api.clear(); api.write(data); data.level = 3 }
  const packet = update()
  assert.equal(api.status,'pending')
  assert.equal(api.read(),null)
  assert.deepEqual([...commands(packet)].map(c=>c.op),[40])
  assert.deepEqual(JSON.parse(Buffer.from(packet.slice(16)).toString()),{...data,level:2})
  action = undefined
  assert.equal(update('ok').length,0)
  assert.equal(api.status,'ready')
  const copy = api.read()
  copy.items[2].n = 8
  assert.equal(api.read().items[2].n,1)
  assert.deepEqual(JSON.parse(tick()),{temp:5})
  action = () => api.write({bad:true})
  update()
  action = undefined
  update('error')
  assert.equal(api.status,'error')
  assert.equal(api.read().level,2)
  action = () => api.clear()
  assert.equal(update().length,16)
  action = undefined
  update('ok')
  assert.equal(api.read(),null)
  assert.equal(api.status,'empty')
})

test('U05 K1 · eski kayıt ile sıcak durum ayrı, bozuk kayıt ve iptal edilen kare korunur', () => {
  let api, action
  const start = record => createScene(s => {
    api=s.save
    s.onUpdate(()=>action?.())
  },'{}',record)
  for(const raw of ['{','null','[1]','invalid','{"x":1e500}']) {
    start(raw)
    assert.equal(api.status,'invalid')
    assert.equal(api.read(),null)
  }
  const offline=start(undefined)
  api.write({n:5})
  assert.equal(api.status,'unavailable')
  assert.equal(offline(0).length,16)
  const tick=start('{"n":1}')
  tick(0)
  assert.equal(api.read().n,1)
  const cycle={}
  cycle.link=cycle
  let expanded={}, invoked=false
  for(let i=0;i<30;i++) expanded={a:expanded,b:expanded}
  const getter={get n(){invoked=true; return 1}}
  for (const bad of [null,3,[],cycle,expanded,getter,{[Symbol()]:1},Object.defineProperty({},'toJSON',{value(){invoked=true}}),
    {items:Object.assign([],{name:'extra'})},{n:NaN},{n:Infinity},{n:undefined},{f(){}},
    {s:'\ud800'},{list:new Array(1)},{date:new Date()},{n:'ğ'.repeat(8192)}]) {
    assert.throws(()=>api.write(bad))
  }
  assert.equal(invoked,false)
  action=()=>{api.write({n:2}); throw Error('iptal')}
  assert.throws(()=>tick(0),/iptal/)
  action=undefined
  assert.equal(tick(0).length,0)
  assert.equal(api.status,'ready')
  assert.equal(api.read().n,1)
})

test('U05 H1 · fizik pozu tek karede, uzak konum sıfırlaması ve eski pozun korunması', () => {
  let hero
  const tick = createScene(s=>{hero=s.character({position:[1,2,3]})},'{}')
  assert.deepEqual(hero.position,[1,2,3])
  const update = () => tick(1/60,0,0,0,0,0,0,-1,-1,0,undefined,undefined,'[1,2,-3,4.5,true]')
  update()
  assert.equal(hero.distance,0)
  assert.equal(update().length,0)
  assert.deepEqual(hero.position,[1,2,-3])
  assert.equal(hero.distance,4.5)
  assert(hero.grounded)
  assert.throws(()=>{hero.position[2]=1})
  for (const v of [null,[],[1,2,NaN],[Infinity,0,0]]) assert.throws(()=>hero.reset(v))
  hero.reset([60000.001,0,-80000.002])
  const p=update()
  assert.equal(p.length,19)
  assert.equal(p[0],39+16)
  assert(Math.abs(p[2]+p[16]-60000.001)<1e-8)
  assert(Math.abs(p[4]+p[18]+80000.002)<1e-8)
  assert.equal(update().length,0)
})

test('pointLight and spotLight encode wire opcodes, 100km precision, target aim, updates and removal', () => {
  let lamp, spot
  const farX = 100000.0005
  const tick = createScene(scene => {
    lamp = scene.pointLight({ position: [farX, 2, -1], color: '#ff8040', intensity: 12, range: 15 })
    spot = scene.spotLight({ position: [0, 4, 2], target: [0, 0, 0], color: '#40a0ff', intensity: 25, range: 20, angle: 30, penumbra: 0.4 })
  }, '{}')
  const first = tick(0)
  // Reset (16) + wide pointLight (19) + spotLight (16) = 51 floats
  assert.equal(first.length, 51)
  assert.equal(first[16], 33 + 16)
  assert.equal(first[17], lamp.id)
  assert.ok(Math.abs(first[18] + first[32] - farX) < 1e-8)
  assert.equal(first[24], 15)
  assert.equal(first[28], 12)
  assert.equal(first[35], 34)
  assert.equal(first[36], spot.id)
  const len = Math.hypot(first[40], first[41], first[42])
  assert.ok(Math.abs(len - 1) < 1e-5)
  assert.ok(first[41] < 0 && first[42] < 0)
  assert.ok(Math.abs(first[48] - 30 * Math.PI / 180) < 1e-5)
  assert.ok(Math.abs(first[49] - 0.4) < 1e-5)

  lamp.set({ intensity: 4, range: 6 })
  spot.remove()
  const next = tick(1 / 60)
  assert.equal(next[0], 33 + 16)
  assert.equal(next[12], 4)
  assert.equal(next[19], 35)
  assert.equal(next[20], spot.id)
  assert.throws(() => spot.set({ intensity: 1 }), /removed/)
  assert.throws(() => createScene(s => s.pointLight({ intensity: -1 }), '{}'), /intensity/)
  assert.throws(() => createScene(s => s.pointLight({ range: 0 }), '{}'), /range/)
  assert.throws(() => createScene(s => s.spotLight({ direction: [0, 0, 0] }), '{}'), /nonzero/)
  assert.throws(() => createScene(s => s.spotLight({ angle: 95 }), '{}'), /angle/)
  assert.throws(() => createScene(s => s.spotLight({ penumbra: 2 }), '{}'), /penumbra/)
})

test('rejected light edits leave both the queue and the next partial update unchanged', () => {
  let beam
  const position = [100000.0001, 3, 0]
  const tick = createScene(scene => {
    beam = scene.spotLight({ position, angle: 45, direction: [1, 0, 0] })
  }, '{}')
  const before = tick(0).slice(16)
  assert.equal(before[0], 34 + 16)
  position[0] = 12
  for (const edit of [
    {position: [0, 1, 0], color: '#ff0000', intensity: -1},
    {range: 1e-48}, {direction: new Array(3)}, {target: [4, 2, 1], angle: 89.2},
    {direction: [0, 0, 0]}, {angle: '45'}, {angle: .9}, {position: [1,,3]},
    {angle: 30, penumbra: Infinity},
  ]) assert.throws(() => beam.set(edit), RangeError)
  beam.set({intensity: 1})
  before[12] = 1
  assert.deepEqual(tick(1 / 60), before)
  beam.remove()
  beam.remove()
  assert.equal(tick(1 / 60).length, 16)
})

test('opt-in local shadows preserve original light packets and reject partial edits atomically', () => {
  let point, spot
  const tick = createScene(s => {
    point = s.pointLight({ position: [100000.00048828125, 2, 1], shadow: true })
    spot = s.spotLight({ shadow: true })
  }, '{}')
  const packet = tick(.01)
  assert.equal(packet.length, 51)
  assert.equal(packet[16], 41 + 16)
  assert.equal(packet[32], .00048828125)
  assert.equal(packet[35], 42)
  assert.throws(() => point.set({ shadow: 'true', position: [0,0,0] }), /boolean/)
  assert.throws(() => spot.set({ shadow: false, angle: -1 }), /angle/)
  point.set({ intensity: 4 })
  spot.set({ color: '#ffffee' })
  const next = tick(.01)
  assert.equal(next[0], 41 + 16)
  assert.equal(next[2], 100000)
  assert.equal(next[19], 42)
  point.set({ shadow: false })
  spot.set({ shadow: false })
  const off = tick(.01)
  assert.equal(off[0], 33 + 16)
  assert.equal(off[19], 34)
  for (const shadow of [1, 0, 'yes', null, []])
    assert.throws(() => createScene(s => s.spotLight({ shadow }), '{}'), /boolean/)
})

test('manual camera changes only the controls field, including remote targets, and retains input', () => {
  for (const x of [1,100000.1234]) {
    const pose = {position: [x,1,0], target: [x,0,0], fov: 32}
    const auto = createScene(s => s.camera(pose), '{}')(0)
    let last, ticks = 0
    const step = createScene(s => {
      s.camera({...pose,controls:'manual'})
      s.onUpdate(({input}) => {
        last = [input.orbitX,input.orbitY,input.zoom,input.axis]
        if (++ticks === 3) s.camera(pose)
      })
    }, '{}')
    const first = step(.02,0,12,-2,33,.1)
    assert.deepEqual(last, [12,-2,33,.1])
    const expected = auto.slice()
    expected[16+8] = 1
    assert.deepEqual(first, expected)
    assert.equal(step(.02).length,0)
    assert.deepEqual(step(.02),auto.slice(16))
    for (const controls of [null, true, 'invalid']) {
      assert.throws(() => createScene(s => s.camera({...pose,controls}), '{}'), /camera controls/)
    }
  }
})

test('camera settings preserve the header and both residuals, and reset per pose', () => {
  for (const x of [1,100000.1234]) {
    const pose = {position:[x,1,4], target:[x,0,0], controls:'manual'}
    const old = createScene(s => s.camera(pose), '{}')(0)
    const current = createScene(s => {
      s.camera({...pose, look:'natural', exposureEV:-.5, focusDistance:1.25, fStop:2.8})
      s.onUpdate(({time}) => { if (time > 0) s.camera(pose) })
    }, '{}')
    const expected = old.slice()
    expected.set([1.25,2.8,-.5,1,1],16+9)
    assert.deepEqual(current(0,0),expected)
    assert.deepEqual(current(.02,.02),old.slice(16))
    for (const [prop,low,high] of [['focusDistance',.01,1e6], ['fStop',.7,64], ['exposureEV',-8,8]]) {
      const withValue = value => createScene(s => s.camera({...pose,[prop]:value}), '{}')(0)
      for (const v of [null,NaN,Infinity,'1',low-.01,high+.01]) {
        assert.throws(() => withValue(v), new RegExp(prop))
      }
      for (const v of [low,high]) assert.equal(withValue(v).length,old.length)
    }
    for (const look of [false,null,'old']) {
      assert.throws(() => createScene(s => s.camera({...pose,look}), '{}'), /camera look/)
    }
  }
})

test('document mounts use stable keys and independent lifetimes for nodes and vehicles', () => {
  const source = JSON.stringify({schema:1,nodes:[
    {id:'room',name:'Oda'},
    {id:'chair',parent:'room',mesh:'box',material:{color:'#efb851'}},
    {id:'lamp',parent:'room',light:{shadow:true}},
    {id:'coupe',vehicle:{transmission:{ratios:[3.7,2.3]}}},
  ]})
  let level,second,chair,car,independent,scene
  const frame=createScene(s=>{
    scene=s
    level=s.load('main')
    second=s.load('main')
    chair=level.node('chair')
    car=level.vehicle('coupe')
    independent=s.box()
  },'{}',undefined,{main:source})
  assert.equal(chair.parent,'room')
  assert.equal(chair.objectId,2)
  assert.equal(level.node('lamp').lightId,3)
  assert.equal(level.node('lamp').components.light.shadow,true)
  assert.equal(level.node('room').name,'Oda')
  assert.equal(car.id,4)
  assert.notEqual(second.node('chair').objectId,chair.objectId)
  assert.notEqual(second.vehicle('coupe').id,car.id)
  assert.equal(independent.id,25)
  assert.throws(()=>level.vehicle('chair'),/Unknown vehicle/)
  assert.throws(()=>level.node('missing'),/Unknown node/)
  assert.throws(()=>scene.load('main'),/during setup/)
  assert.throws(()=>{chair.components.material.color='#000000'},TypeError)
  assert.throws(()=>car.drive({gear:3}),/Invalid vehicle input/)
  assert.equal(car.telemetry,undefined)
  const first=frame(0)
  assert.deepEqual([...commands(first)].map(c=>c.op),[0,43,43,1])
  const restore = [100_000.0000321,0,1]
  chair.set({position:restore})
  restore.fill(0)
  assert.equal(chair.transform.position[0],100_000.0000321)
  assert.deepEqual(second.node('chair').transform.position,[0,0,0])
  car.drive({throttle:.75,steer:-.32,clutch:.25,handbrake:true})
  car.reset()
  const pose=JSON.stringify({character:null,vehicles:{4:{speed:-3.8,gear:-1,rpm:1500,wheels:[{load:1300}]}}})
  const packet=frame(1/60,0,0,0,0,0,0,-1,-1,0,undefined,undefined,pose)
  assert.deepEqual([...commands(packet)].map(c=>c.op),[45,47,64])
  assert.equal(car.rpm,1500)
  assert.equal(car.speed,-3.8)
  assert.equal(car.gear,-1)
  assert.equal(car.wheels[0].load,1300)
  level.unload()
  level.unload()
  for(const f of [()=>level.node('room'),()=>chair.objectId,()=>chair.components,()=>chair.set({}),
    ()=>car.drive({}),()=>car.reset(),()=>car.gear,()=>level.vehicle('coupe')]){
    assert.throws(f,/Unloaded/)
  }
  second.vehicle('coupe').drive({brake:1})
  independent.set({position:[0,3,0]})
  assert.deepEqual([...commands(frame(1/60))].map(c=>c.op),[44,47,7])
  assert.equal(frame(1/60).length,0)
})

test('unmount only releases cameras owned by that instance', () => {
  const main=JSON.stringify({schema:1,nodes:[{id:'lens',camera:{}}]})
  const setup=f=>createScene(f,'{}',undefined,{main})
  assert.doesNotThrow(()=>setup(s=>{s.load('main').unload();s.character()}))
  assert.throws(()=>setup(s=>{s.load('main');s.load('main').unload();s.character()}),/controls the camera/)
  assert.throws(()=>setup(s=>{s.camera({position:[0,1,2]});s.load('main').unload();s.character()}),/controls the camera/)
  assert.throws(()=>setup(s=>s.load('../main')),/Missing scene/)
  assert.throws(()=>setup(s=>s.load('constructor')),/Missing scene/)
})

test('direct vehicles reserve attachments, forward precise resets and invalidate all controls', () => {
  let car,code
  const frame=createScene(s=>{
    car=s.vehicle({yaw:Math.PI,position:[0,1,0],wheels:[{}, {}, {}, {}, {}, {}]})
    code=s.sphere()
  },'{}')
  assert.equal(code.id,14)
  for(const value of [{gear:-2},{gear:7},{steer:2},{throttle:NaN},{brake:-.1},{handbrake:1.2},{clutch:Infinity}]){
    assert.throws(()=>car.drive(value),/Invalid vehicle input/)
  }
  assert.throws(()=>car.reset([NaN,1,2]),/Invalid vehicle reset/)
  assert.throws(()=>createScene(s=>s.vehicle({mass:Infinity}),'{}'),/Invalid vehicle setting/)
  assert.throws(()=>createScene(s=>s.vehicle({wheels:[{}]}),'{}'),/2 to 16 wheels/)
  car.drive({gear:0,throttle:0,steer:0,brake:1})
  car.reset([100_000.0000002,0,1],1.12)
  const packet=frame(0)
  const list=[...commands(packet)]
  assert.deepEqual(list.map(c=>c.op),[0,46,2,47,64])
  assert.equal(packet[list[1].i+2],13)
  const record=list.at(-1)
  const text=new TextDecoder().decode(Uint8Array.from(packet.subarray(record.path)))
  assert.deepEqual(JSON.parse(text),{position:[100_000.0000002,0,1],rotation:[0,1.12,0]})
  car.remove()
  car.remove()
  assert.throws(()=>car.reset(),/Removed vehicle/)
  assert.throws(()=>car.wheels,/Removed vehicle/)
  assert.deepEqual([...commands(frame(1/60))].map(c=>c.op),[65])
})

test('interchangeable suspension links reserve slots in direct and mounted vehicles', () => {
  const link={model:'assets/rod.glb',chassis:[0,.3,0],hub:[-.1,0,0],length:.62,mount:'span',steer:true}
  const vehicle={wheels:[{center:[0,0,-1],links:[link,{...link,mount:'hub'}]}, {center:[0,0,1]}]}
  const main=JSON.stringify({schema:1,nodes:[{id:'car',vehicle}]})
  const frame=createScene(s=>{
    const car=s.vehicle(vehicle)
    const level=s.load('main')
    assert.equal(car.id,1)
    assert.equal(level.vehicle('car').id,8)
    assert.equal(level.node('car').components.vehicle.wheels[0].links[1].mount,'hub')
    assert.equal(s.box().id,15)
  },'{}',undefined,{main})
  const packet=frame(0)
  const record=[...commands(packet)][1]
  assert.equal(packet[record.i+2],7)
  const tooMany={wheels:[{links:Array(17).fill(link)},{}]}
  assert.throws(()=>createScene(s=>s.vehicle(tooMany),'{}'),/16 suspension links/)
})

test('vehicle audio and emissive bindings travel in the spawn packet or scene, never in drive inputs', () => {
  const audio={idle:'assets/motor.wav',throttle:'assets/drive.wav',throttleRpm:3530,
    skid:'assets/squeal.wav',impact:'assets/land.wav',volume:.6}
  const lamps={brake:{materials:['tail','fren'],on:30,off:1},reverse:{materials:['back']}}
  const vehicle={chassis:'assets/car.glb',audio,lamps}
  let level
  const main=JSON.stringify({schema:1,nodes:[{id:'car',vehicle}]})
  const frame=createScene(s=>{level=s.load('main');s.vehicle(vehicle)},'{}',undefined,{main})
  const packet=frame(0), spawn=[...commands(packet)].at(-1)
  assert.equal(spawn.op,46)
  assert.deepEqual(JSON.parse(new TextDecoder().decode(Uint8Array.from(packet.subarray(spawn.path)))).spec,vehicle)
  assert.deepEqual(level.node('car').components.vehicle,vehicle)
  level.vehicle('car').drive({brake:1})
  assert.deepEqual([...commands(frame(1/60))].map(c=>c.op),[47])
  for (const path of ['idle.wav','assets/../evil.wav','assets/not.mp3','/dev/data.wav'])
    assert.throws(()=>createScene(s=>s.vehicle({audio:{idle:path}}),'{}'), /WAV/)
  for (const bad of [{volume:1.21},{throttleRpm:0},{impact:'not-a-wave'}])
    assert.throws(()=>createScene(s=>s.vehicle({audio:bad}),'{}'))
  for (const bad of [{materials:[]},{materials:['tail']},{materials:['']},{materials:['逆'.repeat(65)]},{materials:['a'],on:257}])
    assert.throws(()=>createScene(s=>s.vehicle({...vehicle,lamps:{...lamps,reverse:bad}}),'{}'),/lamp/)
  assert.throws(()=>createScene(s=>s.vehicle({lamps}),'{}'),/chassis/)
})

test('body panels reserve stable slots, bind to each car and send only the opening and ID', () => {
  const door={id:'left',model:'assets/door.glb',upperModel:'assets/window.glb',
              pivot:[-.82,.14,-1.1],axis:[0,1,0],angleDeg:-63,seconds:.72}
  const roof={id:'roof',model:'assets/roof.glb',cutaway:true}
  const spec={panels:[door,roof]}
  const main=JSON.stringify({schema:1,nodes:[{id:'sedan',vehicle:spec}]})
  let a,b,level,marker
  const frame=createScene(s=>{
    a=s.vehicle(spec)
    level=s.load('main')
    b=level.vehicle('sedan')
    marker=s.box()
  },'{}',undefined,{main})
  assert.deepEqual([a.id,b.id,marker.id],[1,13,25])
  assert.equal(level.node('sedan').components.vehicle.panels[0].upperModel,door.upperModel)
  frame(0)
  door.id='invalidated'
  a.panel('left',.375)
  b.panel('left',1)
  const packet=frame(1/60), records=[...commands(packet)]
  assert.deepEqual(records.map(c=>[c.op,packet[c.i+1],packet[c.i+2],
     Buffer.from(packet.slice(c.path,c.path+packet[c.i+15])).toString()]),
    [[66,1,.375,'left'],[66,13,1,'left']])
  for (const x of [NaN,Infinity,1.01,-.01]) assert.throws(()=>a.panel('left',x),/opening/)
  for (const x of ['invalidated','roof','left ']) assert.throws(()=>a.panel(x,0),/panel/)
  a.remove()
  level.unload()
  assert.throws(()=>a.panel('left',1),/Removed/)
  assert.throws(()=>b.panel('left',1),/Unloaded/)
})
test('bad panel definitions never reach the command stream', () => {
  const hood={id:'hood',model:'assets/hood.glb',angleDeg:52}
  for(const panels of [[hood,hood],{},Array.from({length:33},(_,i)=>({...hood,id:'p'+i})),
    ...[{id:'é'},{id:'../escape'},{model:'a'},{upperModel:'assets/../x.glb'},
        {pivot:[1,0]},{axis:[0,0,0]},{axis:[Infinity,0,1]},
        {seconds:0},{angleDeg:-181},{cutaway:'true'}].map(p=>[{...hood,...p}])]) {
    assert.throws(()=>createScene(s=>s.vehicle({panels}),'{}'),/panel/)
  }
})

test('cabin instruments reserve only installed slots, including a loaded document', () => {
  const dial={model:'assets/dial.glb',pivot:[0,0,0],angleDeg:-540,axis:[0,1,2]}
  const selector={model:'assets/strip.glb',drive:[.02,0,0],neutral:[0,0,0],reverse:[-.02,0,0]}
  const instruments={steeringWheel:dial,speedometer:{...dial,angleDeg:-231.48},fullScaleMps:53.6448,selector}
  const main=JSON.stringify({schema:1,nodes:[{id:'car',vehicle:{instruments}}]})
  let a,b,c,level,marker
  const tick=createScene(s=>{
    a=s.vehicle({instruments})
    b=s.vehicle({instruments:{selector}})
    level=s.load('main')
    c=level.vehicle('car')
    marker=s.box()
  },'{}',undefined,{main})
  assert.deepEqual([a.id,b.id,c.id,marker.id],[1,13,23,35])
  assert.deepEqual(level.node('car').components.vehicle.instruments,instruments)
  tick(0)
  assert.equal([...commands(tick(1/60))].length,0,'no per-frame JS required')
  for(const bad of [
    {selector:{...selector,neutral:[0,NaN,0]}}, {selector:{...selector,model:'assets/../marker.glb'}},
    {fullScaleMps:0},{fullScaleMps:Infinity},
    ...[{model:'x'}, {angleDeg:0}, {angleDeg:3601}, {axis:[0,0,0]}, {axis:[1,0]}, {pivot:[0,0,51]}]
      .map(patch=>({steeringWheel:{...dial,...patch}}))
  ])assert.throws(()=>createScene(s=>s.vehicle({instruments:bad}),'{}'),/instrument/)
})

test('vehicle cameras retain controller identity, manual input and lens values in one command', () => {
  const main=JSON.stringify({schema:1,nodes:[{id:'car',vehicle:{}}]})
  let a,b,level,camera,foreign
  const tick=createScene(s=>{
    a=s.vehicle()
    level=s.load('main')
    b=level.vehicle('car')
    camera=s.camera
  },'{}',undefined,{main})
  createScene(s=>{ foreign=s.vehicle() },'{}')
  const seat={position:[-.375,.5,0],target:[-.375,.25,-1],fov:65}
  tick(0)
  camera({...seat,vehicle:a})
  camera({...seat,vehicle:b,look:'natural',fStop:2,focusDistance:4,exposureEV:-1})
  const packet=tick(.012)
  assert.equal(packet.length,32)
  assert.deepEqual([...packet.subarray(0,9)],[6,a.id,...seat.position,...seat.target,2])
  assert.deepEqual([...packet.subarray(16)],[6,b.id,...seat.position,...seat.target,2,4,2,-1,1,1,65,0])
  assert.equal(tick(.015).length,0)
  camera({...seat,vehicle:a,horizon:true})
  assert.equal(tick(.016)[8],3)
  assert.throws(()=>camera({...seat,horizon:true}),/horizon/)
  assert.throws(()=>camera({...seat,vehicle:b,horizon:'sky'}),/horizon/)
  for(const vehicle of [null,foreign,{id:a.id},a.id,{...b}])
    assert.throws(()=>camera({...seat,vehicle}),/live vehicle/)
  a.remove()
  level.unload()
  assert.throws(()=>camera({...seat,vehicle:a}),/Removed/)
  assert.throws(()=>camera({...seat,vehicle:b}),/Unloaded/)
  tick(.02)
  camera(seat)
  assert.deepEqual([...tick(.02)],[6,0,...seat.position,...seat.target,0,1,1,1,0,1,65,0])
})

test('U06 · input.bindings exposes ordered frozen values and survives idle frames', () => {
  let input
  const game=createScene(scene=>scene.onUpdate(f=>{input=f.input}),'{}',undefined,{},
    '{"constructor":[{"source":"KeyV"}]}')
  const tick=raw=>game(0,0,0,0,0,0,0,-1,-1,0,undefined,undefined,undefined,undefined,undefined,raw)
  tick()
  assert.deepEqual(input.bindings('constructor'),[{source:'KeyV',scale:1,deadZone:0}])
  const empty=input.bindings('steer')
  assert.equal(empty,input.bindings('toString'))
  assert(Object.isFrozen(empty))
  tick('{"steer":[{"source":"KeyJ","scale":-1},{"source":"PadLeftX","deadZone":0.13}]}')
  const list=input.bindings('steer')
  assert.deepEqual(list,[{source:'KeyJ',scale:-1,deadZone:0},{source:'PadLeftX',scale:1,deadZone:.13}])
  assert.throws(()=>{list[0].source='KeyQ'},TypeError)
  assert.throws(()=>list.pop(),TypeError)
  assert.equal(input.bindings('constructor'),empty)
  tick()
  assert.equal(input.bindings('steer'),list)
  tick('{}')
  assert.equal(input.bindings('steer'),empty)
  assert.equal(list.length,2)
})

test('U06 · edge flags last one update, short taps and opposite signed input survive', () => {
  const received=[]
  const fn=createScene(scene=>scene.onUpdate(({input:i})=>{
    received.push([i.pressed('reset'),i.held('reset'),i.released('reset'),i.value('steer'),i.held('steer')])
    assert.equal(i.value('toString'),0)
    assert.equal(i.pressed('constructor'),false)
  }),'{}')
  const tick=actions=>fn(0,0,0,0,0,0,0,-1,-1,0,undefined,undefined,undefined,undefined,actions)
  tick('{"reset":[0,3],"steer":[-0.67,1]}')
  tick('{"reset":[1,1],"steer":[0.4,0]}')
  tick('{"reset":[1,0]}')
  tick('{"reset":[0,2]}')
  tick()
  assert.deepEqual(received,[
    [true,false,true,-.67,true],[true,true,false,.4,true],
    [false,true,false,0,false],[false,false,true,0,false],[false,false,false,0,false],
  ])
})


test('R08 · breakaway collision proxies validate before spawn, damage telemetry belongs to the vehicle',()=>{
  const hood={id:'hood',model:'assets/hood.glb',pivot:[0,.42,-1.1]}
  const part={id:'hood',center:[0,.32,-1.7],size:[1.55,.28,1.36]}
  const damage={thresholdMps:3,destroyMps:23,wheels:true,panels:[part]}
  const spec={panels:[hood],damage}
  let car,second
  const frame=createScene(s=>{car=s.vehicle(spec);second=s.vehicle({})},'{}')
  frame(0)
  const state={hits:1,amount:1,smoking:true,disabled:true,exploded:true,detachedPanels:['hood'],detachedWheels:[0]}
  const feedback=JSON.stringify({character:null,vehicles:{1:{speed:0,damage:state}}})
  frame(1/60,0,0,0,0,0,0,-1,-1,0,undefined,undefined,feedback)
  assert.deepEqual(car.damage,state)
  assert.equal(second.damage,undefined)
  for (const bad of [
    {thresholdMps:10,destroyMps:10},{wheels:2},{origin:[0,1,Infinity]},{smokeAt:0},{disableAt:1.1},
    {panels:[part,part]},{panels:[{...part,id:'absent'}]},{panels:[{...part,size:[1,0,1]}]},
  ]) assert.throws(()=>createScene(s=>s.vehicle({...spec,damage:bad}),'{}'),/Invalid (vehicle damage|breakaway)/)
})

test('R11 · loaded and spawned cars read only their own most recent wheel damage',()=>{
  const spec={damage:{wheels:true}}
  const main=JSON.stringify({schema:1,nodes:[{id:'car',vehicle:spec}]})
  let loaded,spawned
  const frame=createScene(scene=>{
    loaded=scene.load('main').vehicle('car')
    spawned=scene.vehicle(spec)
  },'{}',undefined,{main})
  frame(0)
  assert.deepEqual(loaded.wheels,[])
  const healthy={pressure:1,rimDamage:0,toeOffset:0}
  const left={pressure:0,rimDamage:.6,toeOffset:-.07}
  const right={pressure:.45,rimDamage:.1,toeOffset:.03}
  function update(a,b){
    const feedback=JSON.stringify({character:null,vehicles:{
      [loaded.id]:{wheels:[a,healthy,healthy,healthy]},
      [spawned.id]:{wheels:[healthy,b,healthy,healthy]},
    }})
    frame(1/60,0,0,0,0,0,0,-1,-1,0,undefined,undefined,feedback)
  }
  update(left,right)
  assert.deepEqual(loaded.wheels[0],left)
  assert.deepEqual(loaded.wheels[1],healthy)
  assert.deepEqual(spawned.wheels[1],right)
  loaded.reset()
  update(healthy,right)
  assert.deepEqual(loaded.wheels[0],healthy)
  assert.deepEqual(spawned.wheels[1],right)
})

test('K06 · styled camera packets keep 100 km residuals, palette, lens and reset',()=>{
  const palette = ['#101223','#5a78fa','#000000','#fFffFf']
  const pose={position:[100000.1234,1,4],target:[100000.001,0,0]}
  const frame=createScene(s=>{
    s.camera({...pose,style:{preset:'print',contour:63,tones:4,palette},look:'natural',exposureEV:.5})
    s.camera({position:[1,2,3],style:{preset:'line'}})
    s.camera(pose)
  },'{}')
  const data=Array.from(frame(0))
  assert.equal(data[16],22)
  assert.deepEqual(data.slice(27,32),[.5,2,1,45,7])
  assert.deepEqual(data.slice(38,45),[2,63,4,...palette.map(c=>parseInt(c.slice(1),16))])
  assert.deepEqual(data.slice(61,64),[1,80,6])
  assert.deepEqual(data.slice(64),Array.from(createScene(s=>s.camera(pose),'{}')(0)).slice(16))
  for(const style of [null,{preset:'other'},{preset:'line',tones:1},{preset:'print',tones:6.4},
    {preset:'line',contour:-1},{preset:'line',contour:101},{preset:'line',palette:['#332222']},
    {preset:'print',palette:['#445566','red','#000000','#aabbcc']}])
    assert.throws(()=>createScene(s=>s.camera({...pose,style}),'{}'),/style/i)
})

test('R15 · optional component strength and vehicle-specific system feedback',()=>{
  let car,legacy
  const frame=createScene(s=>{
    car=s.vehicle({damage:{mechanics:{cooling:.4,hinges:5,brakes:.1}}})
    legacy=s.vehicle({damage:{}})
  },'{}')
  frame(0)
  const systems={temperatureC:110, power:.58, brakes:[.5,0,0,0]}
  const feedback=JSON.stringify({character:null,vehicles:{[car.id]:{damage:{systems}},[legacy.id]:{damage:{hits:0}}}})
  frame(1/60,0,0,0,0,0,0,-1,-1,0,undefined,undefined,feedback)
  assert.deepEqual(car.damage.systems,systems)
  assert.equal(legacy.damage.systems,undefined)
  for (const mechanics of [null,2,[],{engine:0},{cooling:5.01},{oil:NaN},{brakes:Infinity},{typo:1}]){
    assert.throws(()=>createScene(s=>s.vehicle({damage:{mechanics}}),'{}'),/damage.mechanics/)
  }
})
