// UI16 · Geçici projelerde şablon oluşturma, güncelleme ve kaynak olmadan J01.
import assert from 'node:assert/strict'
import {mkdtempSync,readFileSync,renameSync,rmdirSync} from 'node:fs'
import {join} from 'node:path'
import {readProject} from '../projects/project.mjs'
import {resources,sceneFile} from '../projects/resources.mjs'
import {createRegent} from '../vehicles/regent.mjs'
import {verifyWeb} from './prefab-web.mjs'
import {createStudio} from './create.mjs'
import {digest,distribution,fixture,load,run} from './verify.mjs'

function verify(proof) {
  const hashes=['library','preview','conflict','room'].map(name=>{
    const file=join(proof,name+'.png')
    const bytes=readFileSync(file)
    assert.equal(bytes.subarray(0,8).toString('hex'),'89504e470d0a1a0a')
    assert.deepEqual([bytes.readUInt32BE(16),bytes.readUInt32BE(20)],[2560,1708])
    return digest(file)
  })
  assert.equal(new Set(hashes).size,hashes.length)
}

function verifyPlayers(proof) {
  const snapshot=load(join(proof,'mcp.json'))
  for(const [lang,nodes,files] of [['ts',8,41],['rust',49,47]]) {
    const info=load(join(proof,lang+'-package.json'))
    assert.equal(info.lang,lang)
    assert.equal(info.nodes,nodes)
    assert.equal(info.filesCompared,files)
    assert.equal(info.smoke,24)
    for(const platform of ['metal','web']) {
      assert.equal(info.checks[platform].status,'ok')
      if(lang==='ts') {
        const capture=snapshot[platform]
        assert.equal(capture.nodes,nodes)
        assert.equal(capture.issues,0)
        assert.equal(capture.vehicles[0].contacts,4)
        assert.equal(digest(join(proof,'ai02-'+platform+'.png')),capture.frameSha256)
      }
    }
    const image=readFileSync(join(proof,lang+'-web-start.png'))
    assert.deepEqual([image.readUInt32BE(16),image.readUInt32BE(20)],[960,600])
  }
}

function checkProject(project,language,key,parts,scenes) {
  const {root,game}=readProject(project)
  assert.equal(game.language,language)
  assert.deepEqual(game.scenes,Object.keys(scenes))
  const dir=join(root,'prefabs')
  const source=load(join(dir,key+'.luma.prefab.json'))
  assert.equal(source.schema,1)
  assert.equal(source.nodes.filter(n=>!n.parent).length,1)
  assert(source.nodes.every(n=>!n.prefab))
  for(const id of parts) assert(source.nodes.some(n=>n.id===id),id)
  for(const [scene,minimum] of Object.entries(scenes)) {
    const {nodes}=load(join(root,sceneFile(scene)))
    const ids=new Set(nodes.map(n=>n.id))
    const instances=nodes.filter(n=>n.prefab?.source===key)
    assert(instances.length>=minimum,scene+' · '+key+' · '+instances.length)
    const claimed=new Set()
    for(const {id,prefab} of instances) {
      const {schema,members,base}=prefab
      assert.equal(schema,1)
      assert.equal(members[base.find(n=>!n.parent).id],id)
      assert.deepEqual(Object.keys(members).sort(),base.map(n=>n.id).sort())
      for(const part of parts) assert(ids.has(members[part]),scene+' · '+part)
      for(const member of Object.values(members)) {
        assert(!claimed.has(member),member)
        claimed.add(member)
      }
    }
  }
  // resources, luma-scene-check ile sahneleri ve Game.json varlıklarını denetler.
  const files=resources(root,game)
  assert.deepEqual([...files.keys()].filter(p=>p.startsWith('scenes/')).sort(),game.scenes.map(sceneFile).sort())
  assert(![...files.keys()].some(p=>p.startsWith('prefabs/')||p.endsWith('.luma.prefab.json')))
  const temp=mkdtempSync(join(root,'..','unplugged-'))
  const away=join(temp,'prefabs')
  renameSync(dir,away)
  try {
    assert.deepEqual(resources(root,game),files)
  } finally {
    renameSync(away,dir)
    rmdirSync(temp)
  }
  console.log('J01 ·',language,key,game.scenes.join(', '),files.size,'dosya')
}

if(process.argv[2]==='--check') {
  verify('output/prefabs')
  verifyPlayers('output/prefabs')
} else {
  const {work,proof,env}=fixture(process.argv.slice(2).find(a=>a!=='--players'),'ui16')
  const regent=createRegent(join(work,'regent'),'ts')
  const room=createStudio(join(work,'room'),'rust')
  const sources=[join(regent,'src/main.ts'),join(regent,'src/hints.ts'),join(room,'src/lib.rs'),join(room,'src/main.rs'),
    join(regent,'Game.json'),join(room,'Game.json'),join(regent,'tsconfig.json'),join(room,'Cargo.toml')]
  const originals=sources.map(digest)
  const layout=mkdtempSync(join(work,'layout-'))
  const result=run(process.cwd(),'cargo',['test','--release','--locked','--features','editor','--bin','luma-engine',
    'project_prefabs_with_metal','--','--ignored','--test-threads=1','--nocapture'],
    {...env,LUMA_PREFABS_TEST:work,LUMA_EDITOR_LAYOUT:layout,LUMA_EDITOR_SAMPLES:join(work,'samples')})
  console.log(result.stdout)
  assert.match(result.stdout,/1 passed/)
  checkProject(regent,'ts','Stops',['run-stop','short-stop','offset-stop'],{main:1,impact:1})
  checkProject(room,'rust','Corner',['chair-east','chair-west'],{main:2})
  if(process.argv.includes('--players')) {
    for(const [project,lang] of [[regent,'ts'],[room,'rust']]){
      const source=join(project,'prefabs'),away=join(work,'offline-'+lang)
      renameSync(source,away)
      try {
        const {web}=await distribution(project,proof,lang)
        await verifyWeb(web,proof,lang)
      } finally {
        renameSync(away,source)
      }
    }
    verifyPlayers(proof)
  }
  assert.deepEqual(sources.map(digest),originals)
  verify(proof)
  console.log('UI16 · TS + Rust · Metal',proof)
}
