// J01 uses the same assets, loaders and player as any independent game.
import {copyFileSync,mkdirSync,readFileSync,writeFileSync} from 'node:fs'
import {dirname,join} from 'node:path'
import {create,engine,json} from '../projects/project.mjs'
import {resources,sidecars} from '../projects/resources.mjs'
import {models} from './models.mjs'

export function rooms(dir,id,title='İki Oda'){
  const {root,game}=create(dir,'ts',title,{starterCharacter:false,id})
  const write=(name,contents)=>writeFileSync(join(root,name),contents)
  const copy=(name,to=name)=>{
    const file=join(root,to)
    mkdirSync(dirname(file),{recursive:true})
    copyFileSync(join(engine,name),file)
  }
  const source=readFileSync(join(engine,'game/interiors.ts'),'utf8')
  write('src/rooms.ts',source.replace("'../ts/engine'","'luma'"))
  copy('scripts/interiors/demo.ts','src/main.ts')
  copy('scripts/interiors/README.md','README.md')
  copy('assets/interiors/LICENSE.md','licenses/interiors.md')
  copy('assets/nature/LICENSE.md','licenses/woodland.md')
  write('NOTICE.md','# İki Oda · Luma\n\nThe original scene, models and textures use MPL 2.0. See licenses/interiors.md, '+
    'licenses/woodland.md and the packaged engine notices.\n')
  const pine='assets/nature/pine.glb'
  const files=new Set()
  // The standalone record row is an extra editor prop. It is not used here.
  for(const path of [pine,...Object.keys(models).filter(id=>id!=='records').map(id=>'assets/interiors/'+id+'.glb')]){
    game.assets.push({path,license:path===pine?'licenses/woodland.md':'licenses/interiors.md'})
    files.add(path)
    for(const texture of sidecars(path,join(engine,path)))files.add(texture)
  }
  for(const path of files)copy(path)
  write('Game.json',json(game))
  resources(root,game)
  return root
}

if(import.meta.main){
  if(process.argv.length!==3)throw Error('npm run room:demo -- DİZİN')
  console.log(rooms(process.argv[2]))
}
