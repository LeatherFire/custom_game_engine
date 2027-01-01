// J06 / UI09 · Exercise the exact command used by the native launcher. Start
// with a new directory, keep the projects for inspection, never run user code.
import assert from 'node:assert/strict'
import {execFileSync} from 'node:child_process'
import {mkdirSync,readFileSync,realpathSync,renameSync,writeFileSync} from 'node:fs'
import {join,resolve} from 'node:path'
import {versions} from '../preview/doctor.mjs'
import {engine,json,readProject} from './project.mjs'
import {verify} from './hub.mjs'
import {resources,sceneFile} from './resources.mjs'

const templates=['island','lamp','shore','rooms','studio','regent','circuit','pier','playground']
const stations=['main','vela','kora'].flatMap(car=>[
  car,...['left','right','side','roof','glass','multi','mechanics'].map(test=>car==='main'?test:car+'-'+test)
])
const version=versions().core
const dir=process.argv[2]
assert(dir && process.argv.length===3,'npm run test:templates -- NEW_DIRECTORY')
mkdirSync(resolve(dir))
const work=realpathSync(resolve(dir))
const bin=join(engine,'scripts/projects/hub.mjs')
const call=(cwd,exe,args,env=process.env)=>execFileSync(exe,args,{cwd,env,stdio:'inherit'})
const ids=new Set()
const report=[]
for(const template of templates){
  for(const language of template==='shore'?['ts']:['ts','rust']){
    const title='Kıyı Deneyi '+template+' '+language
    const path=join(work,title)
    const stage=join(work,'.new-'+report.length)
    mkdirSync(stage)
    const request={task:'create',template,version,project:{path:stage,title,language}}
    console.log('J06 ·',template,language)
    call(engine,process.execPath,[bin,JSON.stringify(request)])
    // Publishing in the same parent must not break any SDK or resource paths.
    renameSync(stage,path)
    const info=readProject(path)
    const {game,root}=info
    assert.equal(root,path)
    verify(info,{path,title,language,id:game.id})
    assert(!ids.has(game.id))
    ids.add(game.id)
    const src=join(root,'src',language==='ts'?'main.ts':'lib.rs')
    const before=[src,join(root,'Game.json')].map(p=>[p,readFileSync(p)])
    const files=resources(root,game)
    const scenes=game.scenes??[]
    const editable=['studio','regent','circuit','pier'].includes(template)
    assert.deepEqual(scenes,template==='playground'?stations:
      ['regent','circuit'].includes(template)?['main','impact']:editable?['main']:[])
    for(const name of scenes)assert(files.has(sceneFile(name)))
    const help=execFileSync(process.execPath,[join(root,'luma.mjs'),'--help'],{cwd:work,encoding:'utf8'})
    assert(help.includes('node luma.mjs run'))
    if(language==='ts'){
      call(root,process.execPath,[join(engine,'node_modules/typescript/bin/tsc'),'--noEmit'])
    }else{
      const env={...process.env,CARGO_TARGET_DIR:join(work,'.games-target')}
      for(const target of [[],['--target','wasm32-unknown-unknown','--lib']]){
        call(root,'cargo',['check','--locked','--quiet',...target],env)
      }
    }
    for(const [p,bytes] of before)assert.deepEqual(readFileSync(p),bytes)
    report.push({template,language,scenes,resources:files.size,checks:language==='ts'?['tsc']:['cargo','wasm32']})
  }
}
assert.equal(report.length,17)
writeFileSync(join(work,'templates.json'),json(report),{flag:'wx'})
console.log('J06 · 17 projects · staged publication, manifest, CLI, resources and type checks OK')
