// J01 · compare the two real games at the same simulation time. A separate
// disposable crate depends on the generated Rust game and the unpacked TS
// player's resources. No check features or extra dependencies enter either game.
import assert from 'node:assert/strict'
import {execFileSync} from 'node:child_process'
import {copyFileSync,mkdirSync,mkdtempSync,writeFileSync} from 'node:fs'
import {dirname,join} from 'node:path'
import {engine,json,readProject,text} from '../projects/project.mjs'
import {hash} from './inspect.mjs'

const frames=['first','english','turned','evening','plain','shadows','detail',
  'dark','disabled','relit','return','wide']
const path=(dir,lang,name)=>join(dir,lang+'-'+name+'.png')

export function metal(ts,rust,out){
  const crate=mkdtempSync(join(dirname(out),'metal-check-'))
  const target=join(rust,'target')
  mkdirSync(join(crate,'src'))
  const deps=text(join(engine,'Cargo.toml')).split('\n').filter(line=>/^(wgpu|pollster|image|serde_json) = /.test(line))
  assert.equal(deps.length,4)
  writeFileSync(join(crate,'Cargo.toml'),[
    '[package]','name = "two-rooms-check"','version = "0.1.0"','edition = "2024"','publish = false',
    '[workspace]','[dependencies]',...deps,
    'luma-engine = { path = '+JSON.stringify(engine)+', features = ["diagnostics"] }',
    'island = { package = '+JSON.stringify(readProject(rust).game.id)+', path = '+JSON.stringify(rust)+' }',
  ].join('\n')+'\n')
  copyFileSync(join(rust,'Cargo.lock'),join(crate,'Cargo.lock'))
  copyFileSync(join(engine,'examples/support/mod.rs'),join(crate,'src/support.rs'))
  copyFileSync(join(engine,'scripts/interiors/metal.rs'),join(crate,'src/main.rs'))
  const cargo=(...args)=>execFileSync('cargo',args,{cwd:crate,stdio:'inherit',env:{...process.env,CARGO_TARGET_DIR:target}})
  cargo('tree','--offline','--depth','0')
  cargo('build','--offline','--locked','--release')
  const cwd=join(ts,'dist',readProject(ts).game.title+'.app','Contents/Resources')
  const dir=join(out,'metal-pairs')
  execFileSync(join(target,'release/two-rooms-check'),[dir],{cwd,stdio:'inherit'})
  writeFileSync(join(dir,'difference.json'),json(measure(dir)))
  checkPairs(dir)
}

function measure(dir){
  const result={}
  for(const name of frames){
    const files=['ts','rust'].map(lang=>path(dir,lang,name))
    const [a,b]=files.map(file=>execFileSync('ffmpeg',
      ['-nostdin','-v','error','-i',file,'-pix_fmt','rgb24','-f','rawvideo','pipe:1'],{maxBuffer:2*1024*1024}))
    assert.equal(a.length,768*512*3)
    assert.equal(a.length,b.length)
    let sum=0,peak=0,above8=0
    for(let i=0;i<a.length;i++){
      const delta=Math.abs(a[i]-b[i])
      sum+=delta
      peak=Math.max(peak,delta)
      if(delta>8)above8++
    }
    result[name]={mae:+(sum/a.length).toFixed(6),peak,above8,hashes:files.map(hash)}
  }
  return result
}

export function checkPairs(dir){
  const result=JSON.parse(text(join(dir,'difference.json')))
  const states=JSON.parse(text(join(dir,'states.json')))
  assert.deepEqual(states.map(s=>s.name),frames)
  assert.deepEqual(Object.keys(result),frames)
  for(const {name,first,last} of states){
    const day=['first','english','turned','return','wide'].includes(name)
    const dark=['dark','disabled'].includes(name)
    const shadows=!day && !dark && name!=='plain'
    for(const state of [first,last]){
      assert.equal(state.objects,day?40:24,name)
      assert.equal(state.lights,day?0:18,name)
      assert.equal(state.active,day||dark?0:18,name)
      assert.equal(state.owners,shadows?6:0,name)
      assert.equal(state.faces,shadows?16:0,name)
      assert.equal(state.enabled,!dark,name)
      assert.equal(state.room,name==='first'?'Bahçe Salonu':day?'Garden Room':'Listening Room',name)
    }
    const changed=['evening','shadows','relit'].includes(name)
    assert.equal(first.updated,changed?16:0,name)
    assert.equal(last.updated,0,name)
    const row=result[name]
    assert.deepEqual(row.hashes,['ts','rust'].map(lang=>hash(path(dir,lang,name))))
    assert(row.mae<.1 && row.above8<768*512*3*.001,JSON.stringify({name,...row}))
  }
  for(const language of [0,1]){
    assert.notEqual(result.plain.hashes[language],result.shadows.hashes[language])
    assert.notEqual(result.dark.hashes[language],result.relit.hashes[language])
  }
  console.log('L09 · Metal · 12 TS/Rust pairs · max MAE',Math.max(...frames.map(key=>result[key].mae)))
}
