// Kıyı Nöbeti · Normal bir J01 projesi kur, bağımsız kopyalar dışına yazma.
import {copyFileSync,mkdirSync,writeFileSync,readdirSync} from 'node:fs'
import {join} from 'node:path'
import {create,engine,json} from '../projects/project.mjs'
import {props} from './props.mjs'
import {banks,footstep} from './assets.mjs'

export function trail(dir, id, title='Kıyı Nöbeti') {
  const {root,game}=create(dir,'ts',title,{starterCharacter:false,id})
  const write=(file,data)=>writeFileSync(join(root,file),data)
  const copy=(file,to=file)=>copyFileSync(join(engine,file),join(root,to))
  for (const d of ['nature','animation','audio','trail']) mkdirSync(join(root,'assets',d))
  for(const name of ['pine','fern','grass','flower','stone','lakebed']) copy('assets/nature/'+name+'.glb')
  copy('assets/animation/walker.glb')
  for(const name of ['wind','water']) copy('assets/audio/'+name+'.wav')
  for(const side of ['left','right']) write('assets/audio/'+side+'.wav',footstep(side==='right'))
  props(join(root,'assets/trail'))
  for(const name of ['main','shore']) copy('scripts/trail/src/'+name+'.ts','src/'+name+'.ts')
  write('src/banks.ts',banks())
  copy('scripts/trail/README.md','README.md')
  copy('scripts/trail/NOTICE.md','NOTICE.md')
  copy('assets/nature/LICENSE.md','licenses/woodland.md')
  write('licenses/trail.md', 'Luma · Kıyı Nöbeti · MPL 2.0\n'+
    'Özgün gezgin, işaretler, iskele, ahşap dokusu ve çevrimdışı üretilen sesler.\n'+
    'https://github.com/LeatherFire/custom_game_engine/tree/main/scripts/trail\n'+
    'https://github.com/LeatherFire/custom_game_engine/blob/main/assets/animation/walker.md\n'+
    'https://github.com/LeatherFire/custom_game_engine/blob/main/assets/audio/README.md\n')
  for(const path of readdirSync(join(root,'assets'),{recursive:true}).sort()) {
    if(!/\.(glb|wav)$/.test(path))continue
    game.assets.push({path:'assets/'+path,license:path.startsWith('nature/')?'licenses/woodland.md':'licenses/trail.md'})
  }
  write('Game.json',json(game))
  return root
}

if(import.meta.main) {
  if(process.argv.length!==3) throw Error('npm run trail:demo -- DİZİN')
  console.log(trail(process.argv[2]))
}
