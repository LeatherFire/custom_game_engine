// U06 · compare two project bindings without modifying source code or an existing project.
import assert from 'node:assert/strict'
import {execFileSync} from 'node:child_process'
import {mkdirSync,readFileSync,writeFileSync} from 'node:fs'
import {join,resolve} from 'node:path'
import {json} from '../projects/project.mjs'
import {createRegent} from './regent.mjs'
import {controls} from './controls.mjs'
import {liveInput} from './live-input.mjs'

const out=resolve(process.argv[2])
mkdirSync(out)
for(const lang of ['ts','rust']){
  const root=createRegent(join(out,lang),lang)
  const file=join(root,'Game.json')
  const game=JSON.parse(readFileSync(file))
  const entry=join(root,lang==='ts'?'src/main.ts':'src/lib.rs')
  const before=readFileSync(entry)
  for(const name of ['wasd','ijkl']){
    if(name==='ijkl'){
      const keys={KeyW:'KeyI',KeyA:'KeyJ',KeyS:'KeyK',KeyD:'KeyL',KeyR:'KeyU',ArrowLeft:'ArrowDown'}
      for(const bindings of Object.values(game.input)){
        for(const b of bindings)b.source=keys[b.source]??b.source
      }
      writeFileSync(file,json(game))
    }
    execFileSync(process.execPath,['luma.mjs','package','--platform','web'],{cwd:root,stdio:'inherit'})
    await controls(root,join(out,lang+'-'+name))
    assert.deepEqual(readFileSync(entry),before)
  }
  if(lang==='ts'){
    await liveInput(root,out)
    assert.deepEqual(readFileSync(entry),before)
  }
}
