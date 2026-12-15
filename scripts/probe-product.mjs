// U01 · Three.js ile yalnızca parça seçimi ve malzeme paylaşımı.
// Luma'nın oyun paketine hiçbir bağımlılık veya deneme API'si eklenmez.
import assert from 'node:assert/strict'
import { execFile } from 'node:child_process'
import { once } from 'node:events'
import { createServer } from 'node:http'
import { readFileSync, writeFileSync } from 'node:fs'
import { promisify } from 'node:util'
import { serve } from './dev.mjs'

const addons = new Set(['/loaders/GLTFLoader.js','/utils/BufferGeometryUtils.js','/utils/SkeletonUtils.js'])
const server = createServer((req,res) => {
  if (req.url === '/') return res.writeHead(200,{'Content-Type':'text/html'})
    .end('<!doctype html><link rel="icon" href="data:,"><script type="importmap">{"imports":{"three":"/three/three.module.js"}}</script><style>body{margin:0}</style><canvas width="1920" height="1080"></canvas>')
  if (addons.has(req.url)) return res.writeHead(200,{'Content-Type':'text/javascript'})
    .end(readFileSync('node_modules/three/examples/jsm' + req.url))
  return serve(req,res)
})
async function probe(page, origin) {
  await page.setViewportSize({width:1920,height:1080})
  await page.goto(origin)
  const pixel = await page.evaluate(async () => {
    const T = await import('three')
    const {GLTFLoader} = await import('/loaders/GLTFLoader.js')
    const {scene} = await new GLTFLoader().loadAsync('/assets/car/concept.glb')
    const camera = new T.PerspectiveCamera(29, 1920/1080, .1, 100)
    camera.position.set(4.7,1.65,4.9)
    camera.lookAt(0,.76,.16)
    camera.updateMatrixWorld()
    scene.updateMatrixWorld(true)
    const hood = scene.getObjectByName('BodyHood'), door = scene.getObjectByName('BodyDoorLColor1')
    if (!hood?.isMesh || !door?.isMesh || hood.material !== door.material) throw Error('Ortak boya bulunamadı')
    const ray = new T.Raycaster()
    const hit = (x,y) => {
      ray.setFromCamera(new T.Vector2(x/960 - 1,1 - y/540),camera)
      return ray.intersectObject(scene,true)[0]
    }
    const paint = mesh => mesh.material.color.getHexString()
    const initial = paint(door)
    document.querySelector('canvas').onclick = event => {
      const pick = hit(event.clientX,event.clientY)
      if (!pick || pick.object !== hood) throw Error('Beklenmeyen ön yüz')
      const material = hood.material.name
      hood.material = hood.material.clone()
      hood.material.color.set('#005fb8')
      window.probe = {
        revision:T.REVISION, width:1920, height:1080, pixel:[event.clientX,event.clientY],
        hit:pick.object.name, face:pick.faceIndex, control:door.name, shared_before:true,
        material, initial, selected_after:paint(hood), control_after:paint(door),
      }
    }
    // Sample a visible triangle inside the projected hood, then send a real
    // pointer click at that pixel. The first intersection must still be it.
    hood.geometry.computeBoundingBox()
    const point = hood.geometry.boundingBox.getCenter(new T.Vector3()).applyMatrix4(hood.matrixWorld).project(camera)
    for (let r=0;r<=500;r+=20) for (let a=0;a<12;a++) {
      const x = Math.round(960*(1+point.x)+r*Math.cos(a*Math.PI/6))
      const y = Math.round(540*(1-point.y)+r*Math.sin(a*Math.PI/6))
      if (x>=0 && x<1920 && y>=0 && y<1080 && hit(x,y)?.object===hood) return [x,y]
    }
    throw Error('Kaput bu kameradan seçilemedi')
  })
  await page.mouse.click(...pixel)
  return 'U01-' + encodeURIComponent(JSON.stringify(await page.evaluate(() => window.probe))) + '-end'
}
server.listen(0,'127.0.0.1')
await once(server,'listening')
const cli = process.env.PWCLI ? [process.env.PWCLI] : ['npx','--yes','--package','@playwright/cli@0.1.26','playwright-cli']
async function run(...args) {
  const {stdout} = await promisify(execFile)(cli[0],[...cli.slice(1),'--session=u01'+process.pid,...args],{timeout:90000})
  if (stdout.includes('### Error')) throw Error(stdout.slice(0,900))
  return stdout
}
try {
  await run('open','about:blank','--browser','chrome')
  const origin = 'http://127.0.0.1:' + server.address().port
  const report = await run('run-code','page => ('+probe.toString()+')(page,'+JSON.stringify(origin)+')')
  const match = report.match(/U01-(\S+?)-end/)
  assert(match, 'Ürün karşılaştırması eksik')
  const m = JSON.parse(decodeURIComponent(match[1]))
  assert.equal(m.revision,'187')
  assert.equal(m.control_after,m.initial)
  assert.notEqual(m.selected_after,m.initial)
  assert.equal(m.selected_after,'005fb8')
  const json = JSON.stringify(m,null,2)+'\n'
  if (process.argv[2]) writeFileSync(process.argv[2],json)
  console.log(json)
} finally {
  server.close()
  await run('close')
}
