// Yalnız build.mjs tarafından açılan temiz git archive kopyasında çalışır.
import {execFileSync} from 'node:child_process'
import {chmodSync,copyFileSync,cpSync,existsSync,mkdirSync,mkdtempSync,readdirSync,renameSync,rmSync,writeFileSync} from 'node:fs'
import {join,dirname} from 'node:path'
import {create,engine,json,text} from '../projects/project.mjs'
import {trail} from '../trail/create.mjs'
import {rooms} from '../interiors/create.mjs'
import {doctor} from './doctor.mjs'

const kit=dirname(engine)
const source=process.argv[2]
if(!/^[a-f0-9]{40}$/.test(source)||!engine.endsWith('/Engine')||existsSync(join(engine,'.git'))||
    !kit.includes('/.luma-')||readdirSync(kit).join()!=='Engine') throw Error('npm run preview -- ÇIKTI_KLASÖRÜ')
const version=doctor()
if(version.issues.length) throw Error(version.issues.join('\n'))
const run=(cwd,file,...args)=>execFileSync(file,args,{cwd,stdio:'inherit'})
const scripts=join(engine,'scripts/preview')
const repository='https://github.com/LeatherFire/custom_game_engine'
const repo=repository+'/tree/'+source
const write=(path,content)=>writeFileSync(join(kit,path),content,{flag:'wx'})
const applications=['Mac/Luma Editor.app']
const projects={}
for(const dir of ['Games','Mac','Web']) mkdirSync(join(kit,dir))
cpSync(join(scripts,'files'),kit,{recursive:true,errorOnExist:true,force:false})
// The same guide is readable from the repository and from the offline kit.
const guide=join(kit,'README.md')
writeFileSync(guide,text(guide).replaceAll('(../../mcp/README.md)','(Engine/scripts/mcp/README.md)'))
chmodSync(join(kit,'Play Web.command'),0o755)
cpSync(join(scripts,'portal'),join(kit,'Web'),{recursive:true,errorOnExist:true,force:false})
const html=join(kit,'Web/index.html')
writeFileSync(html,text(html).replaceAll('__REPO__',repo)
  .replaceAll('__SOURCE__',repository+'/blob/'+source).replaceAll('__VERSION__',version.preview))
for(const file of ['coast.jpg','first.jpg','listening.jpg','loft.jpg','luma.png'])copyFileSync(join(engine,'docs/images',file),join(kit,'Web',file))
for(const file of ['LICENSE','NOTICE']) copyFileSync(join(engine,file),join(kit,file))
const cargo=(...args)=>run(engine,'cargo',...args)
cargo('fetch','--locked','--target','aarch64-apple-darwin','--target','wasm32-unknown-unknown')
run(engine,process.execPath,'scripts/package-macos.mjs','--editor')
renameSync(join(engine,'output/Luma Editor.app'),join(kit,applications[0]))

for(const [short,title,lang] of [
  ['shore','Kıyı Nöbeti','ts'],['rooms','İki Oda TS','ts'],['roomsRust','İki Oda Rust','rust'],
  ['ts','First Light TS','ts'],['rust','First Light Rust','rust'],
]){
  console.log('Oyun · '+title)
  const path='Games/'+title
  const root=join(kit,path)
  // Önizleme yeni sürüme taşınınca aynı oyunun kaydına dönebilsin.
  if(short==='shore') trail(root,'luma-shore-watch')
  else if(short.startsWith('rooms'))rooms(root,'luma-two-rooms-'+lang,title,lang)
  else create(root,lang,title,{id:'luma-first-light-'+lang})
  const manifest=join(root,'Game.json')
  const game=JSON.parse(text(manifest))
  run(root,process.execPath,'luma.mjs','package')
  const dist=join(root,'dist'), mac='Mac/'+title+'.app', web='Web/'+short
  const app=join(kit,mac)
  renameSync(join(dist,title+'.app'),app)
  renameSync(join(dist,'web'),join(kit,web))
  for(const dir of ['target','.luma','dist'])rmSync(join(root,dir),{recursive:true,force:true})
  const icons=mkdtempSync(join(engine,'dist','.j07-'))
  const iconset=join(icons,'Game.iconset')
  mkdirSync(iconset)
  run(engine,'swift','scripts/preview/icon.swift',iconset,short)
  run(engine,'iconutil','-c','icns',iconset,'-o',join(app,'Contents/Resources/Game.icns'))
  run(engine,'plutil','-insert','CFBundleIconFile','-string','Game.icns',join(app,'Contents/Info.plist'))
  run(engine,'codesign','--force','--sign','-','--timestamp=none',app)
  run(engine,'codesign','--verify','--strict',app)
  applications.push(mac)
  projects[short]={title,language:lang,projectId:game.id,path,mac,web}
}
write('VERSION.json',json({...version,source,repository:repo,applications,projects,signature:'ad hoc'}))
