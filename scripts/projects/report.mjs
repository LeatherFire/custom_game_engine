// Yalnız saklanan kanıtları okur. Oyun, Chrome ve GPU başlatmaz.
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {join,resolve} from 'node:path'
import {sha} from '../diagnostics/compile.mjs'
import {text} from './project.mjs'

const dir = process.argv[2] ?? 'output/projects'
const read = name => JSON.parse(text(join(dir,name+'.json')))
const image = (file,hash) => {
  const png = readFileSync(join(dir,file+'.png'))
  assert.equal(png.toString('ascii',1,4),'PNG')
  assert.equal(sha(png),hash)
}
const hot = read('hot')
for (const platform of ['metal','web']) {
  assert.deepEqual(hot[platform],{type:'TS2322',rejected:'J01-ilk',afterReload:'J01-ikinci'})
}
const packages = read('packages')
const mac = text(join(dir,'mac.tsv')).trim().split('\n').slice(1).map(line=>line.split('\t'))
const assets = ['assets/lamp.bin','assets/lamp.gltf','assets/paint.png']
const common = [...assets,'NOTICE.md','licenses/lantern.md','licenses/audio/THIRD-PARTY.txt',
  'licenses/physics/THIRD-PARTY.txt','licenses/runtime.txt','licenses/sky/LICENSE.md']
assert.equal(mac.length,2)
assert.notEqual(packages.ts.id,packages.rust.id)
for (const lang of ['ts','rust']) {
  const ts = lang==='ts'
  const {id,name,app,web,browser,probes} = packages[lang]
  assert.equal(name,ts ? 'Işık İskelesi' : 'Gümüş Ada')
  const row = mac.find(r=>r[5]==='local.luma.'+id)
  assert.equal(row[6],lang)
  const bin = 'Contents/MacOS/'+(ts?'luma-player':id)
  assert.equal(row[7],app[bin].sha256)
  assert.deepEqual(row.slice(9),['ok','Metal','24','0','ok'])
  const res = 'Contents/Resources/'
  const walker = 'assets/animation/walker.glb'
  // Sadece U05'ten önce alınmış J01 arşivinde yeni şablon dosyaları bulunmayabilir.
  const modern = ts && (resolve(dir)!==resolve('output/projects') || web[walker] || app[res+'game-id.txt'])
  const shared = modern ? [...common,walker,'licenses/walker.md'] : common
  if (modern) assert.equal(web[walker]?.sha256,sha(readFileSync(walker)))
  const macFiles = [...shared,...(ts ? ['dist/game.js','title.txt'] : [])].map(p=>res+p)
  if (modern) {
    assert.equal(app[res+'game-id.txt']?.sha256,sha(Buffer.from(id)))
    macFiles.push(res+'game-id.txt')
  }
  macFiles.push(bin,'Contents/_CodeSignature/CodeResources','Contents/Info.plist')
  assert.deepEqual(Object.keys(app).sort(),macFiles.sort())
  const player = ['index.html','game.js','player.js',...(ts ? ['luma.js','luma_bg.wasm'] : ['game_bg.wasm'])]
  assert.deepEqual(Object.keys(web).sort(),[...shared,...player].sort())
  for (const file of shared) if (file !== 'licenses/runtime.txt') assert.deepEqual(app[res+file],web[file])
  if (ts) {
    assert.equal(row[8],web['game.js'].sha256)
    assert.deepEqual(app[res+'dist/game.js'],web['game.js'])
  }
  assert.deepEqual(probes,[])
  assert.equal(browser.title,name)
  assert.match(browser.chrome,/Chrome\//)
  assert(['bgra8unorm','rgba8unorm'].includes(browser.format))
  assert.deepEqual(browser.errors,[])
  assert.deepEqual(browser.requests.sort(),['',...player.slice(1),...assets].sort())
  assert.notEqual(browser.start,browser.move)
  for (const phase of ['start','move']) image(lang+'-play-'+phase,browser[phase])
  for (const platform of ['metal','web']) {
    const load = stage => {
      const key = [lang,stage,platform].join('-')
      const report = read(ts ? key+'/attempt-1' : key)
      assert.equal(report.projectId,id)
      assert.equal(report.project,name)
      assert.equal(report.platform,platform)
      if (ts) {
        assert.equal(report.stale,false)
        assert.equal(report.displayed.id,report.attempt.frameId)
        image(key+'/frame-1',report.displayed.sha256)
        assert.equal(JSON.parse(text(join(dir,key,report.attempt.api.file))).sha256,report.attempt.api.sourceSha256)
      } else assert.equal(report.frame,null)
      return report
    }
    const bad = load('error'), good = load('ok')
    if (ts) {
      assert.equal(bad.attempt.status,'partial')
      const [issue] = bad.attempt.issues
      assert.equal(issue.code,'RESOURCE_MISSING')
      assert.equal(issue.nodeName,'LanternPole_Body')
      assert.equal(issue.resource,'assets/paint.png')
      assert.deepEqual(issue.objectIds,[4])
      assert.equal(good.attempt.status,'ok')
      assert.deepEqual(good.attempt.issues,[])
      assert.equal(bad.attempt.sourceSha256,good.attempt.sourceSha256)
      assert.notEqual(bad.displayed.revision,good.displayed.revision)
      const [model] = good.displayed.inventory.models
      assert(model.loaded)
      assert.equal(good.displayed.inventory.objects.length,6)
      assert.deepEqual(model.inputs.map(f=>f.path).sort(),assets)
      for(const f of model.inputs) assert.equal(f.sha256,web[f.path].sha256)
    } else {
      assert.equal(bad.status,'error')
      assert(bad.issues.some(i=>i.code==='E0308' && i.file==='src/lib.rs' && i.line>0))
      assert.notEqual(bad.sourceSha256,good.sourceSha256)
      assert.equal(good.status,'ok')
    }
  }
  console.log(name, '· Mac',Object.keys(app).length,'dosya · Web',Object.keys(web).length,'dosya')
}
for (const stage of ['error','ok']) {
  const report = lang => platform => read(lang+'-'+stage+'-'+platform+(lang==='ts'?'/attempt-1':''))
  assert.equal(report('ts')('metal').displayed.revision,report('ts')('web').displayed.revision)
  assert.equal(report('rust')('metal').sourceSha256,report('rust')('web').sourceSha256)
}
