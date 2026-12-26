// ZIP içindeki proje girdileriyle iki oyuncunun varlıklarını karşılaştır.
// Lisans metinleri, çizici ve seçili varlıklar dışında geliştirici dosyası taşınmamalı.
import assert from 'node:assert/strict'
import {readFileSync,readdirSync} from 'node:fs'
import {join,relative} from 'node:path'
import {pathToFileURL} from 'node:url'
import {text} from '../projects/project.mjs'
import {shaFile} from './build.mjs'

function contents(root,expected) {
  const paths=[]
  for(const item of readdirSync(root,{recursive:true,withFileTypes:true})){
    if(item.isDirectory())continue
    assert(item.isFile(),item.name)
    paths.push(relative(root,join(item.parentPath,item.name)).normalize('NFC'))
  }
  assert.deepEqual(paths.sort(),expected.sort())
  return paths.length
}

export async function payload(root,info) {
  // Deney yalnız yerelde üretilmiş ve güvenilen bir arşivi çalıştırır.
  const {resources}=await import(pathToFileURL(join(root,'Engine/scripts/projects/resources.mjs')))
  const reports={}
  for(const [key,p] of Object.entries(info.projects)) {
    const dir=join(root,p.path)
    const project=JSON.parse(text(join(dir,'Game.json')))
    const ts=project.language==='ts'
    const mac=join(root,p.mac,'Contents')
    const res=join(mac,'Resources')
    const web=join(root,p.web)
    const selected=resources(dir,project)
    const shared=[...selected.keys(),'licenses/runtime.txt']
    const wasm=ts?'luma_bg.wasm':'game_bg.wasm'
    const bin='MacOS/'+(ts?'luma-player':project.id)
    const webFiles=contents(web,[...shared,'index.html','game.js','player.js',wasm,...(ts?['luma.js']:[])])
    const macFiles=contents(mac,['Info.plist',bin,'_CodeSignature/CodeResources','Resources/Game.icns',
      ...shared.map(path=>'Resources/'+path),...(ts?['Resources/dist/game.js','Resources/title.txt','Resources/game-id.txt']:[])])
    for(const [path,source] of selected) {
      const hash=await shaFile(source)
      assert.equal(await shaFile(join(web,path)),hash,path)
      assert.equal(await shaFile(join(res,path)),hash,path)
    }
    if(ts) {
      assert.equal(await shaFile(join(res,'dist/game.js')),await shaFile(join(web,'game.js')))
      assert.equal(text(join(res,'game-id.txt')),p.projectId)
      assert(text(join(web,'index.html')).includes('data-game-id="'+p.projectId+'"'))
    }
    const bytes=readFileSync(join(web,wasm))
    const probes=WebAssembly.Module.exports(new WebAssembly.Module(bytes))
      .map(e=>e.name).filter(k=>/diagnostic|game_snapshot|audio_trace|physics_trace/.test(k))
    assert.deepEqual(probes,[])
    for(const name of ['game.js','player.js'])assert.doesNotMatch(text(join(web,name)),/sourceMappingURL|__diagnosticFactory/)
    const licenses={}
    for(const [name,dest] of [['metal',res],['web',web]]) {
      const body=text(join(dest,'licenses/runtime.txt'))
      assert.match(body,/Mozilla Public License/)
      assert.doesNotMatch(body,/egui-winit v/)
      licenses[name]=Number(body.match(/(\d+) normal Cargo bağımlılığı/)[1])
    }
    reports[key]={macFiles,webFiles,matched:selected.size,licenses,probes,
      binary:await shaFile(join(mac,bin)),wasm:await shaFile(join(web,wasm))}
  }
  return reports
}
