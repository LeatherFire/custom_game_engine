// J01 deneyi ve UI02 örneği. Şablonda fener veya başka oyundan alınan varlık yok.
import {readFileSync, writeFileSync} from 'node:fs'
import {join} from 'node:path'
import {lantern} from '../diagnostics/fixture.mjs'
import {sha} from '../diagnostics/compile.mjs'
import {json,readProject,text} from './project.mjs'

export function installLamp(root) {
  const {game} = readProject(root)
  const hash = sha(readFileSync('assets/sample.glb'))
  if (hash !== 'a79458c4b02d695187a952f23a63b8bf278e7bc3d316a3c2a314f2d6974181f1') throw Error('Fener kaynağı değişti.')
  const license = 'licenses/lantern.md'
  writeFileSync(join(root,license), `Khronos Lantern · © 2017 Microsoft, sbtron
https://github.com/KhronosGroup/glTF-Sample-Assets/blob/e124e8d8d7330a5372bc2b4d00d39a4a9d7997ea/Models/Lantern/README.md
CC0 1.0 · https://creativecommons.org/publicdomain/zero/1.0/
GLB, glTF + dış tampon + ayrı renk dokusu olarak düzenlendi. Kaynak SHA-256 ${hash}\n`)
  game.assets.push({path:'assets/lamp.gltf',license})
  writeFileSync(join(root,'Game.json'),json(game))
  for (const [name,data] of Object.entries(lantern())) writeFileSync(join(root,'assets',name),data)
  return game
}

export function addLamp(root) {
  const game = installLamp(root)
  writeFileSync(join(root,'assets/unused.wav'),'Paket dışı')
  writeFileSync(join(root,'licenses/unused.md'),'Paket dışı')
  const ts = game.language === 'ts'
  const src = join(root,ts ? 'src/main.ts' : 'src/lib.rs')
  const line = ts ? "  scene.model('assets/lamp.gltf', { position: [-1.5, 0.16, -1.15], size: 0.065 })\n"
    : '        scene.spawn(Object::model("assets/lamp.gltf").at([-1.5, 0.16, -1.15]).size([0.065; 3]));\n'
  const anchor = ts ? '  const beacon =' : '        let beacon ='
  writeFileSync(src,text(src).replace(anchor,line+anchor))
}
