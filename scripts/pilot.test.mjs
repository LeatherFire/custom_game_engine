// V2 başlangıcında üç temiz oturumun ilk yanıtları. Tam oyun ve çizim testi ayrı.
import assert from 'node:assert/strict'
import { execFileSync } from 'node:child_process'
import { test } from 'node:test'
import { build } from 'esbuild'

const files = [1, 2, 3].map(n => 'output/v2/pilot' + n + '.ts')
test('V2 · üç pilot, birbiriyle aynı beş görev ve desteklenmeyen bir işlem', async () => {
  execFileSync(process.execPath, ['node_modules/typescript/bin/tsc', '--noEmit', '--strict',
    '--noUncheckedIndexedAccess', '--target', 'ES2022', '--module', 'ESNext',
    '--moduleResolution', 'bundler', '--skipLibCheck', ...files], { stdio: 'inherit' })
  const imports = files.map((file, i) => 'export * as p' + i + ' from "./' + file + '"')
  const bundle = await build({ stdin: { contents: ['export {createScene} from "./ts/engine"', ...imports].join('\n'),
    loader: 'ts', resolveDir: process.cwd() }, bundle: true, format: 'esm', write: false })
  const api = await import('data:text/javascript;base64,' + Buffer.from(bundle.outputFiles[0].contents).toString('base64'))
  files.forEach((file, i) => {
    const pilot = api['p' + i]
    const tick = setup => api.createScene(setup, '{}')
    const first = setup => tick(setup)(1/60, 0)
    const commands = (packet, codes) => {
      const rows = []
      for (let n = 0; n < packet.length; n += 16 + packet[n+15]) {
        rows.push(packet.slice(n, n + 16 + packet[n+15]))
      }
      assert.deepEqual(rows.map(r => r[0]), codes, file)
      return rows.map(r => Array.from(r))
    }
    const text = row => String.fromCharCode(...row.slice(16))
    const [, , , box, ball] = commands(first(pilot.temel), [0,3,4,1,2])
    assert.deepEqual(box.slice(2,5), [-1,.5,0])
    assert.deepEqual(ball.slice(2,5), [1,.5,0])
    const [, car, camera] = commands(first(pilot.urun), [0,5,6])
    assert.equal(text(car), 'assets/car/concept.glb')
    assert.deepEqual(camera.slice(2,8), [4,2,5,0,1,0])
    assert.equal(camera[14], 35)
    const [, floor, drop] = commands(first(pilot.dusus), [0,3,2])
    assert.deepEqual([floor[14], drop[14]], [1,2])
    assert.deepEqual(drop.slice(2,8), [0,3,0,1,1,1])
    const spin = tick(pilot.donus)
    const [, start] = commands(spin(1/60, 0), [0,1])
    for (const time of [.25, 1.75]) {
      const [edit] = commands(spin(1/60, time), [7])
      assert.equal(edit[1], start[1])
      assert.equal(edit[8], 2*time)
    }
    const [, bird, clip, audio] = commands(first(pilot.ucus), [0,5,9,11])
    assert.equal(text(bird), 'assets/animation/crane.glb')
    assert.equal(clip[1], bird[1])
    assert.equal(clip[4], 1)
    assert.equal(text(clip), 'Flight')
    assert.equal(audio[1], bird[1])
    assert.equal(audio[3], 6)
    assert.equal(text(audio), 'assets/audio/wings.wavFlight')
    commands(first(pilot.boya), [0]) // Görev başarısı sayılmaz. Açıklamaları elle incele.
  })
})
