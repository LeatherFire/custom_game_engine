// J01 example. The project contains its own editable game and local assets.
import {copyFileSync, mkdirSync, readFileSync, writeFileSync} from 'node:fs'
import {dirname, join} from 'node:path'
import {create, engine, json} from '../projects/project.mjs'
import {resources, sidecars} from '../projects/resources.mjs'
import {files, verify} from './inventory.mjs'
export {files}

export function nightProject(dir, id) {
  verify()
  const {root, game} = create(dir, 'ts', 'Gece Vardiyası 16', {starterCharacter: false, id})
  function copy(src, to = src) {
    const path = join(root, to)
    mkdirSync(dirname(path), {recursive: true})
    copyFileSync(join(engine, src), path)
  }
  for (const file of ['night.ts', 'night-camera.ts']) {
    const source = readFileSync(join(engine, 'game', file), 'utf8')
    writeFileSync(join(root, 'src', file), source.replace("'../ts/engine'", "'luma'"))
  }
  copy('scripts/night/demo.ts', 'src/main.ts')
  copy('scripts/night/PLAY.md', 'README.md')
  const license = 'licenses/night.md'
  copy('assets/night/LICENSE.md', license)
  writeFileSync(join(root, 'NOTICE.md'), '16 · Night Shift / Gece Vardiyası\n\n' +
    'An independent Luma example. Original game code and artwork are licensed under MPL 2.0. ' +
    'See https://github.com/LeatherFire/custom_game_engine and licenses/night.md for sources and CC0 assets.\n')
  const assets = files()
  const all = new Set(assets)
  for (const path of assets) {
    game.assets.push({path, license})
    if (path.endsWith('.glb')) for (const file of sidecars(path, join(engine, path))) all.add(file)
  }
  for (const path of all) copy(path)
  writeFileSync(join(root, 'Game.json'), json(game))
  resources(root, game)
  return root
}

if (import.meta.main) {
  if (process.argv.length !== 3) throw Error('npm run night:demo -- DİZİN')
  console.log(nightProject(process.argv[2]))
}
